//! The spend records (stepN-5-plan.md §4.4; Q1 (a)): what `spend_status` answers,
//! and what a reused `request_id` finds.
//!
//! File: `<state_dir>/spends.cbor`, mode 0600, deterministic CBOR map with `format`
//! (`"logos-core-nim.blockchain.spends.v1"`) and `records`.

use std::fs;
use std::path::{Path, PathBuf};
use std::time::{Instant, SystemTime, UNIX_EPOCH};

use ::logos_sdk::cbor::{self, Value as CborValue};

use crate::blake3::Blake3Hasher;
use crate::keystore::tmp_of;
use crate::sys;

pub const SPENDS_NAME: &str = "spends.cbor";
pub const SPENDS_FORMAT: &str = "logos-core-nim.blockchain.spends.v1";
/// [IMPL] a finished record's minimum life (10 minutes).
pub const SPEND_KEEP_MS: i64 = 10 * 60 * 1000;
/// [IMPL] records at most (§4.4: about 150 KB).
pub const SPEND_CAP: usize = 1024;
pub const REQUEST_ID_LEN: usize = 16;

/// [IMPL] The library's texts for a wallet that cannot fund a spend, which
/// the module answers as `spend-refused`.
pub const INSUFFICIENT_FUNDS: &[&str] = &[
    // wallet/src/error.rs, `WalletError::InsufficientFunds`
    "Wallet does not have enough funds",
    // c-bindings/src/api/wallet.rs, `channel_deposit`
    "Insufficient funds to cover deposit amount",
];

pub fn refused_for_funds(message: &str) -> bool {
    INSUFFICIENT_FUNDS.iter().any(|t| message.contains(t))
}

/// [IMPL] The texts of a reply that was lost: a service of the node took the
/// spend's request and ended before it answered, as all do when one of them
/// panics. The transaction may be posted by then, so the spend is recorded
/// `interrupted`, not `failed`.
///
/// Some of them also come from a request made before the post. The record then
/// says less than is true, which costs a look at the chain; the other way round
/// costs a second payment. A text that the library changes falls back to
/// `failed`, so the unit tests hold each one to its source.
pub const REPLY_LOST: &[&str] = &[
    // services/api/src/http/mempool.rs, `add_tx`: the transfer and the deposits
    "Failed to add tx",
    // services/chain/chain-leader/src/api.rs and services/pow/src/api.rs, `claim`
    // ("while receiving Claim response"); services/blend/src/api.rs, `publish`,
    // inside the PoW service ("while receiving Blend")
    "while receiving",
    // tokio's `RecvError`, passed on by services/chain/chain-leader/src/mempool/adapter.rs,
    // services/api/src/http/blend.rs (`join_as_core`) and services/sdp/src/api.rs
    "channel closed",
    // services/sdp/src/mempool.rs, `MempoolAdapterError::ChannelRecv`: a
    // declaration or a withdrawal, inside the SDP service
    "Channel receive error",
    // node.rs, `make_sdp_request`: `blend_withdraw`. Its status does not tell it
    // apart: `current_era` gives STATUS_CHANNEL_RECV_ERROR before a deposit's post.
    "Failed to receive from the SDP service",
];

pub fn reply_lost(message: &str) -> bool {
    REPLY_LOST.iter().any(|t| message.contains(t))
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum SpendState {
    Running = 0,
    Interrupted = 1,
    Failed = 2,
    Done = 3,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum SpendOutcome {
    None = 0,
    Submitted = 1,
    Withdrawn = 2,
    Declared = 3,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Lookup {
    None,
    Reused,
    Running,
    Interrupted,
    Finished,
}

#[derive(Clone, Debug)]
pub struct SpendRecord {
    pub id: [u8; REQUEST_ID_LEN],
    pub digest: [u8; 32],
    pub state: SpendState,
    pub code: String,
    pub outcome: SpendOutcome,
    pub hash: [u8; 32],
    pub unlocks_at_epoch: u32,
    pub included: bool,
    pub header_id: [u8; 32],
    pub slot: u64,
    pub started_ms: i64,
    pub ended_ms: i64,
    /// [IMPL] (n5-2b) cached deterministic CBOR encoding of this record; cleared on mutation.
    enc: Vec<u8>,
}

impl SpendRecord {
    pub fn new_running(id: [u8; REQUEST_ID_LEN], digest: [u8; 32], started_ms: i64) -> Self {
        Self {
            id,
            digest,
            state: SpendState::Running,
            code: String::new(),
            outcome: SpendOutcome::None,
            hash: [0u8; 32],
            unlocks_at_epoch: 0,
            included: false,
            header_id: [0u8; 32],
            slot: 0,
            started_ms,
            ended_ms: 0,
            enc: Vec::new(),
        }
    }

    pub fn awaiting_block(&self) -> bool {
        self.state == SpendState::Done
            && matches!(self.outcome, SpendOutcome::Submitted | SpendOutcome::Withdrawn)
            && !self.included
    }

    fn to_cbor_value(&self) -> CborValue {
        let mut entries: Vec<(CborValue, CborValue)> = vec![
            (
                CborValue::text("id"),
                CborValue::Bytes(self.id.to_vec()),
            ),
            (
                CborValue::text("digest"),
                CborValue::Bytes(self.digest.to_vec()),
            ),
            (
                CborValue::text("state"),
                CborValue::Uint(u64::from(self.state as u8)),
            ),
            (
                CborValue::text("started"),
                CborValue::Uint(self.started_ms.max(0) as u64),
            ),
            (
                CborValue::text("ended"),
                CborValue::Uint(self.ended_ms.max(0) as u64),
            ),
        ];
        if self.state == SpendState::Failed {
            entries.push((
                CborValue::text("code"),
                CborValue::text(&self.code),
            ));
        }
        if self.state == SpendState::Done {
            entries.push((
                CborValue::text("outcome"),
                CborValue::Uint(u64::from(self.outcome as u8)),
            ));
            entries.push((
                CborValue::text("hash"),
                CborValue::Bytes(self.hash.to_vec()),
            ));
            if self.outcome == SpendOutcome::Withdrawn {
                entries.push((
                    CborValue::text("unlocks"),
                    CborValue::Uint(u64::from(self.unlocks_at_epoch)),
                ));
            }
            if self.included {
                entries.push((
                    CborValue::text("header_id"),
                    CborValue::Bytes(self.header_id.to_vec()),
                ));
                entries.push((
                    CborValue::text("slot"),
                    CborValue::Uint(self.slot),
                ));
            }
        }
        CborValue::Map(entries)
    }

    fn encode_cbor(&self) -> Vec<u8> {
        cbor::encode(&self.to_cbor_value()).unwrap_or_default()
    }
}

#[derive(Clone, Debug)]
pub struct SpendBook {
    pub path: PathBuf,
    recs: Vec<SpendRecord>,
    pub keep_ms: i64,
    pub cap: usize,
    pub writes: usize,
    pub last_write_ms: f64,
    pub max_write_ms: f64,
    pub write_ms: Vec<f64>,
    pub max_encode_ms: f64,
}

pub fn spends_path(state_dir: &Path) -> PathBuf {
    state_dir.join(SPENDS_NAME)
}

pub fn now_ms() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as i64)
        .unwrap_or(0)
}

/// [IMPL] BLAKE3 over `method_name`, a zero byte, and the request's deterministic
/// CBOR encoding without `request_id`.
pub fn digest_of_cbor_bytes(method_name: &str, encoded_request: &[u8]) -> [u8; 32] {
    let stripped_bytes = match cbor::decode(encoded_request, &cbor::DecodeOptions::PAYLOAD) {
        Ok(CborValue::Map(entries)) => {
            let filtered: Vec<(CborValue, CborValue)> = entries
                .into_iter()
                .filter(|(k, _)| k.as_str() != Some("request_id"))
                .collect();
            cbor::encode(&CborValue::Map(filtered)).unwrap_or_default()
        }
        _ => cbor::encode(&CborValue::Map(Vec::new())).unwrap_or_default(),
    };
    let mut h = Blake3Hasher::new();
    h.update(method_name.as_bytes());
    h.update(&[0u8]);
    h.update(&stripped_bytes);
    h.finalize()
}

pub fn digest_of<T: ::logos_sdk::typed::Encode>(method_name: &str, request: &T) -> [u8; 32] {
    let mut buf = Vec::new();
    request.encode(&mut buf);
    digest_of_cbor_bytes(method_name, &buf)
}

fn write_major_head(out: &mut Vec<u8>, major: u8, n: u64) {
    let hi = major << 5;
    if n < 24 {
        out.push(hi | (n as u8));
    } else if n <= u64::from(u8::MAX) {
        out.push(hi | 24);
        out.push(n as u8);
    } else if n <= u64::from(u16::MAX) {
        out.push(hi | 25);
        out.extend_from_slice(&(n as u16).to_be_bytes());
    } else if n <= u64::from(u32::MAX) {
        out.push(hi | 26);
        out.extend_from_slice(&(n as u32).to_be_bytes());
    } else {
        out.push(hi | 27);
        out.extend_from_slice(&n.to_be_bytes());
    }
}

impl SpendBook {
    pub fn new(path: PathBuf, keep_ms: i64, cap: usize) -> Self {
        Self {
            path,
            recs: Vec::new(),
            keep_ms,
            cap,
            writes: 0,
            last_write_ms: 0.0,
            max_write_ms: 0.0,
            write_ms: Vec::new(),
            max_encode_ms: 0.0,
        }
    }

    pub fn records(&self) -> &[SpendRecord] {
        &self.recs
    }

    pub fn full_encode(&self) -> Vec<u8> {
        let items: Vec<CborValue> = self.recs.iter().map(SpendRecord::to_cbor_value).collect();
        let top = CborValue::Map(vec![
            (
                CborValue::text("format"),
                CborValue::text(SPENDS_FORMAT),
            ),
            (
                CborValue::text("records"),
                CborValue::Array(items),
            ),
        ]);
        cbor::encode(&top).unwrap_or_default()
    }

    /// [IMPL] (n5-2b) Incremental encoding from per-record cached deterministic CBOR bytes.
    /// Produces byte-for-byte identical output to [`Self::full_encode`]: `"format"` (len 6)
    /// sorts before `"records"` (len 7) in RFC 8949 deterministic CBOR.
    pub fn encode_book(&mut self) -> Vec<u8> {
        let mut size = 0usize;
        for r in &mut self.recs {
            if r.enc.is_empty() {
                r.enc = r.encode_cbor();
            }
            size += r.enc.len();
        }
        let mut head = Vec::with_capacity(64);
        write_major_head(&mut head, 5, 2);
        cbor::write_text(&mut head, "format");
        cbor::write_text(&mut head, SPENDS_FORMAT);
        cbor::write_text(&mut head, "records");
        write_major_head(&mut head, 4, self.recs.len() as u64);
        let mut out = Vec::with_capacity(head.len() + size);
        out.extend_from_slice(&head);
        for r in &self.recs {
            out.extend_from_slice(&r.enc);
        }
        out
    }

    pub fn cached_bytes(&self) -> usize {
        self.recs.iter().map(|r| r.enc.len()).sum()
    }

    pub fn note_write(&mut self, ms: f64) {
        self.writes += 1;
        self.last_write_ms = ms;
        if ms > self.max_write_ms {
            self.max_write_ms = ms;
        }
        if self.write_ms.len() < 4096 {
            self.write_ms.push(ms);
        }
    }

    pub fn encoded(&mut self) -> Vec<u8> {
        let t0 = Instant::now();
        let bytes = self.encode_book();
        let ms = t0.elapsed().as_secs_f64() * 1e3;
        if ms > self.max_encode_ms {
            self.max_encode_ms = ms;
        }
        bytes
    }

    pub fn save(&mut self) -> Result<(), String> {
        let bytes = self.encoded();
        let t0 = Instant::now();
        let res = sys::write_durable(&self.path, &bytes);
        self.note_write(t0.elapsed().as_secs_f64() * 1e3);
        res
    }

    pub fn load(state_dir: &Path, keep_ms: i64) -> Result<(Self, usize), String> {
        let mut b = Self::new(spends_path(state_dir), keep_ms, SPEND_CAP);
        let tmp = tmp_of(&b.path);
        if tmp.exists() {
            fs::remove_file(&tmp)
                .map_err(|e| format!("cannot remove {}: {e}", tmp.display()))?;
        }
        if !b.path.exists() {
            return Ok((b, 0));
        }
        let data = fs::read(&b.path)
            .map_err(|e| format!("cannot read {}: {e}", b.path.display()))?;
        let rs = decode_book(&data)
            .map_err(|e| format!("{} cannot be read: {e}", b.path.display()))?;
        b.recs = rs;
        let mut cut = 0usize;
        for r in &mut b.recs {
            if r.state == SpendState::Running {
                r.state = SpendState::Interrupted;
                r.enc.clear();
                cut += 1;
            }
        }
        if cut > 0 {
            b.save()?;
        }
        Ok((b, cut))
    }

    pub fn find(&self, id: &[u8]) -> Option<usize> {
        self.recs.iter().position(|r| r.id.as_slice() == id)
    }

    pub fn lookup(&self, id: &[u8], digest: &[u8; 32]) -> (Lookup, Option<usize>) {
        let Some(i) = self.find(id) else {
            return (Lookup::None, None);
        };
        let r = &self.recs[i];
        if &r.digest != digest {
            return (Lookup::Reused, Some(i));
        }
        let lk = match r.state {
            SpendState::Running => Lookup::Running,
            SpendState::Interrupted => Lookup::Interrupted,
            SpendState::Failed | SpendState::Done => Lookup::Finished,
        };
        (lk, Some(i))
    }

    fn evictable(&self, now: i64) -> Option<usize> {
        self.recs.iter().position(|r| {
            matches!(r.state, SpendState::Failed | SpendState::Done)
                && now.saturating_sub(r.ended_ms) >= self.keep_ms
        })
    }

    pub fn has_room(&self, now: i64) -> bool {
        self.recs.len() < self.cap || self.evictable(now).is_some()
    }

    pub fn begin(&mut self, id: [u8; REQUEST_ID_LEN], digest: [u8; 32]) -> Result<(), String> {
        let now = now_ms();
        if self.recs.len() >= self.cap {
            let Some(i) = self.evictable(now) else {
                return Err("the record table is full".into());
            };
            self.recs.remove(i);
        }
        self.recs.push(SpendRecord::new_running(id, digest, now));
        Ok(())
    }

    pub fn drop_id(&mut self, id: &[u8]) {
        if let Some(i) = self.find(id) {
            self.recs.remove(i);
        }
    }

    pub fn finish_failed(&mut self, i: usize, code: impl Into<String>) {
        self.recs[i].state = SpendState::Failed;
        self.recs[i].code = code.into();
        self.recs[i].ended_ms = now_ms();
        self.recs[i].enc.clear();
    }

    /// The spend ended, and what became of it is not known.
    pub fn finish_interrupted(&mut self, i: usize) {
        self.recs[i].state = SpendState::Interrupted;
        self.recs[i].ended_ms = now_ms();
        self.recs[i].enc.clear();
    }

    pub fn finish_done(
        &mut self,
        i: usize,
        outcome: SpendOutcome,
        hash: [u8; 32],
        unlocks_at_epoch: u32,
    ) {
        self.recs[i].state = SpendState::Done;
        self.recs[i].outcome = outcome;
        self.recs[i].hash = hash;
        self.recs[i].unlocks_at_epoch = unlocks_at_epoch;
        self.recs[i].ended_ms = now_ms();
        self.recs[i].enc.clear();
    }

    pub fn mark_included(&mut self, hash: &[u8; 32], header_id: &[u8; 32], slot: u64) -> bool {
        let mut changed = false;
        for r in &mut self.recs {
            if r.awaiting_block() && &r.hash == hash {
                r.included = true;
                r.header_id = *header_id;
                r.slot = slot;
                r.enc.clear();
                changed = true;
            }
        }
        changed
    }

    #[cfg(test)]
    pub fn add_record(&mut self, mut r: SpendRecord) {
        r.enc.clear();
        self.recs.push(r);
    }

    #[cfg(test)]
    pub fn replace_record(&mut self, i: usize, mut r: SpendRecord) {
        r.enc.clear();
        self.recs[i] = r;
    }
}

fn cbor_uint(m: &CborValue, key: &str, what: &str) -> Result<u64, String> {
    match m.get(key) {
        Some(CborValue::Uint(v)) => Ok(*v),
        _ => Err(format!("{what}.{key} is not an unsigned integer")),
    }
}

fn cbor_bytes<const N: usize>(m: &CborValue, key: &str, what: &str) -> Result<[u8; N], String> {
    match m.get(key) {
        Some(CborValue::Bytes(b)) if b.len() == N => {
            let mut arr = [0u8; N];
            arr.copy_from_slice(b);
            Ok(arr)
        }
        _ => Err(format!("{what}.{key} is not {N} bytes")),
    }
}

fn read_record(v: &CborValue, what: &str) -> Result<SpendRecord, String> {
    let CborValue::Map(entries) = v else {
        return Err(format!("{what} is not a map"));
    };
    const KNOWN: &[&str] = &[
        "id",
        "digest",
        "state",
        "started",
        "ended",
        "code",
        "outcome",
        "hash",
        "unlocks",
        "header_id",
        "slot",
    ];
    for (k, _) in entries {
        match k.as_str() {
            Some(s) if KNOWN.contains(&s) => {}
            _ => return Err(format!("{what} has an unknown member")),
        }
    }
    let id = cbor_bytes::<REQUEST_ID_LEN>(v, "id", what)?;
    let digest = cbor_bytes::<32>(v, "digest", what)?;
    let state_u = cbor_uint(v, "state", what)?;
    let state = match state_u {
        0 => SpendState::Running,
        1 => SpendState::Interrupted,
        2 => SpendState::Failed,
        3 => SpendState::Done,
        _ => return Err(format!("{what}.state is unknown")),
    };
    let started_ms = cbor_uint(v, "started", what)? as i64;
    let ended_ms = cbor_uint(v, "ended", what)? as i64;
    let mut rec = SpendRecord {
        id,
        digest,
        state,
        code: String::new(),
        outcome: SpendOutcome::None,
        hash: [0u8; 32],
        unlocks_at_epoch: 0,
        included: false,
        header_id: [0u8; 32],
        slot: 0,
        started_ms,
        ended_ms,
        enc: Vec::new(),
    };
    match state {
        SpendState::Failed => match v.get("code").and_then(CborValue::as_str) {
            Some(c) if !c.is_empty() && c.len() <= 64 => {
                rec.code = c.to_owned();
            }
            _ => return Err(format!("{what}.code is not a code")),
        },
        SpendState::Done => {
            let o = cbor_uint(v, "outcome", what)?;
            rec.outcome = match o {
                1 => SpendOutcome::Submitted,
                2 => SpendOutcome::Withdrawn,
                3 => SpendOutcome::Declared,
                _ => return Err(format!("{what}.outcome is unknown")),
            };
            rec.hash = cbor_bytes::<32>(v, "hash", what)?;
            if rec.outcome == SpendOutcome::Withdrawn {
                let u = cbor_uint(v, "unlocks", what)?;
                if u > u64::from(u32::MAX) {
                    return Err(format!("{what}.unlocks is past 2^32-1"));
                }
                rec.unlocks_at_epoch = u as u32;
            }
            if v.get("header_id").is_some() {
                rec.included = true;
                rec.header_id = cbor_bytes::<32>(v, "header_id", what)?;
                rec.slot = cbor_uint(v, "slot", what)?;
            }
        }
        SpendState::Running | SpendState::Interrupted => {}
    }
    Ok(rec)
}

pub fn decode_book(data: &[u8]) -> Result<Vec<SpendRecord>, String> {
    let top = cbor::decode(data, &cbor::DecodeOptions::PAYLOAD)
        .map_err(|e| format!("not deterministic CBOR: {e:?}"))?;
    let CborValue::Map(entries) = &top else {
        return Err("not a map of `format` and `records`".into());
    };
    if entries.len() != 2 {
        return Err("not a map of `format` and `records`".into());
    }
    match top.get("format").and_then(CborValue::as_str) {
        Some(f) if f == SPENDS_FORMAT => {}
        _ => return Err("an unknown format".into()),
    }
    let Some(CborValue::Array(items)) = top.get("records") else {
        return Err("`records` is not a list".into());
    };
    if items.len() > SPEND_CAP {
        return Err(format!("more than {SPEND_CAP} records"));
    }
    let mut rs: Vec<SpendRecord> = Vec::with_capacity(items.len());
    for (i, v) in items.iter().enumerate() {
        let r = read_record(v, &format!("records[{i}]"))?;
        if rs.iter().any(|o| o.id == r.id) {
            return Err(format!("records[{i}] repeats an id"));
        }
        rs.push(r);
    }
    Ok(rs)
}
