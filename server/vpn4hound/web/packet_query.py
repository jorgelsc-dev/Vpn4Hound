"""Validated, read-only history filters for the traffic table."""
from contextlib import closing
from datetime import datetime, timezone
import ipaddress
import re
import sqlite3
import time

COLUMNS = ("id", "created_at", "src_ip", "dst_ip", "src_port", "dst_port", "proto", "length", "summary")
SORTS = {"id", "created_at", "src_ip", "dst_ip", "src_port", "dst_port", "proto", "length"}
ALLOWED = {"q", "protocol", "src", "dst", "ip", "port", "since", "until", "min_bytes", "max_bytes", "page", "limit", "sort", "order",
           "not_protocol", "not_ip", "not_port", "not_q", "host", "not_host"}


def _columns(path):
    try:
        with closing(sqlite3.connect(path.resolve().as_uri() + "?mode=ro", uri=True, timeout=1)) as db:
            return {row[1] for row in db.execute("PRAGMA table_info(packets)")}
    except sqlite3.Error:
        return set()


def query_packets(path, filters):
    if filters.keys() - ALLOWED:
        raise ValueError("Unknown packet filter.")
    def number(key, default, low, high):
        try:
            value = int(filters.get(key, default))
            if not low <= value <= high:
                raise ValueError
            return value
        except (TypeError, ValueError):
            raise ValueError(f"{key} must be an integer from {low} to {high}.") from None
    page, limit = number("page", 1, 1, 100000), number("limit", 50, 1, 200)
    sort, order = filters.get("sort", "created_at"), filters.get("order", "desc")
    if sort not in SORTS or order not in {"asc", "desc"}:
        raise ValueError("Invalid packet sort column or order.")
    clauses, args = [], []
    # `domain` (SNI / DNS name) is optional so older or minimal databases keep working.
    named = path.is_file() and "domain" in _columns(path)
    searchable = ("summary", "src_ip", "dst_ip", "proto") + (("domain",) if named else ())
    search = filters.get("q", "").strip()
    if len(search) > 256:
        raise ValueError("Search must be at most 256 characters.")
    if search:
        escaped = search.replace("\\", "\\\\").replace("%", "\\%").replace("_", "\\_")
        clauses.append("(" + " OR ".join(f"{column} LIKE ? ESCAPE '\\'" for column in searchable) + ")")
        args.extend([f"%{escaped}%"] * len(searchable))
    # Host and free text combine with AND; neither may silently overwrite
    # the other in the query bar. Older stores can fall back to the summary.
    for key, negate in (("host", False), ("not_host", True)):
        host = filters.get(key, "").strip()
        if len(host) > 256:
            raise ValueError("Host filter must be at most 256 characters.")
        if host:
            fields = ("domain", "summary") if named else ("summary",)
            escaped = host.replace("\\", "\\\\").replace("%", "\\%").replace("_", "\\_")
            clauses.append(("NOT " if negate else "") + "(" + " OR ".join(f"COALESCE({column},'') LIKE ? ESCAPE '\\'" for column in fields) + ")")
            args.extend([f"%{escaped}%"] * len(fields))
    protocol = filters.get("protocol", "").lower()
    if protocol:
        names = protocol.split(",")
        if len(names) > 12 or not all(re.fullmatch(r"[a-z0-9_.-]{1,32}", name) for name in names):
            raise ValueError("Invalid protocol filter.")
        clauses.append("proto IN (" + ",".join("?" for _ in names) + ")")
        args.extend(names)
    excluded = filters.get("not_protocol", "").lower()
    if excluded:
        names = excluded.split(",")
        if len(names) > 12 or not all(re.fullmatch(r"[a-z0-9_.-]{1,32}", name) for name in names):
            raise ValueError("Invalid excluded protocol filter.")
        clauses.append("COALESCE(proto,'') NOT IN (" + ",".join("?" for _ in names) + ")")
        args.extend(names)
    if filters.get("not_ip", "").strip():
        try:
            address = str(ipaddress.ip_address(filters["not_ip"].strip()))
        except ValueError:
            raise ValueError("not_ip must be an IP address.") from None
        clauses.append("(COALESCE(src_ip,'')<>? AND COALESCE(dst_ip,'')<>?)")
        args.extend([address, address])
    if filters.get("not_port"):
        port = number("not_port", 0, 1, 65535)
        clauses.append("(COALESCE(src_port,-1)<>? AND COALESCE(dst_port,-1)<>?)")
        args.extend([port, port])
    words = filters.get("not_q", "").split()
    if len(words) > 8 or any(len(word) > 64 for word in words):
        raise ValueError("Exclude at most 8 words of up to 64 characters.")
    for word in words:
        escaped = word.replace("\\", "\\\\").replace("%", "\\%").replace("_", "\\_")
        clauses.append("NOT (" + " OR ".join(f"COALESCE({column},'') LIKE ? ESCAPE '\\'" for column in searchable) + ")")
        args.extend([f"%{escaped}%"] * len(searchable))
    for key, column in (("src", "src_ip"), ("dst", "dst_ip"), ("ip", None)):
        value = filters.get(key, "").strip()
        if value:
            try:
                address = str(ipaddress.ip_address(value))
            except ValueError:
                raise ValueError(f"{key} must be an IP address.") from None
            clauses.append(f"{column}=?" if column else "(src_ip=? OR dst_ip=?)")
            args.extend([address] if column else [address, address])
    if filters.get("port"):
        port = number("port", 0, 1, 65535)
        clauses.append("(src_port=? OR dst_port=?)")
        args.extend([port, port])
    dates = {}
    for key, operator in (("since", ">="), ("until", "<=")):
        if filters.get(key):
            try:
                date = datetime.fromisoformat(filters[key].replace("Z", "+00:00"))
                if date.tzinfo is None:
                    raise ValueError
                dates[key] = date.astimezone(timezone.utc)
            except (ValueError, TypeError):
                raise ValueError(f"{key} must be an ISO date/time with a timezone.") from None
            clauses.append(f"created_at {operator} ?")
            args.append(dates[key].isoformat())
    if dates.get("since") and dates.get("until") and dates["since"] > dates["until"]:
        raise ValueError("Start time must not be after end time.")
    sizes = {}
    for key, operator in (("min_bytes", ">="), ("max_bytes", "<=")):
        if filters.get(key, "") != "":
            sizes[key] = number(key, 0, 0, 65535)
            clauses.append(f"length {operator} ?")
            args.append(sizes[key])
    if sizes.get("min_bytes", 0) > sizes.get("max_bytes", 65535):
        raise ValueError("Minimum size must not exceed maximum size.")
    where = " WHERE " + " AND ".join(clauses) if clauses else ""
    result = {"rows": [], "total": 0, "totalBytes": 0, "page": page, "limit": limit, "available": False}
    if not path.is_file():
        return {**result, "message": "No packet history yet. Open Diagnostics to check capture and datastore paths."}
    try:
        with closing(sqlite3.connect(path.resolve().as_uri() + "?mode=ro", uri=True, timeout=2)) as db:
            db.row_factory = sqlite3.Row
            deadline = time.monotonic() + 1.5
            db.set_progress_handler(lambda: time.monotonic() > deadline, 1000)
            # One read transaction gives count and page the same snapshot even
            # while live capture appends rows. Never creates or changes indexes.
            db.execute("BEGIN")
            totals = db.execute("SELECT COUNT(*), COALESCE(SUM(length),0) FROM packets" + where, args).fetchone()
            rows = db.execute("SELECT " + ",".join(COLUMNS + (("domain",) if named else ())) + " FROM packets" + where +
                              f" ORDER BY {sort} {order}, id {order} LIMIT ? OFFSET ?", (*args, limit, (page - 1) * limit)).fetchall()
            return {**result, "available": True, "total": totals[0], "totalBytes": totals[1], "rows": [dict(row) for row in rows]}
    except sqlite3.Error as exc:
        message = "Packet query exceeded its time budget. Narrow the time range or use an exact IP/protocol." if str(exc) == "interrupted" else "Packet database unavailable or incompatible. Open Diagnostics."
        return {**result, "message": message}
