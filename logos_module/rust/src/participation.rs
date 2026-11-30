//! `participation_data`: the library's `participation_data.yaml`, read strictly
//! (stepN-5-plan.md §4.2; DECISIONS G470).

use ::logos_sdk::typed::BoundedText;

use crate::generated::blockchain_module_types::blockchain as t;

/// [IMPL] the file is about 1 KiB.
pub const MAX_PARTICIPATION_FILE: usize = 64 * 1024;

enum YNode {
    Scalar(String),
    List(Vec<String>),
    Map(Vec<(String, YNode)>),
}

fn is_plain_char(b: u8) -> bool {
    b.is_ascii_alphanumeric() || matches!(b, b'/' | b'.' | b'_' | b'-')
}

fn scalar(t: &str, line: usize) -> Result<String, String> {
    let where_str = format!("line {}", line + 1);
    let b = t.as_bytes();
    if b.is_empty() {
        return Err(format!("{where_str}: an empty value"));
    }
    if b[0] == b'\'' {
        if b.len() < 2 || b[b.len() - 1] != b'\'' {
            return Err(format!("{where_str}: a quoted value not closed"));
        }
        let inner = &t[1..t.len() - 1];
        let mut s = String::new();
        let ib = inner.as_bytes();
        let mut i = 0usize;
        while i < ib.len() {
            if ib[i] == b'\'' {
                if i + 1 < ib.len() && ib[i + 1] == b'\'' {
                    s.push('\'');
                    i += 2;
                    continue;
                }
                return Err(format!("{where_str}: a lone quote inside a quoted value"));
            }
            s.push(ib[i] as char);
            i += 1;
        }
        return Ok(s);
    }
    if b[0] == b'"' {
        if b.len() < 2 || b[b.len() - 1] != b'"' {
            return Err(format!("{where_str}: a quoted value not closed"));
        }
        let inner = &t[1..t.len() - 1];
        for ch in inner.bytes() {
            if ch == b'"' || ch == b'\\' || ch < 0x20 {
                return Err(format!("{where_str}: an escape in a quoted value"));
            }
        }
        return Ok(inner.to_owned());
    }
    if b[0] == b'-' {
        return Err(format!("{where_str}: a plain value that starts with `-`"));
    }
    for ch in t.chars() {
        if !ch.is_ascii() || !is_plain_char(ch as u8) {
            return Err(format!(
                "{where_str}: a character this reader does not take: `{ch}`"
            ));
        }
    }
    Ok(t.to_owned())
}

fn indent_of(l: &str) -> usize {
    l.bytes().take_while(|&b| b == b' ').count()
}

fn keyed<'a>(l: &'a str, ind: usize, line: usize) -> Result<(&'a str, &'a str), String> {
    let where_str = format!("line {}", line + 1);
    let body = &l[ind..];
    let Some(c) = body.find(':') else {
        return Err(format!("{where_str}: not `key: value`"));
    };
    if c == 0 {
        return Err(format!("{where_str}: not `key: value`"));
    }
    let key = &body[..c];
    if !key
        .bytes()
        .all(|b| b.is_ascii_lowercase() || b == b'_')
    {
        return Err(format!(
            "{where_str}: a key this reader does not take: `{key}`"
        ));
    }
    let rest = &body[c + 1..];
    if rest.is_empty() {
        return Ok((key, ""));
    }
    let rb = rest.as_bytes();
    if rb[0] != b' ' || rb.len() < 2 || rb[1] == b' ' {
        return Err(format!("{where_str}: not `key: value`"));
    }
    Ok((key, &rest[1..]))
}

fn parse_map(lines: &[&str], i: &mut usize, ind: usize, depth: usize) -> Result<YNode, String> {
    let mut entries: Vec<(String, YNode)> = Vec::new();
    while *i < lines.len() {
        let l = lines[*i];
        let li = indent_of(l);
        if li < ind {
            break;
        }
        if li > ind {
            return Err(format!("line {}: indented past its map", *i + 1));
        }
        if l[li..].starts_with("- ") {
            return Err(format!("line {}: a list item where a key belongs", *i + 1));
        }
        let (key, rest) = keyed(l, ind, *i)?;
        if entries.iter().any(|(k, _)| k == key) {
            return Err(format!("line {}: a duplicate key `{key}`", *i + 1));
        }
        *i += 1;
        if !rest.is_empty() {
            let s = scalar(rest, *i - 1)?;
            entries.push((key.to_owned(), YNode::Scalar(s)));
            continue;
        }
        if *i >= lines.len() {
            return Err(format!("line {}: `{key}` has no value", *i));
        }
        let ni = indent_of(lines[*i]);
        if lines[*i][ni..].starts_with("- ") && (ni == ind || ni == ind + 2) {
            let mut items = Vec::new();
            while *i < lines.len()
                && indent_of(lines[*i]) == ni
                && lines[*i][ni..].starts_with("- ")
            {
                items.push(scalar(&lines[*i][ni + 2..], *i)?);
                *i += 1;
            }
            entries.push((key.to_owned(), YNode::List(items)));
        } else if ni > ind && depth == 0 {
            let sub = parse_map(lines, i, ni, depth + 1)?;
            entries.push((key.to_owned(), sub));
        } else {
            return Err(format!(
                "line {}: `{key}` has no value this reader takes",
                *i
            ));
        }
    }
    Ok(YNode::Map(entries))
}

fn parse_yaml(text: &str) -> Result<Vec<(String, YNode)>, String> {
    if text.len() > MAX_PARTICIPATION_FILE {
        return Err(format!("the file is {} bytes", text.len()));
    }
    for b in text.bytes() {
        if b == b'\t' || b == b'\r' || (b < 0x20 && b != b'\n') {
            return Err("a control character in the file".into());
        }
    }
    let mut lines: Vec<&str> = text.split('\n').collect();
    if lines.last() == Some(&"") {
        lines.pop();
    }
    for (k, l) in lines.iter().enumerate() {
        if l.trim().is_empty() {
            return Err(format!("line {}: an empty line", k + 1));
        }
        if l.ends_with(' ') {
            return Err(format!("line {}: trailing white space", k + 1));
        }
    }
    let mut i = 0usize;
    let YNode::Map(m) = parse_map(&lines, &mut i, 0, 0)? else {
        unreachable!();
    };
    if i != lines.len() {
        return Err(format!("line {}: not part of the map", i + 1));
    }
    Ok(m)
}

fn get<'a>(m: &'a [(String, YNode)], key: &str) -> Option<&'a YNode> {
    m.iter().find(|(k, _)| k == key).map(|(_, v)| v)
}

fn only(m: &[(String, YNode)], allowed: &[&str], what: &str) -> Result<(), String> {
    for (k, _) in m {
        if !allowed.contains(&k.as_str()) {
            return Err(format!("{what} has an unknown member `{k}`"));
        }
    }
    Ok(())
}

fn hex32(s: &str, what: &str) -> Result<[u8; 32], String> {
    if s.len() != 64 {
        return Err(format!("{what} is not 64 hex digits"));
    }
    let mut out = [0u8; 32];
    hex::decode_to_slice(s, &mut out).map_err(|_| format!("{what} is not hex"))?;
    Ok(out)
}

fn scalar_at<'a>(m: &'a [(String, YNode)], key: &str, what: &str) -> Result<&'a str, String> {
    match get(m, key) {
        Some(YNode::Scalar(s)) => Ok(s.as_str()),
        _ => Err(format!("{what}.{key} is not a value")),
    }
}

fn list_at<'a>(m: &'a [(String, YNode)], key: &str, what: &str) -> Result<&'a [String], String> {
    match get(m, key) {
        Some(YNode::List(l)) => Ok(l.as_slice()),
        _ => Err(format!("{what}.{key} is not a list")),
    }
}

/// Maps `participation_data.yaml` into `ParticipationDataResponse_Ok`.
pub fn map_participation(text: &str) -> Result<t::ParticipationDataResponse_Ok, String> {
    let root = parse_yaml(text)?;
    const W: &str = "participation data";
    only(&root, &["stakeholder_identities", "blend"], W)?;
    let ids = list_at(&root, "stakeholder_identities", W)?;
    let mut keys = Vec::with_capacity(ids.len());
    for (i, s) in ids.iter().enumerate() {
        keys.push(hex32(s, &format!("{W}.stakeholder_identities[{i}]"))?);
    }
    let blend = match get(&root, "blend") {
        None => {
            if keys.len() != 3 {
                return Err(format!(
                    "{W} has {} identities and no Blend",
                    keys.len()
                ));
            }
            None
        }
        Some(node) => {
            const BW: &str = "participation data.blend";
            let YNode::Map(bm) = node else {
                return Err(format!("{BW} is not a map"));
            };
            only(
                bm,
                &[
                    "provider_id",
                    "zk_id",
                    "locators",
                    "service_type",
                    "declaration_id",
                ],
                BW,
            )?;
            if scalar_at(bm, "service_type", BW)? != "BN" {
                return Err(format!("{BW}.service_type is not BN"));
            }
            let locs = list_at(bm, "locators", BW)?;
            if locs.is_empty() || locs.len() > 8 {
                return Err(format!("{BW}.locators has {} items", locs.len()));
            }
            let mut bounded_locs = Vec::with_capacity(locs.len());
            for (i, l) in locs.iter().enumerate() {
                if l.len() > 512 {
                    return Err(format!("{BW}.locators[{i}] is {} bytes", l.len()));
                }
                let bt = BoundedText::<1, 512>::new(l.clone())
                    .map_err(|_| format!("{BW}.locators[{i}] is not valid bounded text"))?;
                bounded_locs.push(bt);
            }
            let provider_id = hex32(scalar_at(bm, "provider_id", BW)?, &format!("{BW}.provider_id"))?;
            let zk_id = hex32(scalar_at(bm, "zk_id", BW)?, &format!("{BW}.zk_id"))?;
            let declaration_id = hex32(
                scalar_at(bm, "declaration_id", BW)?,
                &format!("{BW}.declaration_id"),
            )?;
            if keys.len() != 4 || keys[3] != zk_id {
                return Err(format!("{W}: the identities do not end with the Blend zk id"));
            }
            Some(t::BlendParticipation {
                declaration_id: t::Hash(declaration_id),
                locators: bounded_locs,
                provider_id: t::Key(provider_id),
                service_type: t::ServiceType,
                zk_id: t::Key(zk_id),
            })
        }
    };
    Ok(t::ParticipationDataResponse_Ok {
        blend,
        leader_funding_key: t::Key(keys[1]),
        sdp_funding_key: t::Key(keys[2]),
        stake_key: t::Key(keys[0]),
    })
}
