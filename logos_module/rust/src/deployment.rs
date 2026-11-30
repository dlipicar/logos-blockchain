//! The deployment file when `deployment.sha256` is set (DECISIONS G441, refining G422).
//!
//! `_init` reads the file once, from one descriptor whose `fstat` bounds its
//! size, refuses it unless it is self-contained, and hashes those bytes. When
//! they match, the module writes them to `<state_dir>/run/deployment.yaml` and
//! the library starts from that copy.

use sha2::{Digest, Sha256};

/// [IMPL] G441: a deployment larger than this is refused before it is read.
pub const MAX_DEPLOYMENT_BYTES: usize = 4 * 1024 * 1024;

fn line_of(bytes: &[u8], at: usize) -> usize {
    let mut line = 1usize;
    for &b in &bytes[..at] {
        if b == b'\n' {
            line += 1;
        }
    }
    line
}

fn find_subslice(haystack: &[u8], needle: &[u8]) -> Option<usize> {
    if needle.is_empty() {
        return Some(0);
    }
    haystack.windows(needle.len()).position(|w| w == needle)
}

/// Ok when `bytes` holds no spelling that could build an include.
/// The reason names the first one and its 1-based line number.
pub fn self_contained(bytes: &[u8]) -> Result<(), String> {
    if let Some(found) = find_subslice(bytes, b"!include") {
        return Err(format!("an !include at line {}", line_of(bytes, found)));
    }
    if let Some(bom) = find_subslice(bytes, &[0xEF, 0xBB, 0xBF]) {
        return Err(format!(
            "a UTF-8 byte order mark at line {}",
            line_of(bytes, bom)
        ));
    }
    let mut in_tag = false;
    for (i, &c) in bytes.iter().enumerate() {
        match c {
            0 => return Err(format!("a NUL byte at line {}", line_of(bytes, i))),
            0xFE | 0xFF => {
                return Err(format!(
                    "a UTF-16 or UTF-32 byte (0xFE or 0xFF) at line {}",
                    line_of(bytes, i)
                ));
            }
            b' ' | b'\t' | b'\n' | b'\r' => {
                in_tag = false;
            }
            b'%' => {
                if i == 0 || bytes[i - 1] == b'\n' || bytes[i - 1] == b'\r' {
                    return Err(format!(
                        "a directive (a line that starts with %) at line {}",
                        line_of(bytes, i)
                    ));
                }
                if in_tag {
                    return Err(format!("a % in a tag at line {}", line_of(bytes, i)));
                }
            }
            b'!' => {
                if i + 1 < bytes.len() && bytes[i + 1] == b'<' {
                    return Err(format!(
                        "a verbatim tag (!<) at line {}",
                        line_of(bytes, i)
                    ));
                }
                in_tag = true;
            }
            _ => {}
        }
    }
    Ok(())
}

/// SHA-256 digest of `bytes`.
pub fn sha256(bytes: &[u8]) -> [u8; 32] {
    let mut h = Sha256::new();
    h.update(bytes);
    let out = h.finalize();
    let mut arr = [0u8; 32];
    arr.copy_from_slice(&out);
    arr
}
