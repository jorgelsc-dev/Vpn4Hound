//! Read-only queries of the panel over the packet history.

use std::net::IpAddr;
use std::path::Path;
use std::time::Duration;

use wsbuilder::sqlite::{DbError, Row, Value};
use wsbuilder::{obj, params, Json};

use crate::{db, Res};

const COLUMNS: &str = "id, created_at, src_ip, dst_ip, src_port, dst_port, proto, length, summary, domain";
const SORTS: [&str; 8] = ["id", "created_at", "src_ip", "dst_ip", "src_port", "dst_port", "proto", "length"];
const SEARCHED: [&str; 5] = ["summary", "src_ip", "dst_ip", "proto", "domain"];
const MISSING: &str = "No VPN packet database yet. Start the VPN and connect a peer.";
const UNUSABLE: &str = "Packet database is unavailable or has an incompatible schema.";

/// Seconds of an RFC 3339 time with its time zone.
pub(crate) fn seconds(text: &str) -> Option<f64> {
    let (date, clock) = text.split_once('T')?;
    let part = |text: &str, range: std::ops::Range<usize>| -> Option<i64> {
        text.get(range).filter(|digits| digits.bytes().all(|b| b.is_ascii_digit()))?.parse().ok()
    };
    let (year, month, day) = (part(date, 0..4)?, part(date, 5..7)?, part(date, 8..10)?);
    if date.len() != 10 || date.as_bytes()[4] != b'-' || date.as_bytes()[7] != b'-' || !(1..=12).contains(&month) || !(1..=31).contains(&day) {
        return None;
    }
    let (time, offset) = match clock.strip_suffix('Z') {
        Some(time) => (time, 0),
        None => {
            let at = clock.rfind(['+', '-'])?;
            let zone = &clock[at..];
            let minutes = part(zone, 1..3)? * 60 + part(zone, 4..6)?;
            (&clock[..at], if zone.starts_with('-') { -minutes } else { minutes } * 60)
        }
    };
    let (hour, minute) = (part(time, 0..2)?, part(time, 3..5)?);
    let second: f64 = time.get(6..).map_or(Some(0.0), |rest| rest.parse().ok())?;
    if hour > 23 || minute > 59 || !(0.0..61.0).contains(&second) {
        return None;
    }
    // Days since 1970, counting years from March (Hinnant's algorithm).
    let year = if month <= 2 { year - 1 } else { year };
    let day_of_year = (153 * ((month + 9) % 12) + 2) / 5 + day - 1;
    let of_era = year.rem_euclid(400);
    let days = year.div_euclid(400) * 146_097 + of_era * 365 + of_era / 4 - of_era / 100 + day_of_year - 719_468;
    Some((days * 86400 + hour * 3600 + minute * 60 - offset) as f64 + second)
}

fn pattern(text: &str) -> String {
    format!("%{}%", text.replace('\\', "\\\\").replace('%', "\\%").replace('_', "\\_"))
}

/// Conditions of a query and their values.
#[derive(Default)]
struct Filter {
    clauses: Vec<String>,
    values: Vec<Value>,
}

impl Filter {
    fn add(&mut self, clause: String, values: impl IntoIterator<Item = Value>) {
        self.clauses.push(clause);
        self.values.extend(values);
    }

    /// `text` appears in one of the columns, or in none of them.
    fn like(&mut self, columns: &[&str], text: &str, wanted: bool) {
        let any = columns.iter().map(|column| format!("COALESCE({column},'') LIKE ? ESCAPE '\\'")).collect::<Vec<_>>().join(" OR ");
        self.add(format!("{}({any})", if wanted { "" } else { "NOT " }), columns.iter().map(|_| pattern(text).into()));
    }

    fn either(&mut self, columns: [&str; 2], value: &Value, wanted: bool) {
        let [a, b] = columns;
        let clause = if wanted { format!("({a}=? OR {b}=?)") } else { format!("(COALESCE({a},'')<>? AND COALESCE({b},'')<>?)") };
        self.add(clause, [value.clone(), value.clone()]);
    }

    fn build(filters: &[(String, String)]) -> Res<Filter> {
        let mut filter = Filter::default();
        let (mut since, mut until, mut least, mut most) = (f64::MIN, f64::MAX, 0, 65535);
        for (key, value) in filters.iter().map(|(key, value)| (key.as_str(), value.trim())) {
            if value.is_empty() || matches!(key, "page" | "limit" | "sort" | "order") {
                continue;
            }
            let wanted = !key.starts_with("not_");
            let length = value.chars().count();
            match key {
                "q" if length <= 256 => filter.like(&SEARCHED, value, true),
                "host" | "not_host" if length <= 256 => filter.like(&["domain", "summary"], value, wanted),
                "q" | "host" | "not_host" => return Err(format!("{key} must be at most 256 characters.")),
                "not_q" => {
                    let words: Vec<&str> = value.split_whitespace().collect();
                    if words.len() > 8 || words.iter().any(|word| word.chars().count() > 64) {
                        return Err("Exclude at most 8 words of up to 64 characters.".into());
                    }
                    words.iter().for_each(|word| filter.like(&SEARCHED, word, false));
                }
                "protocol" | "not_protocol" => {
                    let names: Vec<String> = value.to_ascii_lowercase().split(',').map(String::from).collect();
                    let valid = |name: &String| (1..=32).contains(&name.len()) && name.bytes().all(|b| b.is_ascii_alphanumeric() || b"_.-".contains(&b));
                    if names.len() > 12 || !names.iter().all(valid) {
                        return Err("Invalid protocol filter.".into());
                    }
                    let marks = vec!["?"; names.len()].join(",");
                    filter.add(format!("proto {}IN ({marks})", if wanted { "" } else { "NOT " }), names.into_iter().map(Value::from));
                }
                "src" | "dst" | "ip" | "not_ip" => {
                    let ip: IpAddr = value.parse().map_err(|_| format!("{key} must be an IP address."))?;
                    let ip = Value::from(ip.to_string());
                    match key {
                        "src" => filter.add("src_ip=?".into(), [ip]),
                        "dst" => filter.add("dst_ip=?".into(), [ip]),
                        _ => filter.either(["src_ip", "dst_ip"], &ip, wanted),
                    }
                }
                "port" | "not_port" => {
                    let port = value.parse::<u16>().ok().filter(|port| *port > 0);
                    let port = port.ok_or_else(|| format!("{key} must be an integer from 1 to 65535."))?;
                    filter.either(["src_port", "dst_port"], &i64::from(port).into(), wanted);
                }
                "since" | "until" => {
                    let time = seconds(value).ok_or_else(|| format!("{key} must be an ISO date/time with a timezone."))?;
                    if key == "since" { since = time } else { until = time }
                    filter.add(format!("created_at {} ?", if key == "since" { ">=" } else { "<=" }), [time.into()]);
                }
                "min_bytes" | "max_bytes" => {
                    let size = value.parse::<u16>().map_err(|_| format!("{key} must be an integer from 0 to 65535."))?;
                    if key == "min_bytes" { least = size } else { most = size }
                    filter.add(format!("length {} ?", if key == "min_bytes" { ">=" } else { "<=" }), [i64::from(size).into()]);
                }
                _ => return Err("Unknown packet filter.".into()),
            }
        }
        if since > until || least > most {
            return Err("A range must not start after its end.".into());
        }
        Ok(filter)
    }

    fn sql(&self) -> String {
        if self.clauses.is_empty() { String::new() } else { format!(" WHERE {}", self.clauses.join(" AND ")) }
    }
}

fn rows(found: Vec<Row>) -> Json {
    Json::Array(found.iter().map(Row::to_json).collect())
}

/// One page of the packets that match `filters` (the query string of the panel).
pub fn search(path: &Path, filters: &[(String, String)]) -> Res<Json> {
    let mut names: Vec<&str> = filters.iter().map(|(key, _)| key.as_str()).collect();
    names.sort_unstable();
    names.dedup();
    if names.len() != filters.len() {
        return Err("Duplicate packet filter.".into());
    }
    let given = |name: &str| filters.iter().find(|(key, _)| key == name).map(|(_, value)| value.as_str());
    let number = |name: &str, default: i64, most: i64| {
        let value = given(name).map_or(Ok(default), str::parse).ok().filter(|value| (1..=most).contains(value));
        value.ok_or_else(|| format!("{name} must be an integer from 1 to {most}."))
    };
    let (page, limit) = (number("page", 1, 100_000)?, number("limit", 50, 200)?);
    let sort = SORTS.into_iter().find(|sort| *sort == given("sort").unwrap_or("created_at"));
    let order = ["asc", "desc"].into_iter().find(|order| *order == given("order").unwrap_or("desc"));
    let (Some(sort), Some(order)) = (sort, order) else { return Err("Invalid packet sort column or order.".into()) };
    let filter = Filter::build(filters)?;
    let mut result = obj! { "rows" => Json::array(), "total" => 0, "totalBytes" => 0, "page" => page, "limit" => limit, "available" => false };
    if !path.is_file() {
        result.set("message", MISSING);
        return Ok(result);
    }
    let run = || -> Result<_, DbError> {
        let mut db = db::read(path, Duration::from_millis(1500))?;
        // One read transaction, so the count and the page agree while packets keep arriving.
        db.execute("BEGIN", &[])?;
        let clause = filter.sql();
        let totals = db.execute(&format!("SELECT COUNT(*), COALESCE(SUM(length),0) FROM packets{clause}"), &filter.values)?;
        let totals = totals.into_first().map(Row::into_values).unwrap_or_default();
        let mut values = filter.values.clone();
        values.extend(params![limit, (page - 1) * limit]);
        let sql = format!("SELECT {COLUMNS} FROM packets{clause} ORDER BY {sort} {order}, id {order} LIMIT ? OFFSET ?");
        Ok((totals, db.execute(&sql, &values)?.rows))
    };
    match run() {
        Ok((totals, found)) => {
            let total = |at: usize| totals.get(at).map_or(Json::Null, Value::to_json);
            result.set("available", true).set("total", total(0)).set("totalBytes", total(1)).set("rows", rows(found));
        }
        Err(error) if error.is_interrupted() => {
            result.set("message", "Packet query exceeded its time budget. Narrow the time range or use an exact IP/protocol.");
        }
        Err(_) => {
            result.set("message", UNUSABLE);
        }
    }
    Ok(result)
}

/// The 200 latest packets.
pub fn latest(path: &Path) -> Json {
    let missing = |message: &str| obj! { "available" => false, "rows" => Json::array(), "message" => message };
    if !path.is_file() {
        return missing(MISSING);
    }
    let query = format!("SELECT {COLUMNS} FROM packets ORDER BY id DESC LIMIT 200");
    match db::read(path, Duration::from_secs(2)).and_then(|mut db| db.execute(&query, &[])) {
        Ok(found) => obj! { "available" => true, "rows" => rows(found.rows) },
        Err(_) => missing(UNUSABLE),
    }
}

/// The conversations in the latest 50,000 packets, each with the name that it said.
pub fn conversations(path: &Path) -> Vec<Json> {
    // `proto` names what is inside when it is known, such as tls.
    const QUERY: &str = "SELECT src_ip, dst_ip, dst_port, transport AS proto, MAX(domain) AS domain, MAX(http_method) AS http_method
        FROM (SELECT *, CASE WHEN tcp_flags IS NOT NULL OR proto IN ('tls', 'http') THEN 'tcp' WHEN dst_port IS NOT NULL THEN 'udp' ELSE proto END AS transport
              FROM packets ORDER BY id DESC LIMIT 50000)
        GROUP BY src_ip, dst_ip, src_port, dst_port, transport LIMIT 20000";
    let found = path.is_file().then(|| db::read(path, Duration::from_secs(5)).and_then(|mut db| db.execute(QUERY, &[])));
    found.and_then(Result::ok).map_or_else(Vec::new, |found| found.rows.iter().map(|row| row.to_json()).collect())
}

/// Everything known about one packet.
pub fn detail(path: &Path, id: i64) -> Option<Json> {
    let mut db = db::read(path, Duration::from_secs(2)).ok()?;
    let row = db.execute("SELECT * FROM packets WHERE id=?", &params![id]).ok()?.into_first()?;
    let payload = row.get("payload").and_then(Value::as_bytes).unwrap_or(&[]);
    let hex = payload.iter().map(|byte| format!("{byte:02x}")).collect::<Vec<_>>().join(" ");
    let Json::Object(fields) = row.to_json() else { return None };
    let mut out = Json::Object(fields.into_iter().filter(|(name, value)| name != "payload" && !value.is_null()).collect());
    out.set("payload_text", String::from_utf8_lossy(payload).into_owned()).set("payload_hex", hex);
    Some(out)
}

/// Bounded DNS totals of a time window, without names or addresses.
pub fn health(path: &Path, since: f64, until: f64) -> Json {
    let mut result = obj! { "available" => false, "since" => since, "until" => until, "sampledPackets" => 0, "dnsQueries" => 0, "dnsReplies" => 0 };
    let sample = "SELECT src_port, dst_port FROM packets WHERE created_at BETWEEN ? AND ? ORDER BY created_at DESC LIMIT 5000";
    let sql = format!("SELECT COUNT(*), TOTAL(dst_port=53 AND src_port<>53), TOTAL(src_port=53) FROM ({sample})");
    let found = db::read(path, Duration::from_secs(1)).and_then(|mut db| db.execute(&sql, &params![since, until]));
    if let Some(row) = found.ok().and_then(|found| found.into_first()) {
        let count = |at: usize| row.at(at).and_then(Value::as_f64).unwrap_or(0.0) as i64;
        result.set("available", true).set("sampledPackets", count(0)).set("dnsQueries", count(1)).set("dnsReplies", count(2));
    }
    result
}

/// Who talked to what since `since`: the busiest devices, destinations and names, and the mix of protocols. Only
/// totals of the newest 50 000 packets; no payloads.
pub fn overview(path: &Path, since: f64) -> Json {
    let mut result = obj! { "available" => false, "since" => since };
    let Ok(mut db) = db::read(path, Duration::from_secs(3)) else { return result };
    let window = "(SELECT * FROM packets WHERE created_at >= ? ORDER BY id DESC LIMIT 50000)";
    let queries = [
        ("totals", format!("SELECT COUNT(*) AS packets, TOTAL(length) AS bytes, MIN(created_at) AS first, MAX(created_at) AS last FROM {window}")),
        ("devices", format!("SELECT src_ip AS ip, COUNT(*) AS packets, TOTAL(length) AS bytes, COUNT(DISTINCT dst_ip) AS destinations, \
            COUNT(DISTINCT dst_port) AS ports FROM {window} GROUP BY src_ip ORDER BY bytes DESC LIMIT 10")),
        ("destinations", format!("SELECT dst_ip AS ip, dst_port AS port, proto, COUNT(*) AS packets, TOTAL(length) AS bytes, \
            COUNT(DISTINCT src_ip) AS devices, MAX(domain) AS name FROM {window} GROUP BY dst_ip, dst_port, proto ORDER BY packets DESC LIMIT 20")),
        ("names", format!("SELECT domain AS name, COUNT(*) AS packets, COUNT(DISTINCT src_ip) AS devices FROM {window} \
            WHERE domain IS NOT NULL AND domain <> '' GROUP BY domain ORDER BY packets DESC LIMIT 20")),
        ("protocols", format!("SELECT proto, COUNT(*) AS packets, TOTAL(length) AS bytes FROM {window} GROUP BY proto ORDER BY packets DESC LIMIT 12")),
        ("rareTls", format!("SELECT tls_ja4 AS ja4, COUNT(*) AS packets, MAX(domain) AS name FROM {window} WHERE tls_ja4 IS NOT NULL \
            GROUP BY tls_ja4 ORDER BY packets ASC LIMIT 5")),
    ];
    for (name, sql) in queries {
        match db.execute(&sql, &params![since]) {
            Ok(found) => _ = result.set(name, rows(found.rows)),
            Err(_) => return result,
        }
    }
    result.set("available", true);
    result
}

pub fn count(path: &Path) -> Option<i64> {
    db::read(path, Duration::from_secs(2)).and_then(|mut db| db::scalar(&mut db, "SELECT COUNT(*) FROM packets", &[])).ok()?.as_i64()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::capture::tests::fill;
    use crate::files::{int, items, packet_db, text};
    use crate::testkit::Sandbox;

    fn total(query: &str) -> i64 {
        let filters = wsbuilder_query(query);
        int(&search(&packet_db(), &filters).unwrap(), "total", -1)
    }

    fn wsbuilder_query(query: &str) -> Vec<(String, String)> {
        query.split('&').filter_map(|pair| pair.split_once('=')).map(|(key, value)| (key.into(), value.into())).collect()
    }

    #[test]
    fn dates_need_a_time_zone() {
        assert_eq!(seconds("1970-01-01T00:00:00Z"), Some(0.0));
        assert_eq!(seconds("2024-02-29T12:30:15.5+02:00"), Some(1_709_202_615.5));
        assert_eq!(seconds("2026-12-26T00:00:00-05:00"), Some(1_798_261_200.0));
        for bad in ["2024-02-29T12:30:15", "2024-02-29", "2024-13-01T00:00:00Z", "x", "2024-02-29T25:00:00Z", "2024-02-29T1é:00:00Z", ""] {
            assert_eq!(seconds(bad), None, "{bad}");
        }
    }

    #[test]
    fn filters_combine_and_negate() {
        let _sandbox = Sandbox::new();
        assert!(text(&latest(&packet_db()), "message").contains("No VPN packet"));
        fill(seconds("2026-01-01T00:00:10Z").unwrap());
        for (query, expected) in [
            ("", 5), ("protocol=tls", 1), ("protocol=tls,http", 2), ("not_protocol=tls,http", 3), ("ip=10.77.0.2", 3), ("not_ip=10.77.0.2", 2),
            ("src=10.77.0.3", 1), ("dst=10.77.0.2", 1), ("port=443", 2), ("not_port=443", 3), ("host=example.com", 2), ("not_host=example", 2),
            ("q=hidden", 1), ("q=%", 0), ("q=_", 0), ("not_q=hidden TLS", 3), ("min_bytes=1&max_bytes=44", 3), ("since=2026-01-01T00:00:08Z", 2),
            ("until=2026-01-01T01:00:06+01:00", 2), ("ip=fd00:0::2", 1), ("host=example&protocol=http", 1),
        ] {
            assert_eq!(total(query), expected, "{query}");
        }
        for bad in ["x=1", "page=0", "limit=201", "sort=payload", "order=up", "ip=x", "port=0", "since=today", "min_bytes=9&max_bytes=1",
                    "protocol=a b", "page=1&page=2", "since=2026-01-02T00:00:00Z&until=2026-01-01T00:00:00Z"] {
            assert!(search(&packet_db(), &wsbuilder_query(bad)).is_err(), "{bad}");
        }
        let found = conversations(&packet_db());
        assert!(found.iter().any(|row| text(row, "proto") == "tcp" && text(row, "domain").contains("example")), "TLS and HTTP go over TCP: {found:?}");
        let page = search(&packet_db(), &wsbuilder_query("limit=2&page=2&sort=id&order=asc")).unwrap();
        assert_eq!(items(&page, "rows").iter().map(|row| int(row, "id", 0)).collect::<Vec<_>>(), [3, 4]);
    }

    #[test]
    fn details_and_health() {
        let _sandbox = Sandbox::new();
        let now = 1_000_000.0;
        fill(now);
        let row = detail(&packet_db(), 1).unwrap();
        assert_eq!((text(&row, "domain"), text(&row, "tls_version")), ("example.com", "TLS 1.3"));
        assert!(text(&row, "payload_hex").starts_with("16 03 01") && row.get("dns_answer").is_none());
        assert!(detail(&packet_db(), 99).is_none());
        assert_eq!(int(&health(&packet_db(), now - 60.0, now), "sampledPackets", 0), 5);
        assert_eq!((count(&packet_db()), items(&latest(&packet_db()), "rows").len()), (Some(5), 5));
        std::fs::write(packet_db(), "not a database").unwrap();
        assert!(text(&latest(&packet_db()), "message").contains("incompatible"));
    }
}
