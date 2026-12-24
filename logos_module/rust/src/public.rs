//! What the two public interfaces answer: `blockchain_public_read` and
//! `blockchain_public_send` (`contracts/blockchain_public_*.cddl`).
//!
//! The functions here take the library's own values and make the interface's.
//! They ask the node nothing: `node.rs` collects what they need.

use std::collections::{HashMap, VecDeque};

use ::logos_sdk::cbor::SizeSink;
use ::logos_sdk::typed::{BoundedText, Encode};
use lb_core::{
    events::{Event as CoreEvent, Events as CoreEvents, HeaderEvent, TxEvent, TxEventPayload},
    mantle::{
        NoteId as CoreNoteId, Utxo as CoreUtxo,
        channel::ChannelState as CoreChannelState,
        gas::GasProfile,
        ops::{OpId as _, OpRef},
        traits::MantleTx,
    },
};
use lb_groth16::fr_to_bytes;
use lb_key_management_system_keys::keys::ZkPublicKey;

use crate::convert::ReadError;
use crate::generated::blockchain_module_types::blockchain_public_read as r;

/// [IMPL] the most one answer of `chain_effects` holds, but for the one block it
/// always has. The module's loop encodes the answer, and the operator's calls
/// wait for that loop: so half of what `blocks` gives the operator's own apps.
pub const EFFECTS_BUDGET: usize = 4 * 1024 * 1024;
/// The most a frame is sure to carry (TRANSPORT l.421).
pub const FRAME: u64 = 16 * 1024 * 1024;
/// A block's effects are at most this many times the bytes of its
/// transactions. The unit tests hold it, for the kinds that grow most.
pub const EFFECTS_GROWTH: u64 = 4;
/// [IMPL] the most blocks one `chain_effects` answer looks at.
pub const EFFECTS_BLOCKS: usize = 512;
/// [IMPL] `raw_transaction`'s bound for one answer. The chain's own bound for
/// all transactions of a block is 2 MiB.
pub const MAX_RAW_TRANSACTION: usize = 4 * 1024 * 1024;

/// The codes of an `unavailable` arm that the module gives by itself.
const PUBLIC_CODES: [&str; 4] = ["node-stopped", "library-error", "busy", "too-large"];

/// The module's refusal as the interface tells it. A code of the main contract
/// that the interface does not name becomes "library-error", and the library's
/// own words stay in the log.
pub fn public_code<'a>(code: &'a str, reason: &'a str) -> (&'a str, &'a str) {
    if code != "library-error" && PUBLIC_CODES.contains(&code) {
        (code, reason)
    } else {
        ("library-error", "the node could not answer")
    }
}

pub fn read_refusal(code: &str, reason: &str) -> (r::Code, r::Reason) {
    let (code, reason) = public_code(code, reason);
    (
        r::Code(BoundedText::<1, 64>::new(code).expect("a code is 1 to 64 bytes")),
        r::Reason(
            BoundedText::<0, 512>::new(reason)
                .unwrap_or_else(|_| BoundedText::<0, 512>::new("").expect("empty is valid")),
        ),
    )
}

/// The kinds of operation a transaction can hold, as both interfaces name them.
pub const OPERATION_KINDS: [&str; 11] = [
    "transfer",
    "channel-config",
    "channel-inscribe",
    "channel-deposit",
    "channel-withdraw",
    "channel-transfer",
    "sdp-declare",
    "sdp-withdraw",
    "sdp-active",
    "leader-claim",
    "pow-claim",
];

const SERVICE_REWARD: &str = "service-reward";
const SERVICE_UNLOCK: &str = "service-unlock";

/// The interfaces' name of an operation's kind.
pub const fn kind_of(op: &OpRef<'_>) -> &'static str {
    match op {
        OpRef::Transfer(_) => "transfer",
        OpRef::ChannelConfig(_) => "channel-config",
        OpRef::ChannelInscribe(_) => "channel-inscribe",
        OpRef::ChannelDeposit(_) => "channel-deposit",
        OpRef::ChannelWithdraw(_) => "channel-withdraw",
        OpRef::ChannelTransfer(_) => "channel-transfer",
        OpRef::SDPDeclare(_) => "sdp-declare",
        OpRef::SDPWithdraw(_) => "sdp-withdraw",
        OpRef::SDPActive(_) => "sdp-active",
        OpRef::LeaderClaim(_) => "leader-claim",
        OpRef::ClaimPowReward(_) => "pow-claim",
    }
}

fn read_kind(kind: &'static str) -> r::Kind {
    r::Kind(BoundedText::<1, 64>::new(kind).expect("a kind is 1 to 64 bytes"))
}

fn note_id(id: &CoreNoteId) -> r::NoteId {
    r::NoteId(fr_to_bytes(id.as_fr()))
}

fn public_key(key: &ZkPublicKey) -> r::PublicKey {
    r::PublicKey(fr_to_bytes(key.as_fr()))
}

fn made_of(utxo: &CoreUtxo) -> r::MadeNote {
    r::MadeNote {
        output_index: utxo.output_index as u64,
        public_key: public_key(&utxo.note.pk),
        value: utxo.note.value,
    }
}

fn empty_effects(kind: &'static str) -> r::OperationEffects {
    r::OperationEffects {
        channel_id: None,
        freed: Vec::new(),
        kind: read_kind(kind),
        locked: Vec::new(),
        made: Vec::new(),
        op_id: None,
        spent: Vec::new(),
    }
}

/// The payloads a block's transactions left, by the operation they belong to.
type TxPayloads<'a> = HashMap<([u8; 32], [u8; 32]), VecDeque<&'a TxEventPayload>>;

fn take_payload<'a>(
    payloads: &mut TxPayloads<'a>,
    tx_hash: &[u8; 32],
    op_id: &[u8; 32],
    kind: &str,
) -> Result<&'a TxEventPayload, String> {
    let key = (*tx_hash, *op_id);
    let queue = payloads
        .get_mut(&key)
        .ok_or_else(|| format!("a {kind} has no event"))?;
    let payload = queue
        .pop_front()
        .ok_or_else(|| format!("a {kind} has no event"))?;
    if queue.is_empty() {
        payloads.remove(&key);
    }
    Ok(payload)
}

/// What one operation did to notes. The amounts of three kinds are not in the
/// operation itself: they come from the event the ledger left for it.
fn operation_effects(
    op: &OpRef<'_>,
    tx_hash: &[u8; 32],
    payloads: &mut TxPayloads<'_>,
) -> Result<r::OperationEffects, String> {
    let kind = kind_of(op);
    let mut e = empty_effects(kind);
    match op {
        OpRef::Transfer(o) => {
            e.spent = o.inputs.iter().map(note_id).collect();
            e.made = o.utxos().map(|u| made_of(&u)).collect();
            if !e.made.is_empty() {
                e.op_id = Some(r::Hash(o.op_id()));
            }
        }
        OpRef::ChannelTransfer(o) => {
            e.channel_id = Some(r::Hash(o.channel_id.into()));
            e.spent = o.inputs.iter().map(note_id).collect();
            e.made = o.utxos().map(|u| made_of(&u)).collect();
            if !e.made.is_empty() {
                e.op_id = Some(r::Hash(o.op_id()));
            }
        }
        OpRef::ChannelDeposit(o) => {
            let op_id = o.op_id();
            let TxEventPayload::Deposit { notes, .. } =
                take_payload(payloads, tx_hash, &op_id, kind)?
            else {
                return Err(format!("a {kind} has another kind's event"));
            };
            // The deposit makes each input again inside the channel, in order.
            if notes.len() != o.inputs.len() {
                return Err(format!(
                    "a {kind} of {} notes made {}",
                    o.inputs.len(),
                    notes.len()
                ));
            }
            e.channel_id = Some(r::Hash(o.channel_id.into()));
            e.spent = o.inputs.iter().map(note_id).collect();
            e.made = notes
                .iter()
                .enumerate()
                .map(|(index, n)| r::MadeNote {
                    output_index: index as u64,
                    public_key: public_key(&n.pk),
                    value: n.value,
                })
                .collect();
            e.op_id = Some(r::Hash(op_id));
        }
        OpRef::ChannelWithdraw(o) => {
            e.channel_id = Some(r::Hash(o.channel_id.into()));
            e.freed = o.inputs.iter().map(note_id).collect();
        }
        OpRef::ChannelInscribe(o) => e.channel_id = Some(r::Hash(o.channel_id.into())),
        OpRef::ChannelConfig(o) => e.channel_id = Some(r::Hash(o.channel().into())),
        OpRef::SDPDeclare(o) => e.locked = vec![note_id(&o.service_note_id)],
        OpRef::SDPWithdraw(_) | OpRef::SDPActive(_) => {}
        OpRef::LeaderClaim(o) => {
            let op_id = o.op_id();
            let TxEventPayload::LeaderRewardClaimed { utxo, .. } =
                take_payload(payloads, tx_hash, &op_id, kind)?
            else {
                return Err(format!("a {kind} has another kind's event"));
            };
            e.made = vec![made_of(utxo)];
            e.op_id = Some(r::Hash(utxo.op_id));
        }
        OpRef::ClaimPowReward(o) => {
            let op_id = o.op_id();
            let TxEventPayload::PoWRewardClaimed { utxo, .. } =
                take_payload(payloads, tx_hash, &op_id, kind)?
            else {
                return Err(format!("a {kind} has another kind's event"));
            };
            e.made = vec![made_of(utxo)];
            e.op_id = Some(r::Hash(utxo.op_id));
        }
    }
    Ok(e)
}

/// What the block itself did, in the order the ledger did it. Neighbours of one
/// kind and one `op_id` are one entry.
fn header_effects<'a>(events: impl Iterator<Item = &'a HeaderEvent>) -> Vec<r::OperationEffects> {
    let mut out: Vec<r::OperationEffects> = Vec::new();
    for event in events {
        let (kind, op_id) = match event {
            HeaderEvent::SdpRewardDistributed { utxo, .. } => {
                (SERVICE_REWARD, Some(r::Hash(utxo.op_id)))
            }
            HeaderEvent::SdpNoteUnlocked { .. } => (SERVICE_UNLOCK, None),
        };
        let joins = out.last().is_some_and(|last| {
            last.kind.0.as_str() == kind
                && last.op_id.as_ref().map(|h| h.0) == op_id.as_ref().map(|h| h.0)
        });
        if !joins {
            let mut e = empty_effects(kind);
            e.op_id = op_id;
            out.push(e);
        }
        let last = out.last_mut().expect("an entry was just made or joined");
        match event {
            HeaderEvent::SdpRewardDistributed { utxo, .. } => last.made.push(made_of(utxo)),
            HeaderEvent::SdpNoteUnlocked { note_id: id, .. } => last.freed.push(note_id(id)),
        }
    }
    out
}

/// A block as `chain_effects` gives it. Every operation is there, also one
/// without an effect. An event nothing in the block accounts for is an error:
/// an answer never leaves an effect out.
pub fn block_effects<'t, Tx: MantleTx + 't>(
    header_id: [u8; 32],
    parent_id: [u8; 32],
    slot: u64,
    transactions: impl Iterator<Item = ([u8; 32], &'t Tx)>,
    events: &CoreEvents,
) -> Result<r::BlockEffects, String> {
    let mut payloads: TxPayloads<'_> = HashMap::new();
    for event in events.iter() {
        if let CoreEvent::Tx(TxEvent {
            tx_hash,
            op_id,
            payload,
        }) = event
        {
            payloads
                .entry((tx_hash.0, *op_id))
                .or_default()
                .push_back(payload);
        }
    }
    let mut txs = Vec::new();
    for (tx_hash, tx) in transactions {
        let mut operations = Vec::new();
        for op in tx.op_refs_iter() {
            operations.push(operation_effects(&op, &tx_hash, &mut payloads)?);
        }
        txs.push(r::TransactionEffects {
            operations,
            tx_hash: r::Hash(tx_hash),
        });
    }
    if !payloads.is_empty() {
        return Err(format!(
            "{} operations of the block's events are not in the block",
            payloads.len()
        ));
    }
    Ok(r::BlockEffects {
        block: header_effects(events.iter().filter_map(|e| match e {
            CoreEvent::Header(h) => Some(h),
            CoreEvent::Tx(_) => None,
        })),
        header_id: r::Hash(header_id),
        parent_id: r::Hash(parent_id),
        slot,
        transactions: txs,
    })
}

/// The bytes `value` takes in an answer.
pub fn encoded_size<T: Encode>(value: &T) -> usize {
    let mut sink = SizeSink::default();
    value.encode(&mut sink);
    sink.0
}

/// Blocks for one answer, up to a budget of bytes. The first is always taken.
pub struct EffectsPage {
    pub blocks: Vec<r::BlockEffects>,
    pub next_slot: Option<u64>,
    used: usize,
    budget: usize,
}

impl EffectsPage {
    pub const fn new(budget: usize) -> Self {
        Self {
            blocks: Vec::new(),
            next_slot: None,
            used: 0,
            budget,
        }
    }

    /// Takes `block`, or says no and notes it as the place to continue from.
    pub fn push(&mut self, block: r::BlockEffects) -> bool {
        let size = encoded_size(&block);
        if !self.blocks.is_empty() && self.used.saturating_add(size) > self.budget {
            self.next_slot = Some(block.slot);
            return false;
        }
        self.used = self.used.saturating_add(size);
        self.blocks.push(block);
        true
    }
}

/// The gas of each kind of operation, and whether it counts per signature.
pub fn operation_gas(profile: &GasProfile) -> Vec<r::OperationGas> {
    // Named one by one: a kind the library adds must be placed here by hand.
    let GasProfile {
        transfer,
        channel_config,
        channel_inscribe,
        channel_deposit,
        channel_withdraw,
        channel_transfer,
        sdp_declare,
        sdp_withdraw,
        sdp_active,
        leader_claim,
        claim_pow_reward,
    } = profile;
    [
        ("transfer", transfer, false),
        ("channel-config", channel_config, true),
        ("channel-inscribe", channel_inscribe, false),
        ("channel-deposit", channel_deposit, false),
        ("channel-withdraw", channel_withdraw, true),
        ("channel-transfer", channel_transfer, true),
        ("sdp-declare", sdp_declare, false),
        ("sdp-withdraw", sdp_withdraw, false),
        ("sdp-active", sdp_active, false),
        ("leader-claim", leader_claim, false),
        ("pow-claim", claim_pow_reward, false),
    ]
    .into_iter()
    .map(|(kind, gas, per_key)| r::OperationGas {
        gas: gas.into_inner(),
        kind: read_kind(kind),
        per_key,
    })
    .collect()
}

/// What `transaction_terms` needs of the node, all read at one tip.
#[derive(Clone, Debug)]
pub struct TermsData {
    pub chain_id: String,
    /// 0: catching up, 1: online, anything else: another state.
    pub mode: i32,
    pub tip: [u8; 32],
    pub tip_slot: u64,
    pub lib: [u8; 32],
    pub lib_slot: u64,
    pub fork_digest: Option<[u8; 32]>,
    pub execution_gas_price: u64,
    pub storage_gas_price: u64,
    pub gas_profile: GasProfile,
    pub max_operation_data: u32,
}

pub fn terms_of(d: &TermsData) -> Result<r::TransactionTermsResponse_Ok, ReadError> {
    Ok(r::TransactionTermsResponse_Ok {
        chain_id: BoundedText::<1, 256>::new(d.chain_id.clone())
            .map_err(|_| ReadError::unmapped("the chain's id is not 1 to 256 bytes"))?,
        execution_gas_price: d.execution_gas_price,
        fork_digest: d.fork_digest,
        lib: r::Hash(d.lib),
        lib_slot: d.lib_slot,
        max_operation_data: u64::from(d.max_operation_data),
        mode: match d.mode {
            0 => r::TransactionTermsResponse_Ok_Mode::Bootstrapping,
            1 => r::TransactionTermsResponse_Ok_Mode::Online,
            _ => r::TransactionTermsResponse_Ok_Mode::Other,
        },
        operation_gas: operation_gas(&d.gas_profile),
        storage_gas_price: d.storage_gas_price,
        tip: r::Hash(d.tip),
        tip_slot: d.tip_slot,
    })
}

pub fn channel_view_of(tip: [u8; 32], state: &CoreChannelState) -> r::ChannelViewResponse_Ok {
    r::ChannelViewResponse_Ok {
        accredited_keys: state
            .accredited_keys
            .iter()
            .map(|k| r::PublicKey(k.to_bytes()))
            .collect(),
        config_tip_hash: r::Hash(state.config_tip_hash.into()),
        configuration_threshold: state.configuration_threshold,
        posting_timeframe: u32::from(state.posting_timeframe.clone()),
        posting_timeout: u32::from(state.posting_timeout.clone()),
        tip: r::Hash(tip),
        tip_message: r::Hash(state.tip_message.into()),
        tip_sequencer: state.tip_sequencer,
        tip_sequencer_starting_slot: u64::from(state.tip_sequencer_starting_slot),
        tip_slot: u64::from(state.tip_slot),
        transfer_threshold: state.transfer_threshold,
    }
}

/// A signed transaction as the chain encodes it.
#[derive(Clone, Debug)]
pub struct RawTransaction {
    pub fork_digest: Option<[u8; 32]>,
    pub bytes: Vec<u8>,
}

pub fn raw_transaction_of(raw: RawTransaction) -> Result<r::RawTransactionResponse_Ok, ReadError> {
    if raw.bytes.len() > MAX_RAW_TRANSACTION {
        return Err(ReadError::too_large("raw transaction"));
    }
    Ok(r::RawTransactionResponse_Ok {
        fork_digest: raw.fork_digest,
        transaction: raw.bytes,
    })
}

/// One answer of `chain_effects`.
#[derive(Clone, Debug)]
pub struct EffectsData {
    pub tip: [u8; 32],
    pub lib: [u8; 32],
    pub lib_slot: u64,
    pub blocks: Vec<r::BlockEffects>,
    pub next_slot: Option<u64>,
}

pub fn effects_of(d: EffectsData) -> r::ChainEffectsResponse_Ok {
    r::ChainEffectsResponse_Ok {
        blocks: d.blocks,
        lib: r::Hash(d.lib),
        lib_slot: d.lib_slot,
        next_slot: d.next_slot,
        tip: r::Hash(d.tip),
    }
}

/// Whether the effects of an era's largest block fit an answer. No reader ever
/// gets beyond a block that does not. A quarter of the frame is left for what
/// the block itself did: its rewards and unlocks. That is room for tens of
/// thousands of notes; the ledger sets no bound on the rewards an epoch's first
/// block pays out, so this says nothing about them.
pub const fn largest_block_fits(max_transactions_size: u64) -> bool {
    max_transactions_size.saturating_mul(EFFECTS_GROWTH) <= FRAME / 4 * 3
}
