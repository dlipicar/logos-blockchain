//! The checks before a stranger's signed transaction reaches the network, for
//! `blockchain_public_send` (`contracts/blockchain_public_send.cddl`).
//!
//! The node itself takes a transaction after looking at its shape only, and
//! sends it on. Here it is checked first as a block at the tip would check it,
//! and beside the ones that wait already: cheap checks first, proofs last.
//!
//! [`Desk`] holds the state for it and asks the node nothing; `node/public.rs`
//! gives it the tip's ledger and does the sending.

use std::time::{Duration, Instant};

use ::logos_sdk::typed::BoundedText;
use lb_binary_codec::canonical::{BinaryDecode as _, BinaryEncode as _};
use lb_core::{
    header::HeaderId,
    mantle::{
        SignedOps, TxHash, channel,
        ledger::{InputsError, verification_mode::StandardMode},
        ops::{OpRef, leader_claim::LeaderClaimError, sdp::SdpError, transfer::TransferError},
        traits::{Hashable as _, MantleTx as _},
        transactions::{
            TxDecodeContext, VerificationError,
            states::{Preverified, Unverified},
        },
    },
    sdp::service_notes,
};
use lb_cryptarchia_engine::Slot;
use lb_ledger::{
    GasAndFees, LedgerError, LedgerState,
    config::{EraScheduledConfig, config_for_slot},
    mantle::{self, sdp},
};
use sha2::{Digest as _, Sha256};

use crate::generated::blockchain_module_types::blockchain_public_send as s;
use crate::public::{OPERATION_KINDS, kind_of};

/// [IMPL] the bounds of the operator's settings. The chain takes 2 MiB of
/// transactions in a block.
pub const MAX_SEND_SIZE: u32 = 2 * 1024 * 1024;
pub const MAX_SEND_OPERATIONS: u16 = 255;
pub const MAX_SEND_WAITING: u16 = 4096;
pub const MAX_PROOFS_PER_SECOND: u16 = 1000;
/// [IMPL] the most bytes all waiting transactions together may take.
pub const MAX_SEND_HELD: u64 = 256 * 1024 * 1024;
/// [IMPL] how long after a transaction was handed on the same bytes make the
/// node try again; after each time the wait doubles. The node sends a
/// transaction when it is handed in, and gives up when it finds no peer in half
/// a minute. Only then does a repeat send anything: the network library refuses
/// a message while it remembers sending it, a day by default, with a warning in
/// the log. Strangers cause those warnings, so the wait grows: nine for a
/// transaction in the nine hours that the node keeps it by default.
pub const HAND_ON_AGAIN: Duration = Duration::from_secs(60);

pub type CheckedTx = SignedOps<Preverified, StandardMode>;

/// What the operator lets strangers hand in. There is no default: without this
/// the module takes nothing.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SendLimits {
    pub kinds: Vec<&'static str>,
    pub max_size: u32,
    pub max_operations: u16,
    pub max_waiting: u16,
    pub proofs_per_second: u16,
}

impl SendLimits {
    /// The operator's settings, or why they cannot be used. No kinds means
    /// that nothing is taken, whatever the rest says.
    pub fn new<'a>(
        kinds: impl Iterator<Item = &'a str>,
        max_size: u32,
        max_operations: u16,
        max_waiting: u16,
        proofs_per_second: u16,
    ) -> Result<Option<Self>, String> {
        let mut known: Vec<&'static str> = Vec::new();
        for kind in kinds {
            let Some(name) = OPERATION_KINDS.iter().find(|k| **k == kind) else {
                return Err(format!("public_send.kinds names an unknown kind: {kind}"));
            };
            if known.contains(name) {
                return Err(format!("public_send.kinds names a kind twice: {kind}"));
            }
            known.push(name);
        }
        for (field, value, most) in [
            ("max_size", max_size, MAX_SEND_SIZE),
            (
                "max_operations",
                u32::from(max_operations),
                u32::from(MAX_SEND_OPERATIONS),
            ),
            (
                "max_waiting",
                u32::from(max_waiting),
                u32::from(MAX_SEND_WAITING),
            ),
            (
                "proofs_per_second",
                u32::from(proofs_per_second),
                u32::from(MAX_PROOFS_PER_SECOND),
            ),
        ] {
            if value == 0 || value > most {
                return Err(format!("public_send.{field} must be 1 to {most}"));
            }
        }
        if u64::from(max_size) * u64::from(max_waiting) > MAX_SEND_HELD {
            return Err(format!(
                "public_send.max_size times public_send.max_waiting must be at most {MAX_SEND_HELD}"
            ));
        }
        Ok((!known.is_empty()).then_some(Self {
            kinds: known,
            max_size,
            max_operations,
            max_waiting,
            proofs_per_second,
        }))
    }
}

/// Why a transaction was refused: `refused`'s codes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Refusal {
    Malformed,
    WrongFork,
    UnknownNote,
    FeeTooLow,
    BadSignature,
    NotValid,
    TooLarge,
    KindRefused,
    Conflict,
}

impl Refusal {
    pub const fn code(self) -> &'static str {
        match self {
            Self::Malformed => "malformed",
            Self::WrongFork => "wrong-fork",
            Self::UnknownNote => "unknown-note",
            Self::FeeTooLow => "fee-too-low",
            Self::BadSignature => "bad-signature",
            Self::NotValid => "not-valid",
            Self::TooLarge => "too-large",
            Self::KindRefused => "kind-refused",
            Self::Conflict => "conflict",
        }
    }

    /// The provider's own words. The library's go to the log only.
    pub const fn reason(self) -> &'static str {
        match self {
            Self::Malformed => "the bytes are not one whole signed transaction",
            Self::WrongFork => "the transaction is not bound to the fork digest in force",
            Self::UnknownNote => "a note the transaction spends is not there to spend",
            Self::FeeTooLow => "the fee is below the least fee",
            Self::BadSignature => "a signature or proof does not hold",
            Self::NotValid => "the transaction breaks a rule of the chain",
            Self::TooLarge => "the transaction is larger than this provider takes",
            Self::KindRefused => "an operation is of a kind this provider does not take",
            Self::Conflict => "the transaction cannot stand beside one that waits already",
        }
    }
}

/// Why a transaction was not judged: `unavailable`'s codes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NoJudgement {
    NotOffered,
    NotOnline,
    /// The chain's rules have just changed and no block has them yet: the
    /// ledger judges by the rules of the tip's slot, the node's own list by
    /// those of now.
    ForkPending,
    QueueFull,
    Busy,
}

impl NoJudgement {
    pub const fn code(self) -> &'static str {
        match self {
            Self::NotOffered => "not-offered",
            Self::NotOnline => "not-online",
            Self::ForkPending => "fork-pending",
            Self::QueueFull => "queue-full",
            Self::Busy => "busy",
        }
    }

    pub const fn reason(self) -> &'static str {
        match self {
            Self::NotOffered => "this provider takes no transactions",
            Self::NotOnline => "the node is not in step with the network",
            Self::ForkPending => "the chain's rules have just changed: wait for the next block",
            Self::QueueFull => "this provider holds as many transactions as it takes",
            Self::Busy => "the module is busy",
        }
    }
}

/// `send_transaction`'s answer, but for a node that failed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SendAnswer {
    Submitted([u8; 32]),
    Refused(Refusal),
    Unavailable(NoJudgement),
}

// --- The library's errors as the interface's codes -----------------------------------
//
// Every match names every variant, so that one the library adds has to be
// given a code here by hand.

const fn input_refusal(e: &InputsError) -> Refusal {
    match e {
        InputsError::InexistingNote(_)
        | InputsError::ServiceNote(_)
        | InputsError::ChannelNote(_)
        | InputsError::NotAChannelNote(_) => Refusal::UnknownNote,
        InputsError::EmptyInputs
        | InputsError::DoubleSpend
        | InputsError::InputsOverflow
        | InputsError::BoundedError(_) => Refusal::NotValid,
    }
}

const fn transfer_refusal(e: &TransferError) -> Refusal {
    match e {
        TransferError::Inputs(e) => input_refusal(e),
        TransferError::InvalidProof => Refusal::BadSignature,
        TransferError::Outputs(_) | TransferError::BalanceOverflow => Refusal::NotValid,
    }
}

const fn channel_refusal(e: &channel::Error) -> Refusal {
    match e {
        channel::Error::InvalidSigner
        | channel::Error::InvalidSignature
        | channel::Error::InvalidSignatureIndex { .. }
        | channel::Error::ThresholdUnmet { .. } => Refusal::BadSignature,
        channel::Error::Inputs(e) => input_refusal(e),
        // Its variants cannot be named outside the library. All of them say
        // that a note is not one the operation can use.
        channel::Error::ChannelNotes(_) => Refusal::UnknownNote,
        channel::Error::InvalidParent { .. }
        | channel::Error::UnauthorizedSigner { .. }
        | channel::Error::ChannelNotFound { .. }
        | channel::Error::InvalidChannelConfig
        | channel::Error::UnbalancedTransfer
        | channel::Error::Outputs(_) => Refusal::NotValid,
    }
}

const fn sdp_refusal(e: &SdpError) -> Refusal {
    match e {
        SdpError::InexistingNote(_) | SdpError::ChannelNote(_) => Refusal::UnknownNote,
        SdpError::InvalidZkSignature | SdpError::InvalidEddsaSignature => Refusal::BadSignature,
        SdpError::DuplicateDeclaration(_)
        | SdpError::DuplicateProviderId { .. }
        | SdpError::NoteInsufficientValue { .. }
        | SdpError::NoteAlreadyUsedForService { .. }
        | SdpError::UnexpectedError
        | SdpError::DeclarationNotFound(_)
        | SdpError::DeclarationIdMismatch { .. }
        | SdpError::ServiceNotFound(_)
        | SdpError::DeclarationWithdrawn { .. }
        | SdpError::InvalidNonceLifecycle { .. }
        | SdpError::InvalidNonceSequence { .. }
        | SdpError::InvalidLegacyNonce { .. }
        | SdpError::InvalidServiceNote { .. }
        | SdpError::LocatorWithZeroPort
        | SdpError::NotAServiceNote(_)
        | SdpError::NoteNotUsedForService { .. } => Refusal::NotValid,
    }
}

const fn claim_refusal(e: &LeaderClaimError) -> Refusal {
    match e {
        LeaderClaimError::InvalidPoC => Refusal::BadSignature,
        LeaderClaimError::DuplicatedVoucherNullifier | LeaderClaimError::VouchersRootMismatch => {
            Refusal::NotValid
        }
    }
}

const fn sdp_ledger_refusal(e: &sdp::Error) -> Refusal {
    match e {
        sdp::Error::SdpOp(e) => sdp_refusal(e),
        sdp::Error::InvalidSignature | sdp::Error::InvalidProof => Refusal::BadSignature,
        sdp::Error::NoteNotFound(_)
        | sdp::Error::LockingError(service_notes::Error::NoteDoesNotExist(_)) => {
            Refusal::UnknownNote
        }
        sdp::Error::LockingError(
            service_notes::Error::NoteInsufficientValue { .. }
            | service_notes::Error::NoteAlreadyUsedForService { .. }
            | service_notes::Error::NoteNotUsedForService { .. }
            | service_notes::Error::NotAServiceNote(_),
        )
        | sdp::Error::DeclarationNotFound(_)
        | sdp::Error::WithdrawalWhileUsedInService
        | sdp::Error::ServiceNotFound(_)
        | sdp::Error::DuplicateDeclaration(_)
        | sdp::Error::EpochParamsNotFound(_)
        | sdp::Error::ServiceParamsNotFound(_)
        | sdp::Error::NotGenesisBlock
        | sdp::Error::TimeTravel { .. }
        | sdp::Error::RewardsError(_)
        | sdp::Error::InvalidDeferral => Refusal::NotValid,
    }
}

pub const fn verification_refusal(e: &VerificationError) -> Refusal {
    match e {
        VerificationError::KeyNotFound { .. }
        | VerificationError::ChannelMultiSigProofNotEnoughSignatures { .. }
        | VerificationError::ChannelMultiSigProofInvalidSignature { .. } => Refusal::BadSignature,
        VerificationError::ChannelVerificationError(e) => channel_refusal(e),
        VerificationError::TransferVerificationError(e) => transfer_refusal(e),
        VerificationError::SDPVerificationError(e) => sdp_refusal(e),
        VerificationError::LeaderClaimVerificationError(e) => claim_refusal(e),
        VerificationError::ChannelNotFound { .. }
        | VerificationError::ClaimPowRewardError(_)
        | VerificationError::BoundsError(_) => Refusal::NotValid,
    }
}

const fn mantle_refusal(e: &mantle::Error) -> Refusal {
    match e {
        mantle::Error::Channel(e) => channel_refusal(e),
        mantle::Error::Sdp(e) => sdp_ledger_refusal(e),
        mantle::Error::Transfer(e) => transfer_refusal(e),
        mantle::Error::LeaderClaim(e) => claim_refusal(e),
        mantle::Error::NoteNotFound(_) => Refusal::UnknownNote,
        mantle::Error::Leader(_) | mantle::Error::ClaimPow(_) | mantle::Error::PowRewardPool(_) => {
            Refusal::NotValid
        }
    }
}

pub const fn ledger_refusal(e: &LedgerError<HeaderId>) -> Refusal {
    match e {
        // What a transaction takes in less what it gives out is its fee.
        LedgerError::InsufficientBalance | LedgerError::InsufficientExecutionFee => {
            Refusal::FeeTooLow
        }
        LedgerError::UnacceptedForkDigest(_) => Refusal::WrongFork,
        LedgerError::Mantle(e) => mantle_refusal(e),
        LedgerError::Inputs(e) => input_refusal(e),
        LedgerError::VerificationError(e) => verification_refusal(e),
        LedgerError::InvalidSlot { .. }
        | LedgerError::ParentNotFound(_)
        | LedgerError::InvalidProof
        | LedgerError::BalanceOverflow
        | LedgerError::UnbalancedTransaction
        | LedgerError::GasOverflow(_)
        | LedgerError::Outputs(_)
        | LedgerError::InputInGenesis(_)
        | LedgerError::MissingTransferGenesis()
        | LedgerError::TooMuchTransactionExecutionGas { .. }
        | LedgerError::TooMuchExecutionGas { .. }
        | LedgerError::TooManyTransactions { .. }
        | LedgerError::TransactionsTooLarge { .. }
        | LedgerError::OpDataTooLarge { .. }
        | LedgerError::InvalidStoragePrice => Refusal::NotValid,
    }
}

// --- What waits ----------------------------------------------------------------------

struct Held {
    /// SHA-256 of the bytes: the transaction's own hash leaves its signatures
    /// and proofs out.
    bytes: [u8; 32],
    hash: TxHash,
    tx: CheckedTx,
    /// When the same bytes make the node hand it on again, and how long it
    /// waited for that.
    again_at: Instant,
    wait: Duration,
}

/// A transaction that passed, to be given to the node and then kept.
pub struct Passed {
    pub hash: TxHash,
    pub tx: CheckedTx,
    bytes: [u8; 32],
    after: LedgerState,
}

pub enum Verdict {
    /// Give it to the node, then [`Desk::keep`] it.
    Pass(Box<Passed>),
    /// Held already, and handed on a while ago: give it to the node again, then
    /// [`Desk::handed_again`] or [`Desk::let_go`].
    Again(Box<(TxHash, CheckedTx)>),
    Answer(SendAnswer),
}

/// The proofs the library checks for one operation, each at a cost of its own.
/// A leader's claim is checked twice, the first time by the static checks
/// (`core/src/mantle/ops/leader_claim.rs`). The signatures of the other
/// channel operations and a mining claim's work are cheap.
const fn proofs_of(op: &OpRef<'_>) -> u32 {
    match op {
        OpRef::Transfer(_)
        | OpRef::ChannelDeposit(_)
        | OpRef::SDPDeclare(_)
        | OpRef::SDPWithdraw(_)
        | OpRef::SDPActive(_) => 1,
        OpRef::LeaderClaim(_) => 2,
        OpRef::ChannelConfig(_)
        | OpRef::ChannelInscribe(_)
        | OpRef::ChannelWithdraw(_)
        | OpRef::ChannelTransfer(_)
        | OpRef::ClaimPowReward(_) => 0,
    }
}

/// How many proofs a second are checked: a full second's worth at once,
/// refilled as time passes. The proofs of one transaction are checked together,
/// so it may go over what is left; those after it wait until time has made up
/// for that. So the operator's number holds over time, whatever a transaction
/// holds.
struct ProofBudget {
    left: f64,
    at: Option<Instant>,
}

impl ProofBudget {
    fn take(&mut self, proofs: u32, per_second: u16, now: Instant) -> bool {
        let full = f64::from(per_second);
        self.left = match self.at {
            None => full,
            Some(at) => {
                let passed = now.saturating_duration_since(at).as_secs_f64();
                passed.mul_add(full, self.left).min(full)
            }
        };
        self.at = Some(now);
        if self.left < 1.0 {
            return false;
        }
        self.left -= f64::from(proofs);
        true
    }
}

/// Whether the chain's rules changed after the tip and no block has the new
/// ones yet. Nothing can be judged then: the tip's ledger has the old rules.
pub fn fork_pending(eras: &EraScheduledConfig, tip: Slot, now: Slot) -> bool {
    eras.at_slot(now).era != eras.at_slot(tip).era
}

/// The transactions strangers handed in that are in no block yet, and the
/// ledger with all of them applied after the tip. It is lost with the process;
/// the node's own waiting list is not.
pub struct Desk {
    tip: Option<HeaderId>,
    held: Vec<Held>,
    /// The ledger at the tip.
    base: Option<LedgerState>,
    /// The ledger at the tip with everything held applied.
    after: Option<LedgerState>,
    budget: ProofBudget,
}

impl Default for Desk {
    fn default() -> Self {
        Self {
            tip: None,
            held: Vec::new(),
            base: None,
            after: None,
            budget: ProofBudget {
                left: 0.0,
                at: None,
            },
        }
    }
}

impl Desk {
    pub fn is_at(&self, tip: HeaderId) -> bool {
        self.tip == Some(tip)
    }

    pub fn waiting(&self) -> Vec<TxHash> {
        self.held.iter().map(|h| h.hash).collect()
    }

    /// Goes to a new tip. Everything held is applied again, in the order it
    /// came; what no longer fits, or no longer waits at the node, is dropped.
    ///
    /// The proofs are not checked again: what each is checked against follows
    /// from the transaction, once it applies at the new tip. A note's id is a
    /// hash over its key (transfer, channel-deposit, sdp-declare); a
    /// declaration's id is a hash over its `zk_id` (sdp-active, sdp-withdraw,
    /// whose nonce also names the epoch of the declaration); a leader's claim
    /// carries all three of its inputs. The other channel kinds and pow-claim
    /// have nothing here: their signatures and work are checked in the apply,
    /// each time. Under other rules none of this is known, so the first tip of
    /// another era drops everything held.
    pub fn move_to(
        &mut self,
        tip: HeaderId,
        base: LedgerState,
        eras: &EraScheduledConfig,
        waits: impl Fn(&TxHash) -> bool,
    ) {
        let era = |ledger: &LedgerState| eras.at_slot(ledger.slot()).era;
        if self.base.as_ref().is_some_and(|b| era(b) != era(&base)) {
            self.held.clear();
        }
        let mut after = base.clone();
        self.held.retain(|h| {
            if !waits(&h.hash) {
                return false;
            }
            match after
                .clone()
                .try_apply_transaction::<_, HeaderId>(eras, &h.tx)
            {
                Ok((next, _, _, _)) => {
                    after = next;
                    true
                }
                Err(_) => false,
            }
        });
        self.tip = Some(tip);
        self.base = Some(base);
        self.after = Some(after);
    }

    /// Checks `bytes` at the tip of the last [`Desk::move_to`]. `log` gets the
    /// library's own words on a refusal.
    pub fn check(
        &mut self,
        limits: &SendLimits,
        eras: &EraScheduledConfig,
        bytes: &[u8],
        now: Instant,
        log: impl Fn(&str),
    ) -> Verdict {
        match self.judge(limits, eras, bytes, now, &log) {
            Ok(v) => v,
            Err(refusal) => Verdict::Answer(SendAnswer::Refused(refusal)),
        }
    }

    fn judge(
        &mut self,
        limits: &SendLimits,
        eras: &EraScheduledConfig,
        bytes: &[u8],
        now: Instant,
        log: &impl Fn(&str),
    ) -> Result<Verdict, Refusal> {
        let not_now = |why| Ok(Verdict::Answer(SendAnswer::Unavailable(why)));
        // After `let_go` there is no tip, and `after` still has the one let go.
        let (Some(_), Some(base), Some(after)) =
            (self.tip, self.base.as_ref(), self.after.as_ref())
        else {
            return not_now(NoJudgement::NotOnline);
        };
        if bytes.len() > limits.max_size as usize {
            return Err(Refusal::TooLarge);
        }
        let digest: [u8; 32] = Sha256::digest(bytes).into();
        if let Some(h) = self.held.iter().find(|h| h.bytes == digest) {
            if now < h.again_at {
                return Ok(Verdict::Answer(SendAnswer::Submitted(h.hash.0)));
            }
            return Ok(Verdict::Again(Box::new((h.hash, h.tx.clone()))));
        }

        let config = config_for_slot(eras, base.slot());
        let context = TxDecodeContext {
            era: config.tx_era,
            max_op_data_size: config.max_op_data_size,
        };
        let (rest, tx) = SignedOps::<Unverified, StandardMode>::decode(bytes, &context)
            .map_err(|_| Refusal::Malformed)?;
        if !rest.is_empty() || tx.encode_to_vec() != bytes {
            return Err(Refusal::Malformed);
        }
        if !config
            .accepted_fork_digests
            .accepts(tx.fork_digest().as_ref())
        {
            return Err(Refusal::WrongFork);
        }
        if tx.op_refs_iter().count() > usize::from(limits.max_operations) {
            return Err(Refusal::TooLarge);
        }
        if tx
            .op_refs_iter()
            .any(|op| !limits.kinds.contains(&kind_of(&op)))
        {
            return Err(Refusal::KindRefused);
        }
        // No block has room for it. The node's list says so too, but only
        // after the proofs.
        if bytes.len() > config.max_transactions_size as usize {
            return Err(Refusal::NotValid);
        }
        // The same operations with other signatures or proofs: the chain takes
        // them once, so they are checked, and neither kept nor passed on.
        let hash = tx.hash();
        let known = self.held.iter().any(|h| h.hash == hash);
        if !known && self.held.len() >= usize::from(limits.max_waiting) {
            return not_now(NoJudgement::QueueFull);
        }

        // One proof at least, so that a transaction without any counts too. The
        // static checks verify a leader's claim, so with one it is taken here.
        let proofs = tx
            .op_refs_iter()
            .map(|op| proofs_of(&op))
            .sum::<u32>()
            .max(1);
        let claims = tx
            .op_refs_iter()
            .any(|op| matches!(op, OpRef::LeaderClaim(_)));
        if claims && !self.budget.take(proofs, limits.proofs_per_second, now) {
            return not_now(NoJudgement::Busy);
        }

        let tx = tx.preverify().map_err(|e| {
            log(&format!("the static checks: {e}"));
            verification_refusal(&e)
        })?;
        let (_, gas, _, batch) = base
            .clone()
            .try_apply_transaction::<_, HeaderId>(eras, &tx)
            .map_err(|e| {
                log(&format!("the ledger at the tip: {e}"));
                ledger_refusal(&e)
            })?;
        GasAndFees::default()
            .checked_add::<HeaderId>(gas, config.execution_market.max_gas_per_block.into())
            .map_err(|e| {
                log(&format!("the gas of a block: {e}"));
                ledger_refusal(&e)
            })?;
        let after = if known {
            None
        } else {
            let (next, _, _, _) = after
                .clone()
                .try_apply_transaction::<_, HeaderId>(eras, &tx)
                .map_err(|e| {
                    log(&format!("the ledger after those that wait: {e}"));
                    Refusal::Conflict
                })?;
            Some(next)
        };

        if !claims && !self.budget.take(proofs, limits.proofs_per_second, now) {
            return not_now(NoJudgement::Busy);
        }
        batch.verify().map_err(|e| {
            log(&format!("the proofs: {e}"));
            Refusal::BadSignature
        })?;
        Ok(match after {
            None => Verdict::Answer(SendAnswer::Submitted(hash.0)),
            Some(after) => Verdict::Pass(Box::new(Passed {
                hash,
                tx,
                bytes: digest,
                after,
            })),
        })
    }

    /// Keeps a transaction the node has taken.
    pub fn keep(&mut self, passed: Passed, now: Instant) {
        let Passed {
            hash,
            tx,
            bytes,
            after,
        } = passed;
        self.held.push(Held {
            bytes,
            hash,
            tx,
            again_at: now + HAND_ON_AGAIN,
            wait: HAND_ON_AGAIN,
        });
        self.after = Some(after);
    }

    /// The node took it again: the next time is after twice as long. A try that
    /// did not reach the node is not counted.
    pub fn handed_again(&mut self, hash: &TxHash, now: Instant) {
        if let Some(h) = self.held.iter_mut().find(|h| h.hash == *hash) {
            h.wait *= 2;
            h.again_at = now + h.wait;
        }
    }

    /// Lets go of one that the node took once and now refuses. The ledger with
    /// the others applied is built again before the next check.
    pub fn let_go(&mut self, hash: &TxHash) {
        self.held.retain(|h| h.hash != *hash);
        self.tip = None;
    }
}

// --- The interface's answers ---------------------------------------------------------

fn code(c: &str) -> s::Code {
    s::Code(BoundedText::<1, 64>::new(c).expect("a code is 1 to 64 bytes"))
}

fn reason(r: &str) -> s::Reason {
    s::Reason(
        BoundedText::<0, 512>::new(r)
            .unwrap_or_else(|_| BoundedText::<0, 512>::new("").expect("empty is valid")),
    )
}

pub fn terms_of(limits: Option<&SendLimits>) -> s::SendTermsResponse {
    s::SendTermsResponse::Ok(limits.map_or_else(
        || s::SendTermsResponse_Ok {
            kinds: Vec::new(),
            max_operations: 0,
            max_size: 0,
        },
        |l| {
            s::SendTermsResponse_Ok {
                kinds: l
                    .kinds
                    .iter()
                    .map(|k| {
                        s::Kind(BoundedText::<1, 64>::new(*k).expect("a kind is 1 to 64 bytes"))
                    })
                    .collect(),
                max_operations: u64::from(l.max_operations),
                max_size: u64::from(l.max_size),
            }
        },
    ))
}

pub fn terms_unavailable(c: &str, r: &str) -> s::SendTermsResponse {
    s::SendTermsResponse::Unavailable(s::SendTermsResponse_Unavailable {
        code: code(c),
        reason: reason(r),
    })
}

pub fn send_unavailable(c: &str, r: &str) -> s::SendTransactionResponse {
    s::SendTransactionResponse::Unavailable(s::SendTransactionResponse_Unavailable {
        code: code(c),
        reason: reason(r),
    })
}

pub fn answer_of(answer: SendAnswer) -> s::SendTransactionResponse {
    match answer {
        SendAnswer::Submitted(hash) => {
            s::SendTransactionResponse::Submitted(s::SendTransactionResponse_Submitted {
                tx_hash: s::Hash(hash),
            })
        }
        SendAnswer::Refused(why) => {
            s::SendTransactionResponse::Refused(s::SendTransactionResponse_Refused {
                code: code(why.code()),
                reason: reason(why.reason()),
            })
        }
        SendAnswer::Unavailable(why) => send_unavailable(why.code(), why.reason()),
    }
}
