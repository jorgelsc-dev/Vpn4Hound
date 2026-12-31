//! DNS block lists: domains (malware, phishing, ads…) that the resolver of the server answers with NXDOMAIN.
//!
//! A list comes from an HTTPS address, downloaded on request (`dns blocklists update`, or the panel), or from a
//! local file. Hosts files, plain domain lists and the `||domain^` lines of adblock lists are read. A listed
//! domain also blocks its subdomains. Lists are loaded in a thread of their own, so the packet loop never waits.

use std::collections::{BTreeMap, HashSet};
use std::path::PathBuf;
use std::time::Duration;

use vpn4hound_common::fetch;
use wsbuilder::crypto::{hex, sha256};
use wsbuilder::{obj, Json};

use crate::files::{create_private_dir, home, only_fields, read_limited, read_object, text, unix_now, write_json, write_private};
use crate::security::Severity;
use crate::tunnel::dns::normalize;
use crate::Res;

const MAX_LISTS: usize = 32;
const MAX_DOWNLOAD: usize = 48 << 20;
const MAX_FILE: usize = 64 << 20;
/// Domains of one list, and of all of them: about 60 MiB of memory at most.
const MAX_DOMAINS: usize = 1_000_000;
const MAX_TOTAL: usize = 2_000_000;
const CATEGORIES: [&str; 7] = ["malware", "phishing", "ads", "tracking", "adult", "gambling", "custom"];

pub fn dir() -> PathBuf {
    home().join("blocklists")
}

/// One entry of `blocklists` in `dns.json`.
#[derive(Clone, Debug, PartialEq)]
pub struct Source {
    pub id: String,
    pub url: Option<String>,
    pub file: Option<PathBuf>,
    pub category: String,
    /// The severity of the security alert for a device that asks for a listed name; `None` raises none.
    pub alert: Option<Severity>,
    pub devices: Option<Vec<String>>,
    pub enabled: bool,
}

fn is_id(text: &str) -> bool {
    (1..=40).contains(&text.len()) && text.bytes().all(|b| b.is_ascii_alphanumeric() || matches!(b, b'_' | b'-'))
}

/// Validates the `blocklists` field; reads no file.
pub fn compile(document: &Json) -> Res<Vec<Source>> {
    let raw = match document.get("blocklists") {
        None | Some(Json::Null) => return Ok(Vec::new()),
        Some(Json::Array(raw)) if raw.len() <= MAX_LISTS => raw,
        Some(_) => return Err(format!("blocklists must be a list of at most {MAX_LISTS}.")),
    };
    let mut seen = HashSet::new();
    let mut sources = Vec::new();
    for item in raw {
        if !only_fields(item, &["id", "url", "file", "category", "alert", "devices", "enabled"]) {
            return Err("blocklists accept id, url, file, category, alert, devices and enabled.".into());
        }
        let id = text(item, "id");
        if !is_id(id) || !seen.insert(id.to_string()) {
            return Err("Each block list needs a unique id of 1-40 letters, digits, _ or -.".into());
        }
        let fail = |message: &str| format!("Block list {id}: {message}");
        let (url, file) = (text(item, "url"), text(item, "file"));
        if url.is_empty() == file.is_empty() {
            return Err(fail("give either url (https://…) or file (an absolute path)."));
        }
        if !url.is_empty() && (!url.starts_with("https://") || url.len() > 2048 || url.contains(char::is_whitespace)) {
            return Err(fail("url must be an https:// address."));
        }
        if !file.is_empty() && !file.starts_with('/') {
            return Err(fail("file must be an absolute path."));
        }
        let category = item.get("category").map_or(Some("custom"), Json::as_str).unwrap_or("");
        if !CATEGORIES.contains(&category) {
            return Err(fail(&format!("category must be one of {}.", CATEGORIES.join(", "))));
        }
        let alert = match item.get("alert") {
            None => matches!(category, "malware" | "phishing").then_some(Severity::High),
            Some(Json::Bool(false)) | Some(Json::Null) => None,
            Some(value) => Some(value.as_str().and_then(Severity::parse).ok_or_else(|| fail("alert must be low, medium, high or false."))?),
        };
        let devices = match item.get("devices") {
            None | Some(Json::Null) => None,
            Some(Json::Array(names)) if !names.is_empty() => {
                Some(names.iter().map(|name| name.as_str().map(String::from)).collect::<Option<Vec<_>>>().ok_or_else(|| fail("devices are names."))?)
            }
            Some(_) => return Err(fail("devices must be a non-empty list of device names.")),
        };
        sources.push(Source {
            id: id.into(),
            url: Some(url.to_string()).filter(|url| !url.is_empty()),
            file: (!file.is_empty()).then(|| PathBuf::from(file)),
            category: category.into(),
            alert,
            devices,
            enabled: item.get("enabled") != Some(&Json::Bool(false)),
        });
    }
    Ok(sources)
}

fn is_address(token: &str) -> bool {
    token.parse::<std::net::IpAddr>().is_ok()
}

/// The domains of a hosts file, a list of domains or an adblock list, at most `limit` of them.
pub fn parse(content: &str, limit: usize) -> Vec<String> {
    const IGNORED: [&str; 6] = ["localhost", "localhost.localdomain", "local", "broadcasthost", "ip6-localhost", "ip6-loopback"];
    let mut found = HashSet::new();
    for line in content.lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with(['#', '!', '[']) || line.starts_with("@@") {
            continue;
        }
        let line = line.split('#').next().unwrap_or("").trim();
        let candidates: Vec<&str> = if let Some(rule) = line.strip_prefix("||") {
            // Only whole-domain rules: `||ads.example^`, without options or paths.
            match rule.strip_suffix('^') {
                Some(domain) if !domain.contains(['/', '$', '*', '^']) => vec![domain],
                _ => continue,
            }
        } else {
            let tokens: Vec<&str> = line.split_whitespace().collect();
            match tokens.first() {
                Some(first) if is_address(first) => tokens[1..].to_vec(),
                Some(first) if tokens.len() == 1 => vec![first.trim_start_matches("*.")],
                _ => continue,
            }
        };
        for candidate in candidates {
            let Ok(name) = normalize(candidate) else { continue };
            if name.contains('.') && !IGNORED.contains(&name.as_str()) && !is_address(&name) && name.bytes().all(|b| b.is_ascii_alphanumeric() || b"-._".contains(&b)) {
                found.insert(name);
                if found.len() >= limit {
                    return found.into_iter().collect();
                }
            }
        }
    }
    found.into_iter().collect()
}

fn stored_path(id: &str) -> PathBuf {
    dir().join(format!("{id}.txt"))
}

fn meta_path(id: &str) -> PathBuf {
    dir().join(format!("{id}.json"))
}

/// Downloads one list and stores its domains. A list that fails keeps its previous copy.
pub fn download(source: &Source) -> Res<Json> {
    let url = source.url.as_deref().ok_or("This list is a local file: there is nothing to download.")?;
    let allow = |target: &str| if target.starts_with("https://") { Ok(()) } else { Err("Block lists are downloaded over HTTPS only.".to_string()) };
    let request = fetch::Request { url, accept: "text/plain, */*", limit: MAX_DOWNLOAD, timeout: Duration::from_secs(90), allow: &allow };
    let body = fetch::get(&request).map_err(|error| format!("Cannot download {}: {error}", source.id))?;
    let mut domains = parse(&String::from_utf8_lossy(&body), MAX_DOMAINS);
    if domains.is_empty() {
        return Err(format!("{} has no domains that can be read: the previous copy stays.", source.id));
    }
    domains.sort_unstable();
    create_private_dir(&dir()).map_err(|e| format!("Cannot create {}: {e}", dir().display()))?;
    write_private(&stored_path(&source.id), domains.join("\n").as_bytes()).map_err(|e| format!("Cannot store {}: {e}", source.id))?;
    let meta = obj! {
        "id" => source.id.as_str(), "url" => url, "updated" => unix_now(), "domains" => domains.len() as i64,
        "sha256" => hex(&sha256(&body)), "bytes" => body.len() as i64,
    };
    write_json(&meta_path(&source.id), &meta)?;
    Ok(meta)
}

/// Downloads every enabled list with an address, or only `only`.
pub fn update(sources: &[Source], only: Option<&str>) -> Res<Json> {
    if let Some(id) = only.filter(|id| !sources.iter().any(|source| source.id == *id)) {
        return Err(format!("There is no block list {id:?} in dns.json."));
    }
    let chosen = sources.iter().filter(|source| source.url.is_some() && only.is_none_or(|id| id == source.id) && (source.enabled || only.is_some()));
    let mut report = Vec::new();
    for source in chosen {
        report.push(match download(source) {
            Ok(meta) => obj! { "id" => source.id.as_str(), "ok" => true, "domains" => meta.get("domains").cloned().unwrap_or(Json::Int(0)) },
            Err(error) => obj! { "id" => source.id.as_str(), "ok" => false, "error" => error },
        });
    }
    Ok(obj! { "lists" => report })
}

/// What is stored of each list, for the panel.
pub fn stored(sources: &[Source]) -> Vec<Json> {
    sources
        .iter()
        .map(|source| {
            let meta = read_object(&meta_path(&source.id));
            let local = source.file.as_ref().map(|file| file.to_string_lossy().into_owned());
            obj! {
                "id" => source.id.as_str(), "category" => source.category.as_str(), "enabled" => source.enabled,
                "url" => source.url.clone(), "file" => local,
                "alert" => source.alert.map(Severity::name), "devices" => source.devices.clone().map(|names| names.into_iter().map(Json::from).collect::<Vec<_>>()),
                "updated" => meta.get("updated").cloned(), "domains" => meta.get("domains").cloned(),
                "downloaded" => source.url.is_none() || stored_path(&source.id).exists(),
            }
        })
        .collect()
}

pub struct List {
    pub id: String,
    pub category: String,
    pub alert: Option<Severity>,
    devices: Option<Vec<String>>,
    names: HashSet<Box<str>>,
}

/// The loaded lists; immutable once built, shared with the resolver.
#[derive(Default)]
pub struct Lists {
    pub lists: Vec<List>,
    errors: BTreeMap<String, String>,
}

impl Lists {
    pub fn load(sources: &[Source]) -> Lists {
        let mut loaded = Lists::default();
        let mut total = 0;
        for source in sources.iter().filter(|source| source.enabled) {
            let path = source.file.clone().unwrap_or_else(|| stored_path(&source.id));
            let content = match read_limited(&path, MAX_FILE) {
                Ok(content) => content,
                Err(error) => {
                    let hint = if source.url.is_some() { "download it first" } else { "check the file" };
                    loaded.errors.insert(source.id.clone(), format!("not loaded ({error}): {hint}"));
                    continue;
                }
            };
            let room = MAX_TOTAL.saturating_sub(total);
            if room == 0 {
                loaded.errors.insert(source.id.clone(), format!("not loaded: {MAX_TOTAL} domains in all are already loaded"));
                continue;
            }
            let names = parse(&String::from_utf8_lossy(&content), MAX_DOMAINS.min(room));
            total += names.len();
            if total >= MAX_TOTAL {
                loaded.errors.insert(source.id.clone(), format!("cut at {MAX_TOTAL} domains in all"));
            }
            loaded.lists.push(List {
                id: source.id.clone(),
                category: source.category.clone(),
                alert: source.alert,
                devices: source.devices.clone(),
                names: names.into_iter().map(String::into_boxed_str).collect(),
            });
        }
        loaded
    }

    /// The first list with this name or one of its parents, for this device.
    pub fn find(&self, name: &str, device: Option<&str>) -> Option<&List> {
        let applies = |list: &&List| list.devices.as_ref().is_none_or(|names| device.is_some_and(|device| names.iter().any(|name| name == device)));
        let lists: Vec<&List> = self.lists.iter().filter(applies).collect();
        if lists.is_empty() {
            return None;
        }
        let mut candidate = name;
        loop {
            if let Some(list) = lists.iter().find(|list| list.names.contains(candidate)) {
                return Some(list);
            }
            candidate = &candidate[candidate.find('.')? + 1..];
        }
    }

    pub fn status(&self) -> Json {
        let lists = self.lists.iter().map(|list| (list.id.clone(), Json::Int(list.names.len() as i64)));
        let errors = self.errors.iter().map(|(id, error)| (id.clone(), Json::from(error.as_str())));
        obj! { "domains" => Json::Object(lists.collect()), "errors" => Json::Object(errors.collect()) }
    }
}

/// The sources of the saved `dns.json`.
pub fn configured() -> Res<Vec<Source>> {
    let path = crate::tunnel::dns::path();
    if !path.exists() {
        return Ok(Vec::new());
    }
    compile(&crate::files::read_json(&path)?)
}

/// Lines that the panel and the command line show for each stored list.
pub fn summary(sources: &[Source]) -> Json {
    obj! { "lists" => stored(sources), "directory" => dir().to_string_lossy().into_owned(), "categories" => CATEGORIES.iter().map(|c| Json::from(*c)).collect::<Vec<_>>() }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testkit::Sandbox;
    use std::fs;

    #[test]
    fn hosts_domains_and_adblock_lines_are_read() {
        let content = "# comment\n0.0.0.0 ads.example.com tracker.example.net # inline\n127.0.0.1 localhost\n\
                       malware.example\n*.wild.example\n||phish.example^\n||path.example/x^\n@@||allowed.example^\n\
                       ||opts.example^$third-party\n! adblock comment\n:: v6.example\nnot a domain line\n10.0.0.1\n";
        let mut found = parse(content, 100);
        found.sort();
        assert_eq!(found, ["ads.example.com", "malware.example", "phish.example", "tracker.example.net", "v6.example", "wild.example"]);
        assert_eq!(parse("a.example\nb.example\nc.example\n", 2).len(), 2);
    }

    #[test]
    fn sources_are_validated() {
        let good = Json::parse(r#"{"blocklists": [{"id": "malware", "url": "https://example.com/hosts", "category": "malware"},
            {"id": "mine", "file": "/etc/hosts.block", "alert": "low", "devices": ["phone"]}]}"#).unwrap();
        let sources = compile(&good).unwrap();
        assert_eq!((sources[0].alert, sources[1].alert, sources[1].category.as_str()), (Some(Severity::High), Some(Severity::Low), "custom"));
        for bad in [
            r#"{"blocklists": [{"id": "a", "url": "http://example.com"}]}"#,
            r#"{"blocklists": [{"id": "a"}]}"#,
            r#"{"blocklists": [{"id": "a", "url": "https://x", "file": "/x"}]}"#,
            r#"{"blocklists": [{"id": "a", "file": "relative"}]}"#,
            r#"{"blocklists": [{"id": "a", "file": "/x"}, {"id": "a", "file": "/y"}]}"#,
            r#"{"blocklists": [{"id": "a", "file": "/x", "category": "nope"}]}"#,
            r#"{"blocklists": [{"id": "a", "file": "/x", "alert": "maybe"}]}"#,
            r#"{"blocklists": [{"id": "a b", "file": "/x"}]}"#,
            r#"{"blocklists": {}}"#,
        ] {
            assert!(compile(&Json::parse(bad).unwrap()).is_err(), "{bad}");
        }
    }

    #[test]
    fn listed_domains_block_their_subdomains_for_the_chosen_devices() {
        let sandbox = Sandbox::new();
        let file = sandbox.root.join("list.txt");
        fs::write(&file, "0.0.0.0 bad.example\n").unwrap();
        let source = |devices: Option<Vec<String>>| Source {
            id: "x".into(), url: None, file: Some(file.clone()), category: "malware".into(), alert: Some(Severity::High), devices, enabled: true,
        };
        let lists = Lists::load(&[source(None)]);
        assert!(lists.find("bad.example", None).is_some() && lists.find("a.b.bad.example", Some("phone")).is_some());
        assert!(lists.find("notbad.example", None).is_none() && lists.find("example", None).is_none());
        let only_phone = Lists::load(&[source(Some(vec!["phone".into()]))]);
        assert!(only_phone.find("bad.example", Some("phone")).is_some() && only_phone.find("bad.example", Some("laptop")).is_none());
        let missing = Lists::load(&[Source { file: None, url: Some("https://x".into()), ..source(None) }]);
        assert!(missing.lists.is_empty() && missing.status().get("errors").and_then(|errors| errors.get("x")).is_some());
    }
}
