//! Printable previews of attacker-supplied bytes.

/// Runs of anything outside printable ASCII become one space, whitespace collapses, and the result is cut at
/// `limit` characters with a trailing ellipsis.
pub fn normalize_text(raw: &str, limit: usize) -> String {
    let mut out = String::with_capacity(raw.len().min(limit + 4));
    let mut pending_space = false;
    for c in raw.chars() {
        if !(' '..='~').contains(&c) || c == ' ' {
            pending_space = true;
            continue;
        }
        if pending_space && !out.is_empty() {
            out.push(' ');
        }
        pending_space = false;
        out.push(c);
    }
    if limit > 0 && out.chars().count() > limit {
        let mut cut: String = out.chars().take(limit.saturating_sub(1)).collect();
        cut.truncate(cut.trim_end().len());
        cut.push('…');
        return cut;
    }
    out
}

/// UTF-8 (invalid bytes dropped), normalized.
pub fn bytes_to_text_preview(payload: &[u8], limit: usize) -> String {
    if payload.is_empty() {
        return String::new();
    }
    normalize_text(&String::from_utf8_lossy(payload).replace('\u{FFFD}', ""), limit)
}

pub fn hex_preview(payload: &[u8], limit: usize) -> String {
    payload.iter().take(limit).map(|byte| format!("{byte:02x}")).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn previews_are_printable_and_short() {
        assert_eq!(bytes_to_text_preview(b"hi\xff\xfe  there\r\n\x00x", 100), "hi there x");
        assert_eq!(normalize_text("abcdef", 4), "abc…");
        assert_eq!(hex_preview(b"\x01\xff\x10", 2), "01ff");
    }
}
