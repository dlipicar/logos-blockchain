//! The typed configuration as the library's user configuration (stepN-3-plan.md §3.3, §3.4; G422).
//!
//! `check` is `init`'s step 1: bounds and forms the schema cannot express.
//! `render` produces the sparse user configuration YAML written to
//! `<state_dir>/run/user_config.yaml` at every `_init`.

use crate::generated::blockchain_module_types::configuration::blockchain_config as cfg;
use crate::sending::SendLimits;

/// [IMPL] bounds the configuration schema's comments give (§3.3).
pub const MAX_INITIAL_PEERS: usize = 64;
pub const MAX_UPDATE_INTERVAL: u32 = 86_400;
pub const MAX_BOOTSTRAP_PERIOD: u32 = 86_400;
/// [IMPL] G474's bounds.
pub const MAX_POW_THREADS: u16 = 64;
pub const MAX_POW_TICKETS: u16 = 64;
pub const MAX_CLAIM_TICK: u32 = 86_400;
/// [IMPL] the library's HTTP API is never started (`node::start_lb_node`, the
/// owner's O5). The library still reads its address, so it names loopback and
/// an OS-assigned port, not the library's default.
pub const API_LISTEN_ADDRESS: &str = "127.0.0.1:0";

#[derive(Clone, Debug)]
pub struct Rendered {
    pub yaml: String,
    pub bootstrap_period: Option<u32>,
}

fn digits_value(s: &str) -> u32 {
    let mut acc = 0u32;
    for b in s.bytes() {
        acc = acc * 10 + u32::from(b - b'0');
    }
    acc
}

/// Four decimal octets, no leading zeros.
pub fn is_ipv4_literal(s: &str) -> bool {
    let parts: Vec<&str> = s.split('.').collect();
    if parts.len() != 4 {
        return false;
    }
    for p in parts {
        if p.is_empty() || p.len() > 3 || (p.len() > 1 && p.starts_with('0')) {
            return false;
        }
        if !p.bytes().all(|b| b.is_ascii_digit()) {
            return false;
        }
        if digits_value(p) > 255 {
            return false;
        }
    }
    true
}

fn plain_text(s: &str) -> bool {
    s.bytes().all(|b| b > 0x20 && b != 0x7F)
}

pub fn is_multiaddr(s: &str) -> bool {
    s.len() > 1 && s.starts_with('/') && plain_text(s)
}

/// The text after the last `/p2p/`: the peer id for IBD dialing.
pub fn peer_id_of(multiaddr: &str) -> Option<&str> {
    let at = multiaddr.rfind("/p2p/")?;
    let id = &multiaddr[at + 5..];
    if id.is_empty() || id.contains('/') {
        return None;
    }
    Some(id)
}

fn valid_port(s: &str) -> bool {
    if s.is_empty() || s.len() > 5 || !s.bytes().all(|b| b.is_ascii_digit()) {
        return false;
    }
    let n = digits_value(s);
    (1..=65535).contains(&n)
}

/// `host:port`, the host a name, an IPv4 literal or a bracketed IPv6 literal.
pub fn is_host_port(s: &str) -> bool {
    if !plain_text(s) {
        return false;
    }
    if s.starts_with('[') {
        let Some(close) = s.find("]:") else {
            return false;
        };
        return close > 1 && valid_port(&s[close + 2..]);
    }
    let Some(at) = s.rfind(':') else {
        return false;
    };
    if at == 0 || s[..at].contains(':') {
        return false;
    }
    valid_port(&s[at + 1..])
}

fn level_name(l: &cfg::Log_Level) -> &'static str {
    // Matches `blockchain_module_types.rs` `Log_Level` arms:
    // Arm0 = "info", Arm1 = "warn", Arm2 = "debug", Arm3 = "error", Arm4 = "trace".
    match l {
        cfg::Log_Level::Arm0 => "INFO",
        cfg::Log_Level::Arm1 => "WARN",
        cfg::Log_Level::Arm2 => "DEBUG",
        cfg::Log_Level::Arm3 => "ERROR",
        cfg::Log_Level::Arm4 => "TRACE",
    }
}

/// `target=level` items separated by commas, as `RUST_LOG` writes them;
/// a bare level is the default target `*`.
pub fn filter_entries(filter: &str) -> Result<Vec<(String, String)>, String> {
    let mut entries = Vec::new();
    for raw in filter.split(',') {
        let item = raw.trim();
        if item.is_empty() {
            return Err("log.filter has an empty item".into());
        }
        let (target, level) = match item.find('=') {
            None => ("*", item),
            Some(at) => (&item[..at], &item[at + 1..]),
        };
        if target.is_empty() || !plain_text(target) {
            return Err(format!("log.filter names an invalid target: {item}"));
        }
        let up = level.to_ascii_uppercase();
        if !matches!(up.as_str(), "ERROR" | "WARN" | "INFO" | "DEBUG" | "TRACE") {
            return Err(format!("log.filter names an invalid level: {item}"));
        }
        entries.push((target.to_owned(), up));
    }
    Ok(entries)
}

/// What `public_send` offers strangers; without the member, nothing.
pub fn send_limits(c: &cfg::Root) -> Result<Option<SendLimits>, String> {
    let Some(s) = &c.public_send else {
        return Ok(None);
    };
    SendLimits::new(
        s.kinds.iter().map(|k| k.as_str()),
        s.max_size,
        s.max_operations,
        s.max_waiting,
        s.proofs_per_second,
    )
}

/// [IMPL] §3.6 `initModule` step 1: bounds and forms the schema leaves to the module.
pub fn check(c: &cfg::Root) -> Result<(), String> {
    send_limits(c)?;
    let n = &c.network;
    let host = n.listen_host.as_str();
    if !is_ipv4_literal(host) {
        return Err(format!("network.listen_host must be an IPv4 literal: {host}"));
    }
    if n.port == 0 {
        return Err("network.port must be 1 to 65535".into());
    }
    if c.blend.port == 0 {
        return Err("blend.port must be 1 to 65535".into());
    }
    if c.blend.port == n.port {
        return Err("network.port and blend.port must differ".into());
    }
    if let Some(peers) = &n.initial_peers {
        if peers.len() > MAX_INITIAL_PEERS {
            return Err(format!(
                "network.initial_peers holds more than {MAX_INITIAL_PEERS} entries"
            ));
        }
        for p in peers {
            if !is_multiaddr(p.as_str()) {
                return Err(format!(
                    "network.initial_peers holds a value that is not a multiaddr: {}",
                    p.as_str()
                ));
            }
        }
    }
    // Network_Nat: Arm0 = "static", Arm1 = "traversal".
    match n.nat {
        cfg::Network_Nat::Arm0 => {
            let Some(ext) = &n.external_address else {
                return Err("network.nat \"static\" needs network.external_address".into());
            };
            if !is_multiaddr(ext.as_str()) {
                return Err("network.external_address is not a multiaddr".into());
            }
        }
        cfg::Network_Nat::Arm1 => {
            if n.external_address.is_some() {
                return Err(
                    "network.external_address is only taken with network.nat \"static\"".into(),
                );
            }
        }
    }
    if !is_host_port(c.time.ntp_server.as_str()) {
        return Err(format!(
            "time.ntp_server must be host:port: {}",
            c.time.ntp_server.as_str()
        ));
    }
    if let Some(s) = c.time.update_interval {
        if !(1..=MAX_UPDATE_INTERVAL).contains(&s) {
            return Err(format!(
                "time.update_interval must be 1 to {MAX_UPDATE_INTERVAL} seconds"
            ));
        }
    }
    if let Some(cr) = &c.cryptarchia {
        if cr.prolonged_bootstrap_period > MAX_BOOTSTRAP_PERIOD {
            return Err(format!(
                "cryptarchia.prolonged_bootstrap_period must be 0 to {MAX_BOOTSTRAP_PERIOD} seconds"
            ));
        }
    }
    if let Some(log) = &c.log {
        if let Some(filter) = &log.filter {
            filter_entries(filter.as_str())?;
        }
    }
    if let Some(p) = &c.pow {
        if let Some(t) = p.max_threads {
            if !(1..=MAX_POW_THREADS).contains(&t) {
                return Err(format!("pow.max_threads must be 1 to {MAX_POW_THREADS}"));
            }
        }
        if let Some(t) = p.max_tickets_per_block {
            if !(1..=MAX_POW_TICKETS).contains(&t) {
                return Err(format!(
                    "pow.max_tickets_per_block must be 1 to {MAX_POW_TICKETS}"
                ));
            }
        }
        if let Some(t) = p.claim_tick_seconds {
            if !(1..=MAX_CLAIM_TICK).contains(&t) {
                return Err(format!(
                    "pow.claim_tick_seconds must be 1 to {MAX_CLAIM_TICK}"
                ));
            }
        }
    }
    // Root_Deployment: Arm0(DeploymentFile), Arm1 = "built-in".
    if let cfg::Root_Deployment::Arm0(df) = &c.deployment {
        let f = df.file.0.as_str();
        if !f.starts_with('/') {
            return Err(format!("deployment.file must be an absolute path: {f}"));
        }
    }
    Ok(())
}

fn q(s: &str) -> String {
    serde_json::to_string(s).unwrap_or_else(|_| "\"\"".into())
}

fn push_line(y: &mut String, indent: usize, s: &str) {
    for _ in 0..indent {
        y.push(' ');
    }
    y.push_str(s);
    y.push('\n');
}

/// Renders the sparse user configuration YAML for `c` (only call after `check` passed).
pub fn render(c: &cfg::Root, state_dir: &str, version: &str) -> Rendered {
    let mut y = String::with_capacity(2048);
    let mut bootstrap_period = None;

    push_line(&mut y, 0, &format!("version: {}", q(version)));
    push_line(&mut y, 0, "kms:");
    push_line(
        &mut y,
        2,
        &format!("keystore: {}", q(&format!("{state_dir}/keystore.yaml"))),
    );
    push_line(&mut y, 0, "state:");
    push_line(
        &mut y,
        2,
        &format!("base_folder: {}", q(&format!("{state_dir}/node"))),
    );

    let n = &c.network;
    push_line(&mut y, 0, "network:");
    push_line(&mut y, 2, "backend:");
    push_line(&mut y, 4, "swarm:");
    push_line(&mut y, 6, &format!("host: {}", q(n.listen_host.as_str())));
    push_line(&mut y, 6, &format!("port: {}", n.port));
    push_line(&mut y, 6, "nat:");
    match n.nat {
        cfg::Network_Nat::Arm0 => {
            push_line(&mut y, 8, "type: static");
            if let Some(ext) = &n.external_address {
                push_line(&mut y, 8, &format!("external_address: {}", q(ext.as_str())));
            }
        }
        cfg::Network_Nat::Arm1 => {
            push_line(&mut y, 8, "type: traversal");
        }
    }
    let mut peers = Vec::new();
    let mut peer_ids = Vec::new();
    if let Some(list) = &n.initial_peers {
        for p in list {
            peers.push(q(p.as_str()));
            if let Some(id) = peer_id_of(p.as_str()) {
                peer_ids.push(q(id));
            }
        }
    }
    push_line(
        &mut y,
        4,
        &format!("initial_peers: [{}]", peers.join(", ")),
    );

    push_line(&mut y, 0, "blend:");
    push_line(&mut y, 2, "core:");
    push_line(&mut y, 4, "backend:");
    push_line(
        &mut y,
        6,
        &format!(
            "listening_address: {}",
            q(&format!(
                "/ip4/{}/udp/{}/quic-v1",
                n.listen_host.as_str(),
                c.blend.port
            ))
        ),
    );

    push_line(&mut y, 0, "cryptarchia:");
    if let Some(cr) = &c.cryptarchia {
        bootstrap_period = Some(cr.prolonged_bootstrap_period);
        push_line(&mut y, 2, "service:");
        push_line(&mut y, 4, "bootstrap:");
        push_line(
            &mut y,
            6,
            &format!(
                "prolonged_bootstrap_period: {}",
                q(&format!("{}s", cr.prolonged_bootstrap_period))
            ),
        );
    }
    push_line(&mut y, 2, "network:");
    push_line(&mut y, 4, "bootstrap:");
    push_line(&mut y, 6, "ibd:");
    push_line(&mut y, 8, &format!("peers: [{}]", peer_ids.join(", ")));

    push_line(&mut y, 0, "api:");
    push_line(&mut y, 2, "backend:");
    push_line(
        &mut y,
        4,
        &format!("listen_address: {}", q(API_LISTEN_ADDRESS)),
    );

    push_line(&mut y, 0, "time:");
    push_line(&mut y, 2, "backend:");
    push_line(
        &mut y,
        4,
        &format!("server: {}", q(c.time.ntp_server.as_str())),
    );
    if let Some(ui) = c.time.update_interval {
        push_line(&mut y, 4, &format!("update_interval: {}", q(&format!("{ui}s"))));
    }

    push_line(&mut y, 0, "tracing:");
    if let Some(m) = &c.metrics {
        if m.open_metrics == Some(false) {
            push_line(&mut y, 2, "metrics:");
            push_line(&mut y, 4, "open_metrics:");
            push_line(&mut y, 6, "enabled: false");
        }
    }
    push_line(&mut y, 2, "logger:");
    push_line(&mut y, 4, "file: null");
    push_line(&mut y, 4, "loki: null");
    push_line(&mut y, 4, "gelf: null");
    push_line(&mut y, 4, "otlp: null");
    push_line(&mut y, 4, "stdout: false");
    push_line(&mut y, 4, "stderr: true");
    if let Some(l) = &c.log {
        push_line(&mut y, 2, &format!("level: {}", q(level_name(&l.level))));
        if let Some(filter) = &l.filter {
            push_line(&mut y, 2, "filter: !Env");
            push_line(&mut y, 4, "filters:");
            if let Ok(entries) = filter_entries(filter.as_str()) {
                for (target, level) in entries {
                    push_line(&mut y, 6, &format!("{}: {}", q(&target), q(&level)));
                }
            }
        }
    }

    if let Some(p) = &c.pow {
        let any_mining = p.max_threads.is_some() || p.max_tickets_per_block.is_some();
        let any_claim =
            p.auto_claim == Some(false) || p.claim_tick_seconds.is_some();
        if any_mining || any_claim {
            push_line(&mut y, 0, "pow:");
            if any_mining {
                push_line(&mut y, 2, "mining:");
                if let Some(mt) = p.max_threads {
                    push_line(&mut y, 4, &format!("max_threads: {mt}"));
                }
                if let Some(mtb) = p.max_tickets_per_block {
                    push_line(&mut y, 4, &format!("max_tickets_per_block: {mtb}"));
                }
            }
            if any_claim {
                push_line(&mut y, 2, "auto_claim:");
                if p.auto_claim == Some(false) {
                    push_line(&mut y, 4, "targets: []");
                }
                if let Some(tick) = p.claim_tick_seconds {
                    push_line(&mut y, 4, "tick:");
                    push_line(&mut y, 6, "unit: seconds");
                    push_line(&mut y, 6, &format!("value: {tick}"));
                }
            }
        }
    }

    Rendered {
        yaml: y,
        bootstrap_period,
    }
}
