//! The key methods' pure parts (stepN-5-plan.md §4.5; DECISIONS G473):
//! the title rule, the placed key's name, and the keystore's `public_keys:` lines.

/// [IMPL] (stepN-5-plan.md §4.5) where the operator places a key, in the state directory.
pub const KEY_IMPORT_NAME: &str = "key-import";
/// [IMPL] a title's maximum length.
pub const MAX_TITLE: usize = 64;

/// [IMPL] 1 to 64 of A-Z, a-z, 0-9, `_` and `-`.
pub fn valid_title(t: &str) -> bool {
    if t.is_empty() || t.len() > MAX_TITLE {
        return false;
    }
    t.bytes()
        .all(|c| c.is_ascii_alphanumeric() || c == b'_' || c == b'-')
}

fn unquote(s: &str) -> &str {
    let b = s.as_bytes();
    if b.len() >= 2 && (b[0] == b'"' || b[0] == b'\'') && b[b.len() - 1] == b[0] {
        &s[1..s.len() - 1]
    } else {
        s
    }
}

/// Extracts the indented lines immediately following a top-level `public_keys:` line.
/// Returns `None` when the text has no `public_keys:` section.
pub fn extract_public_section(text: &str) -> Option<String> {
    let bytes = text.as_bytes();
    let mut pos = 0usize;
    while pos < bytes.len() {
        let eol = bytes[pos..]
            .iter()
            .position(|&b| b == b'\n')
            .map(|o| pos + o);
        let line_end = eol.unwrap_or(bytes.len());
        if &bytes[pos..line_end] == b"public_keys:" {
            let start = eol.map(|e| e + 1).unwrap_or(bytes.len());
            let mut q = start;
            while q < bytes.len() && bytes[q] == b' ' {
                let next_eol = bytes[q..].iter().position(|&b| b == b'\n').map(|o| q + o);
                q = next_eol.map(|e| e + 1).unwrap_or(bytes.len());
            }
            return Some(text[start..q].to_owned());
        }
        pos = eol.map(|e| e + 1).unwrap_or(bytes.len());
    }
    None
}

/// Whether a `public_keys:` section names `title` (plain or quoted, before `: `).
pub fn section_has(sec: &str, title: &str) -> bool {
    for (t, _) in parse_public_section(sec) {
        if t == title {
            return true;
        }
    }
    false
}

/// The section's `title: id` lines, as `serde_yaml` writes them.
pub fn parse_public_section(text: &str) -> Vec<(String, String)> {
    let mut out = Vec::new();
    for raw in text.split('\n') {
        let raw = raw.strip_suffix('\r').unwrap_or(raw);
        if !raw.starts_with(' ') {
            continue;
        }
        let line = raw.trim();
        let Some(at) = line.find(": ") else {
            continue;
        };
        if at == 0 {
            continue;
        }
        let title = unquote(&line[..at]).to_owned();
        let id = unquote(line[at + 2..].trim()).to_owned();
        out.push((title, id));
    }
    out
}

/// A key id as the contract's 32 bytes; `None` unless it is 64 hex digits.
pub fn hex_key(h: &str) -> Option<[u8; 32]> {
    if h.len() != 64 {
        return None;
    }
    let mut out = [0u8; 32];
    hex::decode_to_slice(h, &mut out).ok()?;
    Some(out)
}

pub fn id_of<'a>(section: &'a [(String, String)], title: &str) -> Option<&'a str> {
    for (t, id) in section {
        if t == title {
            return Some(id.as_str());
        }
    }
    None
}

/// How many titles name the key `id` (case-insensitive).
pub fn titles_holding(section: &[(String, String)], id: &str) -> usize {
    section
        .iter()
        .filter(|(_, i)| i.eq_ignore_ascii_case(id))
        .count()
}
