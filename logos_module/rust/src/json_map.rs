//! v2 JSON readers, inverse JSON writers, `BlocksPager`, and text/struct mappers
//! (stepN-5-plan.md §4.2, §4.9; DECISIONS G470).

use ::logos_sdk::typed::{BoundedText, Encode};

use crate::generated::blockchain_module_types::blockchain as t;
use crate::ljson::{parse_strict, JVal};

pub const MAX_LIST_ITEMS: usize = 100_000;
pub const MAX_OPS_PER_TX: usize = 255;
pub const MAX_UNCLES: usize = 255;
pub const MAX_TRANSACTIONS: usize = 65_535;
pub const MAX_NOTES: usize = 255;
pub const MAX_LOCATOR: usize = 512;

/// [IMPL] §4.2: `blocks`' encoded blocks per answer.
pub const BLOCKS_BUDGET: usize = 8 * 1024 * 1024;
/// [IMPL] the library's JSON for one `blocks` window.
pub const MAX_BLOCKS_JSON: usize = 32 * 1024 * 1024;

pub const BLOCKS_WINDOW_FIRST: u64 = 64;
pub const BLOCKS_PER_WINDOW: u64 = 4096;
pub const BLOCKS_CALLS: usize = 16;

#[derive(Clone, Debug)]
pub struct ReadError {
    pub too_large: bool,
    pub what: String,
    pub code: Option<&'static str>,
    pub reason: Option<&'static str>,
}

impl ReadError {
    pub fn unmapped(what: impl Into<String>) -> Self {
        Self {
            too_large: false,
            what: what.into(),
            code: None,
            reason: None,
        }
    }

    pub fn too_large(what: impl Into<String>) -> Self {
        Self {
            too_large: true,
            what: what.into(),
            code: None,
            reason: None,
        }
    }

    pub fn refused(
        what: impl Into<String>,
        code: &'static str,
        reason: &'static str,
    ) -> Self {
        Self {
            too_large: false,
            what: what.into(),
            code: Some(code),
            reason: Some(reason),
        }
    }
}

pub fn fork_digest_of(s: &str) -> Result<t::ForkDigestResponse_Ok, ReadError> {
    if s.len() != 64 {
        return Err(ReadError::unmapped(format!(
            "a fork digest of {} characters",
            s.len()
        )));
    }
    let mut b = [0u8; 32];
    hex::decode_to_slice(s, &mut b)
        .map_err(|_| ReadError::unmapped("a fork digest that is not hex"))?;
    Ok(t::ForkDigestResponse_Ok { fork_digest: b })
}

pub fn digest_hex(b: &[u8]) -> String {
    hex::encode(b)
}

/// [IMPL] `deployment_info`'s guard: the four fork-scoped protocol names carry `digest_hex`.
pub fn names_carry(names: &t::ProtocolNames, digest_hex: &str) -> bool {
    let scope = format!("/logos-blockchain/{digest_hex}/");
    for n in [
        names.blend.as_str(),
        names.cryptarchia.as_str(),
        names.chain_sync.as_str(),
        names.mempool.as_str(),
    ] {
        if n.len() <= scope.len() || !n.starts_with(&scope) {
            return false;
        }
    }
    true
}

pub fn open_metrics_of(s: String) -> Result<t::OpenMetricsResponse_Ok, ReadError> {
    Ok(t::OpenMetricsResponse_Ok { text: s })
}

// --- Strict JSON readers (jreads.nim) ------------------------------------------------

fn list_at<'a>(n: &'a JVal, key: &str, what: &str, bound: usize) -> Result<Vec<&'a JVal>, String> {
    let f = n.field(key, what)?;
    let l = f.as_list(&format!("{what}.{key}"))?;
    if l.len() > bound {
        return Err(format!("{what}.{key} has {} items, past {bound}", l.len()));
    }
    Ok(l)
}

fn hex32_list(n: &JVal, key: &str, what: &str, bound: usize) -> Result<Vec<[u8; 32]>, String> {
    let l = list_at(n, key, what, bound)?;
    let mut out = Vec::with_capacity(l.len());
    for (i, e) in l.iter().enumerate() {
        out.push(e.as_hex_fixed::<32>(&format!("{what}.{key}[{i}]"))?);
    }
    Ok(out)
}

fn service_type_at(n: &JVal, key: &str, what: &str) -> Result<t::ServiceType, String> {
    let s = n.field(key, what)?.as_str(&format!("{what}.{key}"))?;
    if s != "BN" {
        return Err(format!("{what}.{key} is an unknown service type `{s}`"));
    }
    Ok(t::ServiceType)
}

fn locators_at(
    n: &JVal,
    key: &str,
    what: &str,
) -> Result<Vec<BoundedText<1, 512>>, String> {
    let mut l = Vec::new();
    for (i, e) in list_at(n, key, what, 8)?.iter().enumerate() {
        let s = e.as_str(&format!("{what}.{key}[{i}]"))?;
        if s.is_empty() || s.len() > 512 {
            return Err(format!("{what}.{key}[{i}] is {} bytes", s.len()));
        }
        let bt = BoundedText::<1, 512>::new(s.to_owned())
            .map_err(|_| format!("{what}.{key}[{i}] out of bounds"))?;
        l.push(bt);
    }
    if l.is_empty() {
        return Err(format!("{what}.{key} is empty"));
    }
    Ok(l)
}

fn read_note(n: &JVal, what: &str) -> Result<t::Note, String> {
    n.only(&["value", "pk"], what)?;
    let value = n.field("value", what)?.as_u64(&format!("{what}.value"))?;
    let pk = n
        .field("pk", what)?
        .as_hex_fixed::<32>(&format!("{what}.pk"))?;
    Ok(t::Note {
        public_key: t::Key(pk),
        value,
    })
}

fn notes_at(n: &JVal, key: &str, what: &str) -> Result<Vec<t::Note>, String> {
    let l = list_at(n, key, what, MAX_NOTES)?;
    let mut out = Vec::with_capacity(l.len());
    for (i, e) in l.iter().enumerate() {
        out.push(read_note(e, &format!("{what}.{key}[{i}]"))?);
    }
    Ok(out)
}

fn read_leader_proof(n: &JVal, what: &str) -> Result<t::LeaderProof, String> {
    n.only(
        &["proof", "entropy_contribution", "leader_key", "voucher_cm"],
        what,
    )?;
    let proof = n
        .field("proof", what)?
        .as_hex_fixed::<128>(&format!("{what}.proof"))?;
    let entropy_contribution = n
        .field("entropy_contribution", what)?
        .as_hex_fixed::<32>(&format!("{what}.entropy_contribution"))?;
    let leader_key = n
        .field("leader_key", what)?
        .as_hex_fixed::<32>(&format!("{what}.leader_key"))?;
    let voucher_cm = n
        .field("voucher_cm", what)?
        .as_hex_fixed::<32>(&format!("{what}.voucher_cm"))?;
    Ok(t::LeaderProof {
        entropy_contribution: t::Hash(entropy_contribution),
        leader_key: t::Key(leader_key),
        proof,
        voucher_cm: t::Hash(voucher_cm),
    })
}

pub fn read_header(n: &JVal, what: &str) -> Result<t::Header, String> {
    n.only(
        &["slot", "parent_block", "body_root", "proof_of_leadership"],
        what,
    )?;
    let parent = n
        .field("parent_block", what)?
        .as_hex_fixed::<32>(&format!("{what}.parent_block"))?;
    let slot = n.field("slot", what)?.as_u64(&format!("{what}.slot"))?;
    let body_root = n
        .field("body_root", what)?
        .as_hex_fixed::<32>(&format!("{what}.body_root"))?;
    let leader_proof = read_leader_proof(
        n.field("proof_of_leadership", what)?,
        &format!("{what}.proof_of_leadership"),
    )?;
    Ok(t::Header {
        body_root: t::Hash(body_root),
        leader_proof,
        parent: t::HeaderId(parent),
        slot,
    })
}

fn read_groth16_hex(n: &JVal, what: &str) -> Result<t::Groth16Proof, String> {
    n.only(&["pi_a", "pi_b", "pi_c"], what)?;
    let pi_a = n
        .field("pi_a", what)?
        .as_hex_fixed::<32>(&format!("{what}.pi_a"))?;
    let pi_b = n
        .field("pi_b", what)?
        .as_hex_fixed::<64>(&format!("{what}.pi_b"))?;
    let pi_c = n
        .field("pi_c", what)?
        .as_hex_fixed::<32>(&format!("{what}.pi_c"))?;
    Ok(t::Groth16Proof { pi_a, pi_b, pi_c })
}

fn read_groth16_ints(n: &JVal, what: &str) -> Result<t::Groth16Proof, String> {
    n.only(&["pi_a", "pi_b", "pi_c"], what)?;
    let pi_a = n
        .field("pi_a", what)?
        .as_byte_array_fixed::<32>(&format!("{what}.pi_a"))?;
    let pi_b = n
        .field("pi_b", what)?
        .as_byte_array_fixed::<64>(&format!("{what}.pi_b"))?;
    let pi_c = n
        .field("pi_c", what)?
        .as_byte_array_fixed::<32>(&format!("{what}.pi_c"))?;
    Ok(t::Groth16Proof { pi_a, pi_b, pi_c })
}

fn read_activity(n: &JVal, what: &str) -> Result<t::BlendActivityProof, String> {
    n.only(&["Blend"], what)?;
    let w = format!("{what}.Blend");
    let a = n.field("Blend", what)?;
    a.only(
        &[
            "epoch",
            "signing_key",
            "proof_of_quota",
            "proof_of_selection",
        ],
        &w,
    )?;
    let q = a.field("proof_of_quota", &w)?;
    let qw = format!("{w}.proof_of_quota");
    q.only(&["key_nullifier", "proof"], &qw)?;
    let s = a.field("proof_of_selection", &w)?;
    let sw = format!("{w}.proof_of_selection");
    s.only(&["selection_randomness"], &sw)?;
    let epoch = a.field("epoch", &w)?.as_u32(&format!("{w}.epoch"))?;
    let signing_key = a
        .field("signing_key", &w)?
        .as_hex_fixed::<32>(&format!("{w}.signing_key"))?;
    let key_nullifier = q
        .field("key_nullifier", &qw)?
        .as_hex_fixed::<32>(&format!("{qw}.key_nullifier"))?;
    let quota_proof = read_groth16_ints(q.field("proof", &qw)?, &format!("{qw}.proof"))?;
    let selection_randomness = s
        .field("selection_randomness", &sw)?
        .as_hex_fixed::<32>(&format!("{sw}.selection_randomness"))?;
    Ok(t::BlendActivityProof {
        epoch,
        key_nullifier: t::Hash(key_nullifier),
        quota_proof,
        selection_randomness: t::Hash(selection_randomness),
        signing_key: t::Key(signing_key),
    })
}

pub fn read_op(n: &JVal, what: &str) -> Result<t::Op, String> {
    n.only(&["opcode", "payload"], what)?;
    let code = n.field("opcode", what)?.as_u8(&format!("{what}.opcode"))?;
    let p = n.field("payload", what)?;
    let w = format!("{what}.payload");
    match code {
        0x00 => {
            p.only(&["inputs", "outputs"], &w)?;
            let inputs = hex32_list(p, "inputs", &w, MAX_NOTES)?
                .into_iter()
                .map(t::NoteId)
                .collect();
            let outputs = notes_at(p, "outputs", &w)?;
            Ok(t::Op::BlockchainTransferOp(t::TransferOp {
                inputs,
                outputs,
            }))
        }
        0x10 => {
            p.only(
                &[
                    "channel",
                    "parent",
                    "keys",
                    "posting_timeframe",
                    "posting_timeout",
                    "configuration_threshold",
                    "transfer_threshold",
                ],
                &w,
            )?;
            let channel_id = p
                .field("channel", &w)?
                .as_hex_fixed::<32>(&format!("{w}.channel"))?;
            let parent = p
                .field("parent", &w)?
                .as_hex_fixed::<32>(&format!("{w}.parent"))?;
            let keys = hex32_list(p, "keys", &w, 65_535)?
                .into_iter()
                .map(t::Key)
                .collect();
            let posting_timeframe = p
                .field("posting_timeframe", &w)?
                .as_u32(&format!("{w}.posting_timeframe"))?;
            let posting_timeout = p
                .field("posting_timeout", &w)?
                .as_u32(&format!("{w}.posting_timeout"))?;
            let configuration_threshold = p
                .field("configuration_threshold", &w)?
                .as_u16(&format!("{w}.configuration_threshold"))?;
            let transfer_threshold = p
                .field("transfer_threshold", &w)?
                .as_u16(&format!("{w}.transfer_threshold"))?;
            Ok(t::Op::BlockchainChannelConfigOp(t::ChannelConfigOp {
                channel_id: t::Hash(channel_id),
                configuration_threshold,
                keys,
                parent: t::Hash(parent),
                posting_timeframe,
                posting_timeout,
                transfer_threshold,
            }))
        }
        0x11 => {
            p.only(&["channel_id", "inscription", "parent", "signer"], &w)?;
            let channel_id = p
                .field("channel_id", &w)?
                .as_hex_fixed::<32>(&format!("{w}.channel_id"))?;
            let inscription = p
                .field("inscription", &w)?
                .as_hex_bytes(&format!("{w}.inscription"), None)?;
            let parent = p
                .field("parent", &w)?
                .as_hex_fixed::<32>(&format!("{w}.parent"))?;
            let signer = p
                .field("signer", &w)?
                .as_hex_fixed::<32>(&format!("{w}.signer"))?;
            Ok(t::Op::BlockchainChannelInscribeOp(t::ChannelInscribeOp {
                channel_id: t::Hash(channel_id),
                inscription,
                parent: t::Hash(parent),
                signer: t::Key(signer),
            }))
        }
        0x12 => {
            p.only(&["channel_id", "inputs", "metadata"], &w)?;
            let channel_id = p
                .field("channel_id", &w)?
                .as_hex_fixed::<32>(&format!("{w}.channel_id"))?;
            let inputs = hex32_list(p, "inputs", &w, MAX_NOTES)?
                .into_iter()
                .map(t::NoteId)
                .collect();
            let metadata = p
                .field("metadata", &w)?
                .as_byte_array(&format!("{w}.metadata"), None)?;
            Ok(t::Op::BlockchainChannelDepositOp(t::ChannelDepositOp {
                channel_id: t::Hash(channel_id),
                inputs,
                metadata,
            }))
        }
        0x13 => {
            p.only(&["channel_id", "inputs"], &w)?;
            let channel_id = p
                .field("channel_id", &w)?
                .as_hex_fixed::<32>(&format!("{w}.channel_id"))?;
            let inputs = hex32_list(p, "inputs", &w, MAX_NOTES)?
                .into_iter()
                .map(t::NoteId)
                .collect();
            Ok(t::Op::BlockchainChannelWithdrawOp(t::ChannelWithdrawOp {
                channel_id: t::Hash(channel_id),
                inputs,
            }))
        }
        0x14 => {
            p.only(&["channel_id", "inputs", "outputs"], &w)?;
            let channel_id = p
                .field("channel_id", &w)?
                .as_hex_fixed::<32>(&format!("{w}.channel_id"))?;
            let inputs = hex32_list(p, "inputs", &w, MAX_NOTES)?
                .into_iter()
                .map(t::NoteId)
                .collect();
            let outputs = notes_at(p, "outputs", &w)?;
            Ok(t::Op::BlockchainChannelTransferOp(t::ChannelTransferOp {
                channel_id: t::Hash(channel_id),
                inputs,
                outputs,
            }))
        }
        0x20 => {
            p.only(
                &[
                    "service_type",
                    "locators",
                    "provider_id",
                    "zk_id",
                    "service_note_id",
                ],
                &w,
            )?;
            let service_type = service_type_at(p, "service_type", &w)?;
            let locators = locators_at(p, "locators", &w)?;
            let provider_id = p
                .field("provider_id", &w)?
                .as_hex_fixed::<32>(&format!("{w}.provider_id"))?;
            let zk_id = p
                .field("zk_id", &w)?
                .as_hex_fixed::<32>(&format!("{w}.zk_id"))?;
            let service_note_id = p
                .field("service_note_id", &w)?
                .as_hex_fixed::<32>(&format!("{w}.service_note_id"))?;
            Ok(t::Op::BlockchainSdpDeclareOp(t::SdpDeclareOp {
                locators,
                provider_id: t::Key(provider_id),
                service_note_id: t::NoteId(service_note_id),
                service_type,
                zk_id: t::Key(zk_id),
            }))
        }
        0x21 => {
            p.only(&["declaration_id", "nonce"], &w)?;
            let declaration_id = p
                .field("declaration_id", &w)?
                .as_hex_fixed::<32>(&format!("{w}.declaration_id"))?;
            let nonce = p.field("nonce", &w)?.as_u64(&format!("{w}.nonce"))?;
            Ok(t::Op::BlockchainSdpWithdrawOp(t::SdpWithdrawOp {
                declaration_id: t::Hash(declaration_id),
                nonce,
            }))
        }
        0x22 => {
            p.only(&["declaration_id", "nonce", "metadata"], &w)?;
            let declaration_id = p
                .field("declaration_id", &w)?
                .as_hex_fixed::<32>(&format!("{w}.declaration_id"))?;
            let nonce = p.field("nonce", &w)?.as_u64(&format!("{w}.nonce"))?;
            let activity = read_activity(p.field("metadata", &w)?, &format!("{w}.metadata"))?;
            Ok(t::Op::BlockchainSdpActiveOp(t::SdpActiveOp {
                activity,
                declaration_id: t::Hash(declaration_id),
                nonce,
            }))
        }
        0x30 => {
            p.only(&["rewards_root", "voucher_nullifier", "pk"], &w)?;
            let rewards_root = p
                .field("rewards_root", &w)?
                .as_hex_fixed::<32>(&format!("{w}.rewards_root"))?;
            let voucher_nullifier = p
                .field("voucher_nullifier", &w)?
                .as_hex_fixed::<32>(&format!("{w}.voucher_nullifier"))?;
            let pk = p
                .field("pk", &w)?
                .as_hex_fixed::<32>(&format!("{w}.pk"))?;
            Ok(t::Op::BlockchainLeaderClaimOp(t::LeaderClaimOp {
                public_key: t::Key(pk),
                rewards_root: t::Hash(rewards_root),
                voucher_nullifier: t::Hash(voucher_nullifier),
            }))
        }
        0x40 => {
            p.only(&["epoch_nonce", "block_hash", "public_key"], &w)?;
            let epoch_nonce = p
                .field("epoch_nonce", &w)?
                .as_hex_fixed::<32>(&format!("{w}.epoch_nonce"))?;
            let block_hash = p
                .field("block_hash", &w)?
                .as_byte_array_fixed::<32>(&format!("{w}.block_hash"))?;
            let public_key = p
                .field("public_key", &w)?
                .as_hex_fixed::<32>(&format!("{w}.public_key"))?;
            Ok(t::Op::BlockchainPowClaimOp(t::PowClaimOp {
                block_hash: t::Hash(block_hash),
                epoch_nonce: t::Hash(epoch_nonce),
                public_key: t::Key(public_key),
            }))
        }
        _ => Err(format!(
            "{what} has an opcode the mapping does not know: {code}"
        )),
    }
}

fn key_index(s: &str, what: &str) -> Result<u16, String> {
    if s.is_empty() || s.len() > 5 || (s.len() > 1 && s.starts_with('0')) {
        return Err(format!("{what} has a key that is not a u16: `{s}`"));
    }
    if !s.bytes().all(|b| b.is_ascii_digit()) {
        return Err(format!("{what} has a key that is not a u16: `{s}`"));
    }
    let v: u32 = s
        .parse()
        .map_err(|_| format!("{what} has a key that is not a u16: `{s}`"))?;
    if v > 65_535 {
        return Err(format!("{what} has a key past 65535: `{s}`"));
    }
    Ok(v as u16)
}

pub fn read_proof(n: &JVal, what: &str) -> Result<t::OpProof, String> {
    let entries = n.as_obj(what)?;
    if entries.len() != 1 {
        return Err(format!("{what} has {} members, not one", entries.len()));
    }
    let (tag, v) = &entries[0];
    let w = format!("{what}.{tag}");
    match tag.as_str() {
        "Ed25519Sig" => {
            let sig = v.as_hex_fixed::<64>(&w)?;
            Ok(t::OpProof::BlockchainEd25519Proof(t::Ed25519Proof {
                signature: t::Signature(sig),
            }))
        }
        "ZkSig" => {
            let sig = read_groth16_hex(v, &w)?;
            Ok(t::OpProof::BlockchainZkProof(t::ZkProof { signature: sig }))
        }
        "ZkAndEd25519Sigs" => {
            v.only(&["zk_sig", "ed25519_sig"], &w)?;
            let zk_signature = read_groth16_hex(v.field("zk_sig", &w)?, &format!("{w}.zk_sig"))?;
            let ed25519_signature = v
                .field("ed25519_sig", &w)?
                .as_hex_fixed::<64>(&format!("{w}.ed25519_sig"))?;
            Ok(t::OpProof::BlockchainZkAndEd25519Proof(
                t::ZkAndEd25519Proof {
                    ed25519_signature: t::Signature(ed25519_signature),
                    zk_signature,
                },
            ))
        }
        "PoC" => {
            v.only(&["proof"], &w)?;
            let proof = v
                .field("proof", &w)?
                .as_hex_fixed::<128>(&format!("{w}.proof"))?;
            Ok(t::OpProof::BlockchainLeaderClaimProof(
                t::LeaderClaimProof { proof },
            ))
        }
        "ChannelMultiSigProof" => {
            v.only(&["signatures"], &w)?;
            let s = v.field("signatures", &w)?;
            let sw = format!("{w}.signatures");
            let sentries = s.as_obj(&sw)?;
            let mut sigs = Vec::with_capacity(sentries.len());
            for (k, sv) in sentries {
                let idx = key_index(k, &sw)?;
                let sig = sv.as_hex_fixed::<64>(&format!("{sw}.{k}"))?;
                sigs.push(t::ChannelSignature {
                    key_index: idx,
                    signature: t::Signature(sig),
                });
            }
            sigs.sort_by_key(|x| x.key_index);
            Ok(t::OpProof::BlockchainChannelMultiSigProof(
                t::ChannelMultiSigProof { signatures: sigs },
            ))
        }
        "None" => {
            if !v.is_null() {
                return Err(format!("{w} is not null"));
            }
            Ok(t::OpProof::BlockchainNoProof(t::NoProof {}))
        }
        _ => Err(format!(
            "{what} is a proof the mapping does not know: `{tag}`"
        )),
    }
}

pub fn read_transaction(n: &JVal, what: &str) -> Result<t::TransactionData, String> {
    n.only(&["mantle_tx", "ops_proofs"], what)?;
    let m = n.field("mantle_tx", what)?;
    let mw = format!("{what}.mantle_tx");
    m.only(&["fork_digest", "ops"], &mw)?;
    let ops = list_at(m, "ops", &mw, MAX_OPS_PER_TX)?;
    let proofs = list_at(n, "ops_proofs", what, MAX_OPS_PER_TX)?;
    if ops.len() != proofs.len() {
        return Err(format!(
            "{what} has {} ops and {} proofs",
            ops.len(),
            proofs.len()
        ));
    }
    let mut signed = Vec::with_capacity(ops.len());
    for i in 0..ops.len() {
        let op = read_op(ops[i], &format!("{mw}.ops[{i}]"))?;
        let proof = read_proof(proofs[i], &format!("{what}.ops_proofs[{i}]"))?;
        signed.push(t::SignedOp { op, proof });
    }
    let fork_digest = m
        .field("fork_digest", &mw)?
        .as_hex_fixed::<32>(&format!("{mw}.fork_digest"))?;
    Ok(t::TransactionData {
        fork_digest,
        ops: signed,
    })
}

pub fn read_funded(n: &JVal, what: &str) -> Result<t::WalletFundTxResponse_Ok, String> {
    n.only(&["tip", "funded_tx", "transfer_proof"], what)?;
    let tip = n
        .field("tip", what)?
        .as_hex_fixed::<32>(&format!("{what}.tip"))?;
    let m = n.field("funded_tx", what)?;
    let mw = format!("{what}.funded_tx");
    m.only(&["fork_digest", "ops"], &mw)?;
    let fork_digest = m
        .field("fork_digest", &mw)?
        .as_hex_fixed::<32>(&format!("{mw}.fork_digest"))?;
    let raw_ops = list_at(m, "ops", &mw, MAX_OPS_PER_TX)?;
    let mut ops = Vec::with_capacity(raw_ops.len());
    for (i, o) in raw_ops.iter().enumerate() {
        ops.push(read_op(o, &format!("{mw}.ops[{i}]"))?);
    }
    let p = n.field("transfer_proof", what)?;
    let transfer_proof = if p.is_null() {
        None
    } else {
        Some(read_proof(p, &format!("{what}.transfer_proof"))?)
    };
    Ok(t::WalletFundTxResponse_Ok {
        fork_digest,
        ops,
        tip: t::HeaderId(tip),
        transfer_proof,
    })
}

fn read_uncle(n: &JVal, what: &str) -> Result<t::Uncle, String> {
    n.only(&["header", "signature"], what)?;
    let header = read_header(n.field("header", what)?, &format!("{what}.header"))?;
    let signature = n
        .field("signature", what)?
        .as_hex_fixed::<64>(&format!("{what}.signature"))?;
    Ok(t::Uncle {
        header,
        signature: t::Signature(signature),
    })
}

pub fn read_block(n: &JVal, what: &str) -> Result<t::BlockData, String> {
    n.only(
        &["header", "signature", "uncle_headers", "transactions"],
        what,
    )?;
    let signature = n
        .field("signature", what)?
        .as_hex_fixed::<64>(&format!("{what}.signature"))?;
    let raw_uncles = list_at(n, "uncle_headers", what, MAX_UNCLES)?;
    let mut uncles = Vec::with_capacity(raw_uncles.len());
    for (i, u) in raw_uncles.iter().enumerate() {
        uncles.push(read_uncle(u, &format!("{what}.uncle_headers[{i}]"))?);
    }
    let raw_txs = list_at(n, "transactions", what, MAX_TRANSACTIONS)?;
    let mut transactions = Vec::with_capacity(raw_txs.len());
    for (i, x) in raw_txs.iter().enumerate() {
        transactions.push(read_transaction(x, &format!("{what}.transactions[{i}]"))?);
    }
    let header = read_header(n.field("header", what)?, &format!("{what}.header"))?;
    Ok(t::BlockData {
        header,
        signature: t::Signature(signature),
        transactions,
        uncles,
    })
}

pub fn block_slot(n: &JVal) -> Result<u64, String> {
    let h = n.field("header", "block")?;
    h.field("slot", "block.header")?
        .as_u64("block.header.slot")
}

fn read_utxo(n: &JVal, what: &str) -> Result<t::Utxo, String> {
    n.only(&["op_id", "output_index", "note"], what)?;
    let op_id = n
        .field("op_id", what)?
        .as_byte_array_fixed::<32>(&format!("{what}.op_id"))?;
    let output_index = n
        .field("output_index", what)?
        .as_u64(&format!("{what}.output_index"))?;
    let note = read_note(n.field("note", what)?, &format!("{what}.note"))?;
    Ok(t::Utxo {
        note,
        op_id: t::Hash(op_id),
        output_index,
    })
}

fn read_header_event(n: &JVal, what: &str) -> Result<t::BlockEventItem, String> {
    let entries = n.as_obj(what)?;
    if entries.len() != 1 {
        return Err(format!("{what} has {} members, not one", entries.len()));
    }
    let (tag, v) = &entries[0];
    let w = format!("{what}.{tag}");
    match tag.as_str() {
        "SdpNoteUnlocked" => {
            v.only(&["note_id", "service_type", "declaration_id"], &w)?;
            let note_id = v
                .field("note_id", &w)?
                .as_hex_fixed::<32>(&format!("{w}.note_id"))?;
            let service_type = service_type_at(v, "service_type", &w)?;
            let declaration_id = v
                .field("declaration_id", &w)?
                .as_hex_fixed::<32>(&format!("{w}.declaration_id"))?;
            Ok(t::BlockEventItem::BlockchainSdpNoteUnlocked(
                t::SdpNoteUnlocked {
                    declaration_id: t::Hash(declaration_id),
                    note_id: t::NoteId(note_id),
                    service_type,
                },
            ))
        }
        "SdpRewardDistributed" => {
            v.only(&["service_type", "utxo"], &w)?;
            let service_type = service_type_at(v, "service_type", &w)?;
            let utxo = read_utxo(v.field("utxo", &w)?, &format!("{w}.utxo"))?;
            Ok(t::BlockEventItem::BlockchainSdpRewardDistributed(
                t::SdpRewardDistributed { service_type, utxo },
            ))
        }
        _ => Err(format!(
            "{what} is a header event the mapping does not know: `{tag}`"
        )),
    }
}

fn read_tx_event(n: &JVal, what: &str) -> Result<t::BlockEventItem, String> {
    n.only(&["tx_hash", "op_id", "payload"], what)?;
    let tx_hash = n
        .field("tx_hash", what)?
        .as_hex_fixed::<32>(&format!("{what}.tx_hash"))?;
    let op_id = n
        .field("op_id", what)?
        .as_byte_array_fixed::<32>(&format!("{what}.op_id"))?;
    let p = n.field("payload", what)?;
    let pw = format!("{what}.payload");
    let entries = p.as_obj(&pw)?;
    if entries.len() != 1 {
        return Err(format!("{pw} has {} members, not one", entries.len()));
    }
    let (tag, v) = &entries[0];
    let w = format!("{pw}.{tag}");
    match tag.as_str() {
        "Deposit" => {
            v.only(&["channel_id", "amount", "metadata", "notes"], &w)?;
            let raw_notes = list_at(v, "notes", &w, MAX_NOTES)?;
            let mut notes = Vec::with_capacity(raw_notes.len());
            for (i, e) in raw_notes.iter().enumerate() {
                let ew = format!("{w}.notes[{i}]");
                e.only(&["note_id", "value", "pk"], &ew)?;
                let note_id = e
                    .field("note_id", &ew)?
                    .as_hex_fixed::<32>(&format!("{ew}.note_id"))?;
                let value = e.field("value", &ew)?.as_u64(&format!("{ew}.value"))?;
                let pk = e
                    .field("pk", &ew)?
                    .as_hex_fixed::<32>(&format!("{ew}.pk"))?;
                notes.push(t::DepositNote {
                    note_id: t::NoteId(note_id),
                    public_key: t::Key(pk),
                    value,
                });
            }
            let channel_id = v
                .field("channel_id", &w)?
                .as_hex_fixed::<32>(&format!("{w}.channel_id"))?;
            let amount = v.field("amount", &w)?.as_u64(&format!("{w}.amount"))?;
            let metadata = v
                .field("metadata", &w)?
                .as_byte_array(&format!("{w}.metadata"), None)?;
            Ok(t::BlockEventItem::BlockchainDeposit(t::Deposit {
                amount,
                channel_id: t::Hash(channel_id),
                metadata,
                notes,
                op_id: t::Hash(op_id),
                tx_hash: t::Hash(tx_hash),
            }))
        }
        "LeaderRewardClaimed" => {
            v.only(&["voucher_nullifier", "utxo"], &w)?;
            let voucher_nullifier = v
                .field("voucher_nullifier", &w)?
                .as_hex_fixed::<32>(&format!("{w}.voucher_nullifier"))?;
            let utxo = read_utxo(v.field("utxo", &w)?, &format!("{w}.utxo"))?;
            Ok(t::BlockEventItem::BlockchainLeaderRewardClaimed(
                t::LeaderRewardClaimed {
                    op_id: t::Hash(op_id),
                    tx_hash: t::Hash(tx_hash),
                    utxo,
                    voucher_nullifier: t::Hash(voucher_nullifier),
                },
            ))
        }
        "PoWRewardClaimed" => {
            v.only(&["pow_nullifier", "utxo"], &w)?;
            let pow_nullifier = v
                .field("pow_nullifier", &w)?
                .as_hex_fixed::<32>(&format!("{w}.pow_nullifier"))?;
            let utxo = read_utxo(v.field("utxo", &w)?, &format!("{w}.utxo"))?;
            Ok(t::BlockEventItem::BlockchainPowRewardClaimed(
                t::PowRewardClaimed {
                    op_id: t::Hash(op_id),
                    pow_nullifier: t::Hash(pow_nullifier),
                    tx_hash: t::Hash(tx_hash),
                    utxo,
                },
            ))
        }
        _ => Err(format!(
            "{pw} is a transaction event the mapping does not know: `{tag}`"
        )),
    }
}

pub fn read_block_events(n: &JVal, max_items: usize) -> Result<Vec<t::BlockEventItem>, String> {
    let l = n.as_list("events")?;
    if l.len() > max_items {
        return Err(format!("events has {} items, past {max_items}", l.len()));
    }
    let mut out = Vec::with_capacity(l.len());
    for (i, e) in l.iter().enumerate() {
        let w = format!("events[{i}]");
        let entries = e.as_obj(&w)?;
        if entries.len() != 1 {
            return Err(format!("{w} has {} members, not one", entries.len()));
        }
        match entries[0].0.as_str() {
            "Header" => out.push(read_header_event(&entries[0].1, &format!("{w}.Header"))?),
            "Tx" => out.push(read_tx_event(&entries[0].1, &format!("{w}.Tx"))?),
            other => {
                return Err(format!(
                    "{w} is an event the mapping does not know: `{other}`"
                ));
            }
        }
    }
    Ok(out)
}

pub fn read_channel_state(n: &JVal) -> Result<t::ChannelStateResponse_Ok, String> {
    const W: &str = "channel state";
    n.only(
        &[
            "accredited_keys",
            "configuration_threshold",
            "tip_message",
            "config_tip_hash",
            "tip_slot",
            "tip_sequencer",
            "tip_sequencer_starting_slot",
            "posting_timeframe",
            "posting_timeout",
            "transfer_threshold",
        ],
        W,
    )?;
    let accredited_keys: Vec<t::Key> = hex32_list(n, "accredited_keys", W, 65_535)?
        .into_iter()
        .map(t::Key)
        .collect();
    if accredited_keys.is_empty() {
        return Err(format!("{W}.accredited_keys is empty"));
    }
    let configuration_threshold = n
        .field("configuration_threshold", W)?
        .as_u16(&format!("{W}.configuration_threshold"))?;
    let tip_message = n
        .field("tip_message", W)?
        .as_hex_fixed::<32>(&format!("{W}.tip_message"))?;
    let config_tip_hash = n
        .field("config_tip_hash", W)?
        .as_hex_fixed::<32>(&format!("{W}.config_tip_hash"))?;
    let tip_slot = n
        .field("tip_slot", W)?
        .as_u64(&format!("{W}.tip_slot"))?;
    let tip_sequencer = n
        .field("tip_sequencer", W)?
        .as_u16(&format!("{W}.tip_sequencer"))?;
    let tip_sequencer_starting_slot = n
        .field("tip_sequencer_starting_slot", W)?
        .as_u64(&format!("{W}.tip_sequencer_starting_slot"))?;
    let posting_timeframe = n
        .field("posting_timeframe", W)?
        .as_u32(&format!("{W}.posting_timeframe"))?;
    let posting_timeout = n
        .field("posting_timeout", W)?
        .as_u32(&format!("{W}.posting_timeout"))?;
    let transfer_threshold = n
        .field("transfer_threshold", W)?
        .as_u16(&format!("{W}.transfer_threshold"))?;
    Ok(t::ChannelStateResponse_Ok {
        accredited_keys,
        config_tip_hash: t::Hash(config_tip_hash),
        configuration_threshold,
        posting_timeframe,
        posting_timeout,
        tip_message: t::Hash(tip_message),
        tip_sequencer,
        tip_sequencer_starting_slot,
        tip_slot,
        transfer_threshold,
    })
}

fn read_peer_id(n: &JVal, what: &str) -> Result<t::PeerId, String> {
    let s = n.as_str(what)?;
    if s.is_empty() || s.len() > 128 {
        return Err(format!("{what} is {} bytes", s.len()));
    }
    let bt = BoundedText::<1, 128>::new(s.to_owned())
        .map_err(|_| format!("{what} is not valid peer id"))?;
    Ok(t::PeerId(bt))
}

pub fn read_blend_info(
    n: &JVal,
    max_items: usize,
) -> Result<Option<t::BlendInfoResponse_Ok>, String> {
    const W: &str = "blend info";
    if n.is_null() {
        return Ok(None);
    }
    n.only(&["node_id", "core_info"], W)?;
    let node_id = read_peer_id(n.field("node_id", W)?, &format!("{W}.node_id"))?;
    let c = n.field("core_info", W)?;
    let core = if c.is_null() {
        None
    } else {
        let cw = format!("{W}.core_info");
        c.only(&["current_epoch_peers", "old_epoch_peers"], &cw)?;
        let raw_cur = list_at(c, "current_epoch_peers", &cw, max_items)?;
        let mut current_epoch_peers = Vec::with_capacity(raw_cur.len());
        for (i, p) in raw_cur.iter().enumerate() {
            let pw = format!("{cw}.current_epoch_peers[{i}]");
            let pair = p.as_list(&pw)?;
            if pair.len() != 2 {
                return Err(format!("{pw} is not a [peer, healthy] pair"));
            }
            let peer_id = read_peer_id(pair[0], &format!("{pw}[0]"))?;
            let healthy = pair[1].as_bool(&format!("{pw}[1]"))?;
            current_epoch_peers.push(t::BlendPeer { healthy, peer_id });
        }
        current_epoch_peers.sort_by(|a, b| a.peer_id.0.as_str().cmp(b.peer_id.0.as_str()));
        let o = c.field("old_epoch_peers", &cw)?;
        let old_epoch_peers = if o.is_null() {
            None
        } else {
            let raw_old = list_at(c, "old_epoch_peers", &cw, max_items)?;
            let mut old = Vec::with_capacity(raw_old.len());
            for (i, p) in raw_old.iter().enumerate() {
                old.push(read_peer_id(p, &format!("{cw}.old_epoch_peers[{i}]"))?);
            }
            Some(old)
        };
        Some(t::BlendCoreInfo {
            current_epoch_peers,
            old_epoch_peers,
        })
    };
    Ok(Some(t::BlendInfoResponse_Ok { core, node_id }))
}

pub struct ProcessedBlock {
    pub progress: Result<t::ChainProgressEvent, String>,
    pub new_block: Result<t::NewBlockEvent, String>,
}

pub fn read_processed_block(text: &str) -> Result<ProcessedBlock, String> {
    let root = parse_strict(text)?;
    const W: &str = "processed block";
    let blk = root.field("block", W)?;
    let bw = format!("{W}.block");
    let h = blk.field("header", &bw)?;
    let hw = format!("{bw}.header");
    let txs = list_at(blk, "transactions", &bw, MAX_TRANSACTIONS)?;
    let id = h
        .field("id", &hw)?
        .as_hex_fixed::<32>(&format!("{hw}.id"))?;
    let parent = h
        .field("parent_block", &hw)?
        .as_hex_fixed::<32>(&format!("{hw}.parent_block"))?;
    let slot = h.field("slot", &hw)?.as_u64(&format!("{hw}.slot"))?;

    let progress = (|| -> Result<t::ChainProgressEvent, String> {
        let tip = root
            .field("tip", W)?
            .as_hex_fixed::<32>(&format!("{W}.tip"))?;
        let tip_slot = root
            .field("tip_slot", W)?
            .as_u64(&format!("{W}.tip_slot"))?;
        let lib = root
            .field("lib", W)?
            .as_hex_fixed::<32>(&format!("{W}.lib"))?;
        let lib_slot = root
            .field("lib_slot", W)?
            .as_u64(&format!("{W}.lib_slot"))?;
        Ok(t::ChainProgressEvent {
            header_id: t::HeaderId(id),
            lib: t::HeaderId(lib),
            lib_slot,
            parent_id: t::HeaderId(parent),
            slot,
            tip: t::HeaderId(tip),
            tip_slot,
            transactions: txs.len() as u32,
        })
    })();

    let new_block = (|| -> Result<t::NewBlockEvent, String> {
        let mut hashes = Vec::with_capacity(txs.len());
        for (i, tx_item) in txs.iter().enumerate() {
            let tw = format!("{bw}.transactions[{i}]");
            let mtx = tx_item.field("mantle_tx", &tw)?;
            let hash = mtx
                .field("hash", &format!("{tw}.mantle_tx"))?
                .as_hex_fixed::<32>(&format!("{tw}.mantle_tx.hash"))?;
            hashes.push(t::Hash(hash));
        }
        Ok(t::NewBlockEvent {
            header_id: t::HeaderId(id),
            parent_id: t::HeaderId(parent),
            slot,
            transactions: hashes,
        })
    })();

    Ok(ProcessedBlock {
        progress,
        new_block,
    })
}

pub fn read_lib_block(text: &str) -> Result<t::LibEvent, String> {
    let root = parse_strict(text)?;
    const W: &str = "LIB block";
    root.only(&["height", "header_id"], W)?;
    let header_id = root
        .field("header_id", W)?
        .as_hex_fixed::<32>(&format!("{W}.header_id"))?;
    let height = root.field("height", W)?.as_u64(&format!("{W}.height"))?;
    Ok(t::LibEvent {
        header_id: t::HeaderId(header_id),
        height,
    })
}

// --- High-level text mappers (jmaps.nim) ---------------------------------------------

fn parse_for(text: &str, what: &str) -> Result<JVal, ReadError> {
    parse_strict(text).map_err(|e| ReadError::unmapped(format!("{what}: {e}")))
}

pub fn block_of(text: &str) -> Result<t::BlockResponse_Ok, ReadError> {
    let n = parse_for(text, "block")?;
    let b = read_block(&n, "block").map_err(ReadError::unmapped)?;
    Ok(t::BlockResponse_Ok { block: b })
}

pub fn transaction_of(text: &str) -> Result<t::TransactionResponse_Ok, ReadError> {
    let n = parse_for(text, "transaction")?;
    let tx = read_transaction(&n, "transaction").map_err(ReadError::unmapped)?;
    Ok(t::TransactionResponse_Ok { transaction: tx })
}

pub fn funded_of(text: &str) -> Result<t::WalletFundTxResponse_Ok, ReadError> {
    let n = parse_for(text, "funded transaction")?;
    read_funded(&n, "funded transaction").map_err(ReadError::unmapped)
}

pub fn block_events_of(text: &str) -> Result<t::BlockEventsResponse_Ok, ReadError> {
    let n = parse_for(text, "events")?;
    if let Some(len) = n.raw_arr_len() {
        if len > MAX_LIST_ITEMS {
            return Err(ReadError::too_large(format!(
                "events: {len} items, past {MAX_LIST_ITEMS}"
            )));
        }
    }
    let events = read_block_events(&n, MAX_LIST_ITEMS).map_err(ReadError::unmapped)?;
    Ok(t::BlockEventsResponse_Ok { events })
}

pub fn channel_state_of(text: &str) -> Result<t::ChannelStateResponse_Ok, ReadError> {
    let n = parse_for(text, "channel state")?;
    read_channel_state(&n).map_err(ReadError::unmapped)
}

pub fn blend_info_of(text: &str) -> Result<t::BlendInfoResponse_Ok, ReadError> {
    let n = parse_for(text, "blend info")?;
    let v = read_blend_info(&n, MAX_LIST_ITEMS).map_err(ReadError::unmapped)?;
    v.ok_or_else(|| {
        ReadError::refused(
            "blend info: null",
            "library-error",
            "the node's Blend service did not answer",
        )
    })
}

// --- `blocks` paging (§4.2) ----------------------------------------------------------

#[derive(Clone, Debug)]
pub struct WindowEntry {
    pub entry: t::BlocksEntry,
    pub slot: u64,
    pub size: usize,
    pub why: String,
}

#[derive(Clone, Debug)]
pub struct BlocksWindow {
    pub entries: Vec<WindowEntry>,
    pub json_len: usize,
}

pub fn blocks_window_of(text: &str) -> Result<BlocksWindow, ReadError> {
    let n = parse_for(text, "blocks")?;
    let l = n.as_list("blocks").map_err(ReadError::unmapped)?;
    if l.len() > MAX_LIST_ITEMS {
        return Err(ReadError::too_large(format!(
            "blocks: {} items, past {MAX_LIST_ITEMS}",
            l.len()
        )));
    }
    let mut entries = Vec::with_capacity(l.len());
    let mut prior: Option<u64> = None;
    for (i, b) in l.iter().enumerate() {
        let (slot, entry, why) = match read_block(b, &format!("blocks[{i}]")) {
            Ok(blk) => {
                let s = blk.header.slot;
                (
                    s,
                    t::BlocksEntry::Block(t::BlocksEntry_Block { block: blk }),
                    String::new(),
                )
            }
            Err(err_why) => {
                let s = block_slot(b).map_err(ReadError::unmapped)?;
                (
                    s,
                    t::BlocksEntry::Unmapped(t::BlocksEntry_Unmapped { slot: s }),
                    err_why,
                )
            }
        };
        if let Some(p) = prior {
            if slot <= p {
                return Err(ReadError::unmapped(format!(
                    "blocks: slot {slot} after {p}"
                )));
            }
        }
        prior = Some(slot);
        let mut enc = Vec::new();
        entry.encode(&mut enc);
        entries.push(WindowEntry {
            entry,
            slot,
            size: enc.len(),
            why,
        });
    }
    Ok(BlocksWindow {
        entries,
        json_len: text.len(),
    })
}

#[derive(Clone, Debug)]
pub struct WindowRefusal {
    pub too_large: bool,
    pub code: String,
    pub reason: String,
}

#[derive(Clone, Debug)]
pub struct BlocksPager {
    at: u64,
    last: u64,
    window: u64,
    whole: bool,
    used: usize,
    budget: usize,
    pub calls: usize,
    finished: bool,
    stopped: bool,
    pub failed: bool,
    pub fail_code: String,
    pub fail_reason: String,
    page: t::BlocksResponse_Ok,
    pub unmapped: Vec<String>,
}

impl BlocksPager {
    pub fn new(from_slot: u64, to_slot: u64, lib_slot: u64, height: u64, budget: usize) -> Self {
        let last = to_slot.min(lib_slot);
        Self {
            at: from_slot,
            last,
            window: BLOCKS_WINDOW_FIRST,
            whole: height < BLOCKS_PER_WINDOW,
            used: 0,
            budget,
            calls: 0,
            finished: from_slot > last,
            stopped: false,
            failed: false,
            fail_code: String::new(),
            fail_reason: String::new(),
            page: t::BlocksResponse_Ok {
                blocks: Vec::new(),
                lib_slot,
                next_slot: None,
            },
            unmapped: Vec::new(),
        }
    }

    pub fn pending(&self) -> bool {
        !(self.finished || self.stopped || self.failed) && self.calls < BLOCKS_CALLS
    }

    pub fn span(&self) -> (u64, u64) {
        if self.whole || self.last.saturating_sub(self.at) <= self.window - 1 {
            (self.at, self.last)
        } else {
            (self.at, self.at + (self.window - 1))
        }
    }

    pub fn feed(&mut self, w: Result<BlocksWindow, WindowRefusal>) {
        let (lo, hi) = self.span();
        self.calls += 1;
        let win = match w {
            Ok(win) => win,
            Err(refusal) => {
                if refusal.too_large && (self.whole || self.window > 1) {
                    let width = if self.whole {
                        (hi - lo).min(BLOCKS_PER_WINDOW - 1) + 1
                    } else {
                        self.window
                    };
                    self.whole = false;
                    self.window = (width / 2).max(1);
                    return;
                }
                if !self.page.blocks.is_empty() {
                    self.stopped = true;
                    return;
                }
                self.failed = true;
                self.fail_code = refusal.code;
                self.fail_reason = refusal.reason;
                return;
            }
        };
        let entry_count = win.entries.len();
        let json_len = win.json_len;
        for e in win.entries {
            if e.slot < lo || e.slot > hi {
                self.failed = true;
                self.fail_code = "unmapped".into();
                self.fail_reason = "the node answered what the module cannot represent".into();
                self.unmapped.push(format!(
                    "blocks: slot {} outside the window {lo}..{hi}",
                    e.slot
                ));
                self.page.blocks.clear();
                return;
            }
            if !self.page.blocks.is_empty() && self.used + e.size > self.budget {
                self.page.next_slot = Some(e.slot);
                self.stopped = true;
                return;
            }
            if !e.why.is_empty() {
                self.unmapped.push(e.why);
            }
            self.used += e.size;
            self.page.blocks.push(e.entry);
        }
        if hi == self.last {
            self.finished = true;
            return;
        }
        self.at = hi + 1;
        if self.whole {
            return;
        }
        if entry_count == 0 || json_len < MAX_BLOCKS_JSON / 32 {
            self.window = (self.window * 2).min(BLOCKS_PER_WINDOW);
        }
    }

    pub fn answer(mut self) -> t::BlocksResponse_Ok {
        if !self.finished && self.page.next_slot.is_none() {
            self.page.next_slot = Some(self.at);
        }
        self.page
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WalletMiss {
    Empty,
    Foreign,
}

pub fn wallet_miss(known: &[t::Key], address: &t::Key) -> WalletMiss {
    if known.iter().any(|k| k == address) {
        WalletMiss::Empty
    } else {
        WalletMiss::Foreign
    }
}

// --- Inverse JSON writers (jwrite.nim) -----------------------------------------------

fn jstr(s: &str) -> String {
    serde_json::to_string(s).unwrap_or_else(|_| "\"\"".into())
}

fn jhex(b: &[u8]) -> String {
    format!("\"{}\"", hex::encode(b))
}

fn jints(b: &[u8]) -> String {
    let mut out = String::with_capacity(2 + b.len() * 4);
    out.push('[');
    for (i, x) in b.iter().enumerate() {
        if i > 0 {
            out.push(',');
        }
        out.push_str(&x.to_string());
    }
    out.push(']');
    out
}

fn jlist(items: &[String]) -> String {
    format!("[{}]", items.join(","))
}

fn jobj(members: &[(&str, String)]) -> String {
    let parts: Vec<String> = members
        .iter()
        .map(|(k, v)| format!("{}:{}", jstr(k), v))
        .collect();
    format!("{{{}}}", parts.join(","))
}

fn hex_list_keys(l: &[t::Key]) -> String {
    let parts: Vec<String> = l.iter().map(|k| jhex(&k.0)).collect();
    jlist(&parts)
}

fn hex_list_notes(l: &[t::NoteId]) -> String {
    let parts: Vec<String> = l.iter().map(|n| jhex(&n.0)).collect();
    jlist(&parts)
}

fn render_notes(l: &[t::Note]) -> String {
    let parts: Vec<String> = l
        .iter()
        .map(|n| jobj(&[("value", n.value.to_string()), ("pk", jhex(&n.public_key.0))]))
        .collect();
    jlist(&parts)
}

fn groth16_hex(p: &t::Groth16Proof) -> String {
    jobj(&[
        ("pi_a", jhex(&p.pi_a)),
        ("pi_b", jhex(&p.pi_b)),
        ("pi_c", jhex(&p.pi_c)),
    ])
}

fn groth16_ints(p: &t::Groth16Proof) -> String {
    jobj(&[
        ("pi_a", jints(&p.pi_a)),
        ("pi_b", jints(&p.pi_b)),
        ("pi_c", jints(&p.pi_c)),
    ])
}

fn wire_op(code: u8, payload: String) -> String {
    jobj(&[("opcode", code.to_string()), ("payload", payload)])
}

pub fn render_op(op: &t::Op) -> String {
    match op {
        t::Op::BlockchainTransferOp(o) => wire_op(
            0x00,
            jobj(&[
                ("inputs", hex_list_notes(&o.inputs)),
                ("outputs", render_notes(&o.outputs)),
            ]),
        ),
        t::Op::BlockchainChannelConfigOp(o) => wire_op(
            0x10,
            jobj(&[
                ("channel", jhex(&o.channel_id.0)),
                ("parent", jhex(&o.parent.0)),
                ("keys", hex_list_keys(&o.keys)),
                ("posting_timeframe", o.posting_timeframe.to_string()),
                ("posting_timeout", o.posting_timeout.to_string()),
                (
                    "configuration_threshold",
                    o.configuration_threshold.to_string(),
                ),
                ("transfer_threshold", o.transfer_threshold.to_string()),
            ]),
        ),
        t::Op::BlockchainChannelInscribeOp(o) => wire_op(
            0x11,
            jobj(&[
                ("channel_id", jhex(&o.channel_id.0)),
                ("inscription", jhex(&o.inscription)),
                ("parent", jhex(&o.parent.0)),
                ("signer", jhex(&o.signer.0)),
            ]),
        ),
        t::Op::BlockchainChannelDepositOp(o) => wire_op(
            0x12,
            jobj(&[
                ("channel_id", jhex(&o.channel_id.0)),
                ("inputs", hex_list_notes(&o.inputs)),
                ("metadata", jints(&o.metadata)),
            ]),
        ),
        t::Op::BlockchainChannelWithdrawOp(o) => wire_op(
            0x13,
            jobj(&[
                ("channel_id", jhex(&o.channel_id.0)),
                ("inputs", hex_list_notes(&o.inputs)),
            ]),
        ),
        t::Op::BlockchainChannelTransferOp(o) => wire_op(
            0x14,
            jobj(&[
                ("channel_id", jhex(&o.channel_id.0)),
                ("inputs", hex_list_notes(&o.inputs)),
                ("outputs", render_notes(&o.outputs)),
            ]),
        ),
        t::Op::BlockchainSdpDeclareOp(o) => {
            let locs: Vec<String> = o.locators.iter().map(|l| jstr(l.as_str())).collect();
            wire_op(
                0x20,
                jobj(&[
                    ("service_type", jstr("BN")),
                    ("locators", jlist(&locs)),
                    ("provider_id", jhex(&o.provider_id.0)),
                    ("zk_id", jhex(&o.zk_id.0)),
                    ("service_note_id", jhex(&o.service_note_id.0)),
                ]),
            )
        }
        t::Op::BlockchainSdpWithdrawOp(o) => wire_op(
            0x21,
            jobj(&[
                ("declaration_id", jhex(&o.declaration_id.0)),
                ("nonce", o.nonce.to_string()),
            ]),
        ),
        t::Op::BlockchainSdpActiveOp(o) => {
            let a = &o.activity;
            let blend = jobj(&[
                ("epoch", a.epoch.to_string()),
                ("signing_key", jhex(&a.signing_key.0)),
                (
                    "proof_of_quota",
                    jobj(&[
                        ("key_nullifier", jhex(&a.key_nullifier.0)),
                        ("proof", groth16_ints(&a.quota_proof)),
                    ]),
                ),
                (
                    "proof_of_selection",
                    jobj(&[("selection_randomness", jhex(&a.selection_randomness.0))]),
                ),
            ]);
            wire_op(
                0x22,
                jobj(&[
                    ("declaration_id", jhex(&o.declaration_id.0)),
                    ("nonce", o.nonce.to_string()),
                    ("metadata", jobj(&[("Blend", blend)])),
                ]),
            )
        }
        t::Op::BlockchainLeaderClaimOp(o) => wire_op(
            0x30,
            jobj(&[
                ("rewards_root", jhex(&o.rewards_root.0)),
                ("voucher_nullifier", jhex(&o.voucher_nullifier.0)),
                ("pk", jhex(&o.public_key.0)),
            ]),
        ),
        t::Op::BlockchainPowClaimOp(o) => wire_op(
            0x40,
            jobj(&[
                ("epoch_nonce", jhex(&o.epoch_nonce.0)),
                ("block_hash", jints(&o.block_hash.0)),
                ("public_key", jhex(&o.public_key.0)),
            ]),
        ),
    }
}

pub fn render_proof(p: &t::OpProof) -> String {
    match p {
        t::OpProof::BlockchainEd25519Proof(x) => jobj(&[("Ed25519Sig", jhex(&x.signature.0))]),
        t::OpProof::BlockchainZkProof(x) => jobj(&[("ZkSig", groth16_hex(&x.signature))]),
        t::OpProof::BlockchainZkAndEd25519Proof(z) => jobj(&[(
            "ZkAndEd25519Sigs",
            jobj(&[
                ("zk_sig", groth16_hex(&z.zk_signature)),
                ("ed25519_sig", jhex(&z.ed25519_signature.0)),
            ]),
        )]),
        t::OpProof::BlockchainLeaderClaimProof(x) => {
            jobj(&[("PoC", jobj(&[("proof", jhex(&x.proof))]))])
        }
        t::OpProof::BlockchainChannelMultiSigProof(x) => {
            let parts: Vec<String> = x
                .signatures
                .iter()
                .map(|s| format!("{}:{}", jstr(&s.key_index.to_string()), jhex(&s.signature.0)))
                .collect();
            jobj(&[(
                "ChannelMultiSigProof",
                jobj(&[("signatures", format!("{{{}}}", parts.join(",")))]),
            )])
        }
        t::OpProof::BlockchainNoProof(_) => jobj(&[("None", "null".into())]),
    }
}

pub fn render_transaction(tx: &t::TransactionData) -> String {
    let ops: Vec<String> = tx.ops.iter().map(|s| render_op(&s.op)).collect();
    let proofs: Vec<String> = tx.ops.iter().map(|s| render_proof(&s.proof)).collect();
    jobj(&[
        (
            "mantle_tx",
            jobj(&[
                ("fork_digest", jhex(&tx.fork_digest)),
                ("ops", jlist(&ops)),
            ]),
        ),
        ("ops_proofs", jlist(&proofs)),
    ])
}

pub fn render_fund_request(r: &t::WalletFundTxRequest) -> String {
    let ops: Vec<String> = r.ops.iter().map(render_op).collect();
    let builder = jobj(&[
        ("mantle_tx", jobj(&[("ops", jlist(&ops))])),
        ("ledger_inputs", "[]".into()),
        (
            "pending_transfer",
            jobj(&[("inputs", "[]".into()), ("outputs", "[]".into())]),
        ),
        ("channel_multi_sig_proofs", "{}".into()),
    ]);
    jobj(&[
        (
            "tip",
            r.tip
                .as_ref()
                .map(|h| jhex(&h.0))
                .unwrap_or_else(|| "null".into()),
        ),
        ("tx_builder", builder),
        ("change_public_key", jhex(&r.change_public_key.0)),
        ("funding_public_keys", hex_list_keys(&r.funding_public_keys)),
        ("max_tx_fee", r.max_tx_fee.to_string()),
        (
            "priority_fee_percent",
            r.priority_fee_percent.unwrap_or(0).to_string(),
        ),
    ])
}
