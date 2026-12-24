//! The blockchain module: a Logos blockchain node as a Logos Core module, through
//! `logos-sdk-rust`'s confined asynchronous provider runtime
//! (tier5-plans/stepN-3-plan.md §3, stepN-5-plan.md §4; DECISIONS G419-G424).
//!
//! Every `ConfinedProvider` entry, posted completion, event handler, and `destroy`
//! runs exclusively on the confined module thread. Blocking library calls execute on
//! [`crate::engine::Engine`]'s worker threads and post job/event IDs back through
//! [`logos_sdk::executor::Poster`].

use std::cell::RefCell;
use std::collections::{BTreeMap, HashMap};
use std::future::Future;
use std::path::{Path, PathBuf};
use std::pin::Pin;
use std::rc::Rc;
use std::sync::atomic::{AtomicI32, Ordering};
use std::sync::{Arc, Condvar, Mutex};
use std::task::{Context, Poll, Waker};
use std::thread::{self, JoinHandle};
use std::time::Duration;

use ::logos_sdk::async_provider::{ConfinedModuleInit, ConfinedServices, Invocation};
use ::logos_sdk::consumer::{PreparedCall, RouteSet};
use ::logos_sdk::executor::spawn_local;
use ::logos_sdk::failure::{ErrorCode, Failure};
use ::logos_sdk::runtime_control::logos::runtime_control::{
    Reason as RcReason, ReportFailureRequest, ReportFailureResponse,
};
use ::logos_sdk::typed::{BoundedText, Encode};

use crate::convert::{
    self, BlocksPager, MAX_LIST_ITEMS, MAX_OPS_PER_TX, ReadError, WalletMiss, WindowRefusal,
};
use crate::deployment;
use crate::engine::{
    Engine, JobOutcome, JobPayload, JobRequest, KeyJobOutcome, TakeEventResult, TakeResult,
    WorkerClass,
};
use crate::generated::blockchain_module_provider::ConfinedProvider;
use crate::generated::blockchain_module_types::blockchain as bt;
use crate::generated::blockchain_module_types::blockchain_public_read as pr;
use crate::generated::blockchain_module_types::blockchain_public_send as ps;
use crate::generated::blockchain_module_types::configuration::blockchain_config as cfg;
use crate::generated::blockchain_module_types::lcn::metrics_source as mt;
use crate::keys::{self, KEY_IMPORT_NAME};
use crate::keystore::{self, GENERATED_CONFIG, KEYSTORE_NAME, PROVER_LOG_BOUND, PROVER_LOG_NAME};
use crate::libenv;
use crate::node::{
    self, BlendRequirementsData, BlendRewardsData, BlendStatusData, ClaimableVouchersData,
    DeploymentInfoData, LBG_IO_ERROR, LBG_KEY_MALFORMED, LBG_KEY_MISSING, LBG_KEY_NOT_SYNCED,
    LBG_KEY_TITLE_EXISTS, LBG_KEY_UNSAFE, LBG_NO_NODE, LBG_TOO_LARGE, LBG_TRUNCATED,
    LeaderAgedNotesData, LibError, PowRewardsData, PowStatusData, STATUS_NODE_STOPPED,
    STATUS_NOT_FOUND, STATUS_OK, StreamEvent, TimeInfoData, WalletNotesData,
};
use crate::participation;
use crate::public;
use crate::sending::{self, NoJudgement, Refusal, SendAnswer, SendLimits};
use crate::spends::{
    self, Lookup, REQUEST_ID_LEN, SPEND_KEEP_MS, SpendBook, SpendOutcome, SpendRecord, SpendState,
};
use crate::sys::{self, CODE_KEY_FILE_UNSAFE};
use crate::userconfig;

const WATCHDOG_INTERVAL_MS: u64 = 5_000;
const MAX_REASON: usize = 512;
const LOG_PREFIX: &str = "[blockchain_module] ";

const CODE_NODE_STOPPED: &str = "node-stopped";
const CODE_LIBRARY_ERROR: &str = "library-error";
const CODE_BUSY: &str = "busy";
const CODE_UNMAPPED: &str = "unmapped";
const CODE_TOO_LARGE: &str = "too-large";
const CODE_METRICS_OFF: &str = "metrics-off";
const CODE_NOT_DECLARED: &str = "not-declared";
const CODE_BAD_REQUEST: &str = "bad-request";

// N-5.2 spends
const CODE_SPEND_REFUSED: &str = "spend-refused";
const CODE_CHANNEL_UNKNOWN: &str = "channel-unknown";
const CODE_ID_REUSED: &str = "request-id-reused";
const CODE_IN_FLIGHT: &str = "request-in-flight";
const CODE_INTERRUPTED: &str = "request-interrupted";
const CODE_CANCELLED: &str = "cancelled";
const CODE_NO_REWARDS: &str = "no-rewards";
const CODE_RECORD_FAILED: &str = "spend-record-failed";
const CODE_UNSUPPORTED: &str = "unsupported";

// N-5.3 key methods
const CODE_TITLE_EXISTS: &str = "title-exists";
const CODE_KEY_FILE_MISSING: &str = "key-file-missing";
const CODE_KEY_FILE_MALFORMED: &str = "key-file-malformed";
const CODE_KEY_NOT_LOADED: &str = "key-not-loaded";
const CODE_KEYSTORE_FAILED: &str = "keystore-write-failed";
const CODE_KEYSTORE_NOT_SYNCED: &str = "keystore-not-synced";

const MAX_METRICS: usize = 1024 * 1024;
const MAX_LOCATOR: usize = 512;
const MAX_FUNDING_KEYS: usize = 32;
const MAX_METADATA: usize = 1024;
const RECENT_BLOCKS: usize = 64;

static REPORT_OUTCOME: AtomicI32 = AtomicI32::new(-1);

thread_local! {
    /// Active instance state on the confined module thread, registered during `init`
    /// so posted callbacks (events, watchdog, job completions) work even before the
    /// first RPC call arrives.
    static CURRENT: RefCell<Option<Rc<RefCell<NodeState>>>> = const { RefCell::new(None) };
}

pub(crate) fn log(msg: &str) {
    eprintln!("{LOG_PREFIX}{msg}");
}

pub(crate) fn clip(s: &str, max_bytes: usize) -> String {
    if s.len() <= max_bytes {
        return s.to_owned();
    }
    let mut at = max_bytes;
    while at > 0 && !s.is_char_boundary(at) {
        at -= 1;
    }
    s[..at].to_owned()
}

fn code_val(s: &str) -> bt::Code {
    bt::Code(
        BoundedText::<1, 64>::new(clip(s, 64))
            .unwrap_or_else(|_| BoundedText::<1, 64>::new(CODE_LIBRARY_ERROR).expect("valid code")),
    )
}

fn reason_val(s: &str) -> bt::Reason {
    bt::Reason(
        BoundedText::<0, 512>::new(clip(s, MAX_REASON))
            .unwrap_or_else(|_| BoundedText::<0, 512>::new("").expect("empty valid")),
    )
}

fn saturated_u32(n: u64) -> u32 {
    n.min(u64::from(u32::MAX)) as u32
}

// --- Single-thread confined-executor oneshot & broadcast notifier --------------------

struct SlotInner<T> {
    value: Option<T>,
    waker: Option<Waker>,
}

struct Slot<T>(Rc<RefCell<SlotInner<T>>>);

impl<T> Clone for Slot<T> {
    fn clone(&self) -> Self {
        Self(Rc::clone(&self.0))
    }
}

impl<T> Slot<T> {
    fn new() -> Self {
        Self(Rc::new(RefCell::new(SlotInner {
            value: None,
            waker: None,
        })))
    }

    fn complete(&self, val: T) {
        let waker = {
            let mut g = self.0.borrow_mut();
            if g.value.is_some() {
                return;
            }
            g.value = Some(val);
            g.waker.take()
        };
        if let Some(w) = waker {
            w.wake();
        }
    }

    fn is_done(&self) -> bool {
        self.0.borrow().value.is_some()
    }

    fn wait(&self) -> SlotFuture<T> {
        SlotFuture {
            inner: Rc::clone(&self.0),
        }
    }
}

struct SlotFuture<T> {
    inner: Rc<RefCell<SlotInner<T>>>,
}

impl<T> Future for SlotFuture<T> {
    type Output = T;

    fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<T> {
        let mut g = self.inner.borrow_mut();
        if let Some(v) = g.value.take() {
            return Poll::Ready(v);
        }
        g.waker = Some(cx.waker().clone());
        Poll::Pending
    }
}

/// Races a single-thread [`Slot<T>`] against invocation cancellation.
struct WaitOrCancel<T> {
    slot: Slot<T>,
    inv: Invocation,
    cancel_fut: ::logos_sdk::async_provider::CancelledFuture,
}

impl<T> WaitOrCancel<T> {
    fn new(slot: Slot<T>, inv: Invocation) -> Self {
        let cancel_fut = inv.cancelled();
        Self {
            slot,
            inv,
            cancel_fut,
        }
    }
}

impl<T> Future for WaitOrCancel<T> {
    type Output = Option<T>;

    fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Option<T>> {
        // SAFETY/pinning: all fields are Unpin (Slot is Rc, Invocation is Arc, CancelledFuture is Unpin).
        let this = self.get_mut();
        if let Some(v) = this.slot.0.borrow_mut().value.take() {
            return Poll::Ready(Some(v));
        }
        if this.inv.is_cancelled() {
            return Poll::Ready(None);
        }
        if Pin::new(&mut this.cancel_fut).poll(cx).is_ready() {
            return Poll::Ready(None);
        }
        this.slot.0.borrow_mut().waker = Some(cx.waker().clone());
        Poll::Pending
    }
}

/// Broadcast notification (for coalesced `deployment_info` loads).
struct Signal {
    done: bool,
    wakers: Vec<Waker>,
}

struct Barrier(Rc<RefCell<Signal>>);

impl Clone for Barrier {
    fn clone(&self) -> Self {
        Self(Rc::clone(&self.0))
    }
}

impl Barrier {
    fn new() -> Self {
        Self(Rc::new(RefCell::new(Signal {
            done: false,
            wakers: Vec::new(),
        })))
    }

    fn complete(&self) {
        let wakers = {
            let mut g = self.0.borrow_mut();
            g.done = true;
            std::mem::take(&mut g.wakers)
        };
        for w in wakers {
            w.wake();
        }
    }
}

struct BarrierOrCancel {
    barrier: Barrier,
    inv: Invocation,
    cancel_fut: ::logos_sdk::async_provider::CancelledFuture,
}

impl BarrierOrCancel {
    fn new(barrier: Barrier, inv: Invocation) -> Self {
        let cancel_fut = inv.cancelled();
        Self {
            barrier,
            inv,
            cancel_fut,
        }
    }
}

impl Future for BarrierOrCancel {
    type Output = bool; // true = barrier completed, false = cancelled

    fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<bool> {
        let this = self.get_mut();
        if this.barrier.0.borrow().done {
            return Poll::Ready(true);
        }
        if this.inv.is_cancelled() {
            return Poll::Ready(false);
        }
        if Pin::new(&mut this.cancel_fut).poll(cx).is_ready() {
            return Poll::Ready(false);
        }
        this.barrier.0.borrow_mut().wakers.push(cx.waker().clone());
        Poll::Pending
    }
}

// --- Internal state types ------------------------------------------------------------

#[derive(Clone, Copy, PartialEq, Eq)]
enum SpendKind {
    Submitted,
    PowClaim,
    BlendJoin,
    BlendWithdraw,
}

struct SpendJob {
    rid: [u8; REQUEST_ID_LEN],
    name: &'static str,
    kind: SpendKind,
    waiter: Slot<()>,
}

struct SeenBlock {
    header: [u8; 32],
    slot: u64,
    hashes: Vec<[u8; 32]>,
}

struct KeyJobState {
    title: String,
    zk: bool,
    placed: bool,
    ok: bool,
    public_key: [u8; 32],
    code: String,
    reason: String,
    done: Slot<()>,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum NotFoundAs {
    Refused,
    Arm,
    MetricsOff,
    NotDeclared,
}

enum Taken<T> {
    Ok(T),
    NotFound,
    Refused { code: String, reason: String },
}

enum SpendAnswer {
    Refused {
        code: String,
        reason: String,
    },
    Cancelled,
    Done {
        outcome: SpendOutcome,
        hash: [u8; 32],
        unlocks_at_epoch: u32,
    },
}

struct WatchdogHandle {
    stop: Arc<(Mutex<bool>, Condvar)>,
    join: Option<JoinHandle<()>>,
}

struct NodeState {
    services: ConfinedServices,
    engine: Arc<Engine>,
    state_dir: PathBuf,
    config_path: String,
    deployment_path: Option<String>,
    deploy_answer: Option<bt::DeploymentInfoResponse>,
    deploy_digest: String,
    deploy_load: Option<Barrier>,
    pending: HashMap<u64, Slot<JobOutcome>>,
    unmapped_count: usize,
    watch_ms: u64,
    watch_in_flight: bool,
    watchdog: Option<WatchdogHandle>,
    stopped: bool,
    routes: Option<RouteSet>,
    /// `report_failure`'s call, kept until `_destroy`: dropping it releases it,
    /// and releasing a submitted call that has no outcome yet cancels it
    /// (INTERFACE §2.9.1), so the Runtime might never run the report.
    report: Option<PreparedCall>,
    version: String,
    commit: String,
    peer_id: String,
    resubscribes: usize,
    events_dropped: usize,
    events_published: usize,
    participations: u64,
    prior_dir: Option<PathBuf>,
    prover_log: PathBuf,
    /// What strangers may hand in; none: nothing.
    send_limits: Option<Arc<SendLimits>>,
    log_bound: usize,
    log_emptied: usize,
    log_refused: bool,
    metrics_bound: usize,
    // Spends
    book: SpendBook,
    spend_jobs: HashMap<u64, SpendJob>,
    closing: bool,
    starting: usize,
    write_job: Option<u64>,
    write_again: bool,
    write_then: Vec<Slot<Result<(), String>>>,
    next_then: Vec<Slot<Result<(), String>>>,
    writes_failed: usize,
    seen: Vec<SeenBlock>,
    call_ms: BTreeMap<String, Vec<f64>>,
    // Keys
    key_job: Option<u64>,
    key_run: Option<Rc<RefCell<KeyJobState>>>,
    key_turns: Vec<Slot<()>>,
    added_keys: Vec<[u8; 32]>,
    // Test hooks
    #[cfg(feature = "test-hooks")]
    swap_deployment: String,
    #[cfg(feature = "test-hooks")]
    fail_mining: bool,
    #[cfg(feature = "test-hooks")]
    metrics_off: bool,
    #[cfg(feature = "test-hooks")]
    spend_keep_ms: i64,
    #[cfg(feature = "test-hooks")]
    spend_cap_hook: usize,
    #[cfg(feature = "test-hooks")]
    deposit_stock: bool,
}

/// Confined-mode provider implementation for `blockchain_module`.
pub struct BlockchainModule {
    state: Rc<RefCell<NodeState>>,
}

// --- Posted module-thread callbacks --------------------------------------------------

fn handle_done(id: u64) {
    let cur = CURRENT.with(|c| c.borrow().clone());
    let Some(state) = cur else {
        return;
    };
    on_done_state(&state, id);
}

fn handle_event(id: u64) {
    let cur = CURRENT.with(|c| c.borrow().clone());
    let Some(state) = cur else {
        return;
    };
    on_event_state(&state, id);
}

fn handle_watchdog_tick() {
    let cur = CURRENT.with(|c| c.borrow().clone());
    let Some(state) = cur else {
        return;
    };
    watchdog_tick_state(&state);
}

// --- Unavailable response builder macro ----------------------------------------------

macro_rules! unavail {
    ($resp:ident, $code:expr, $reason:expr) => {
        bt::$resp::Unavailable(paste_unavail!($resp, $code, $reason))
    };
}

macro_rules! paste_unavail {
    (NodeInfoResponse, $c:expr, $r:expr) => { bt::NodeInfoResponse_Unavailable { code: code_val($c), reason: reason_val($r) } };
    (CryptarchiaInfoResponse, $c:expr, $r:expr) => { bt::CryptarchiaInfoResponse_Unavailable { code: code_val($c), reason: reason_val($r) } };
    (NetworkInfoResponse, $c:expr, $r:expr) => { bt::NetworkInfoResponse_Unavailable { code: code_val($c), reason: reason_val($r) } };
    (ForkDigestResponse, $c:expr, $r:expr) => { bt::ForkDigestResponse_Unavailable { code: code_val($c), reason: reason_val($r) } };
    (TimeInfoResponse, $c:expr, $r:expr) => { bt::TimeInfoResponse_Unavailable { code: code_val($c), reason: reason_val($r) } };
    (DeploymentInfoResponse, $c:expr, $r:expr) => { bt::DeploymentInfoResponse_Unavailable { code: code_val($c), reason: reason_val($r) } };
    (OpenMetricsResponse, $c:expr, $r:expr) => { bt::OpenMetricsResponse_Unavailable { code: code_val($c), reason: reason_val($r) } };
    (KnownAddressesResponse, $c:expr, $r:expr) => { bt::KnownAddressesResponse_Unavailable { code: code_val($c), reason: reason_val($r) } };
    (BalanceResponse, $c:expr, $r:expr) => { bt::BalanceResponse_Unavailable { code: code_val($c), reason: reason_val($r) } };
    (WalletNotesResponse, $c:expr, $r:expr) => { bt::WalletNotesResponse_Unavailable { code: code_val($c), reason: reason_val($r) } };
    (LeaderAgedNotesResponse, $c:expr, $r:expr) => { bt::LeaderAgedNotesResponse_Unavailable { code: code_val($c), reason: reason_val($r) } };
    (ClaimableVouchersResponse, $c:expr, $r:expr) => { bt::ClaimableVouchersResponse_Unavailable { code: code_val($c), reason: reason_val($r) } };
    (PowStatusResponse, $c:expr, $r:expr) => { bt::PowStatusResponse_Unavailable { code: code_val($c), reason: reason_val($r) } };
    (PowStartMiningResponse, $c:expr, $r:expr) => { bt::PowStartMiningResponse_Unavailable { code: code_val($c), reason: reason_val($r) } };
    (PowStopMiningResponse, $c:expr, $r:expr) => { bt::PowStopMiningResponse_Unavailable { code: code_val($c), reason: reason_val($r) } };
    (PowClaimableRewardsResponse, $c:expr, $r:expr) => { bt::PowClaimableRewardsResponse_Unavailable { code: code_val($c), reason: reason_val($r) } };
    (BlendRequirementsResponse, $c:expr, $r:expr) => { bt::BlendRequirementsResponse_Unavailable { code: code_val($c), reason: reason_val($r) } };
    (BlendRewardsResponse, $c:expr, $r:expr) => { bt::BlendRewardsResponse_Unavailable { code: code_val($c), reason: reason_val($r) } };
    (BlendStatusResponse, $c:expr, $r:expr) => { bt::BlendStatusResponse_Unavailable { code: code_val($c), reason: reason_val($r) } };
    (BlockResponse, $c:expr, $r:expr) => { bt::BlockResponse_Unavailable { code: code_val($c), reason: reason_val($r) } };
    (TransactionResponse, $c:expr, $r:expr) => { bt::TransactionResponse_Unavailable { code: code_val($c), reason: reason_val($r) } };
    (BlocksResponse, $c:expr, $r:expr) => { bt::BlocksResponse_Unavailable { code: code_val($c), reason: reason_val($r) } };
    (BlockEventsResponse, $c:expr, $r:expr) => { bt::BlockEventsResponse_Unavailable { code: code_val($c), reason: reason_val($r) } };
    (ChannelStateResponse, $c:expr, $r:expr) => { bt::ChannelStateResponse_Unavailable { code: code_val($c), reason: reason_val($r) } };
    (BlendInfoResponse, $c:expr, $r:expr) => { bt::BlendInfoResponse_Unavailable { code: code_val($c), reason: reason_val($r) } };
    (ParticipationDataResponse, $c:expr, $r:expr) => { bt::ParticipationDataResponse_Unavailable { code: code_val($c), reason: reason_val($r) } };
    (TransferFundsResponse, $c:expr, $r:expr) => { bt::TransferFundsResponse_Unavailable { code: code_val($c), reason: reason_val($r) } };
    (ChannelDepositResponse, $c:expr, $r:expr) => { bt::ChannelDepositResponse_Unavailable { code: code_val($c), reason: reason_val($r) } };
    (ChannelDepositWithNotesResponse, $c:expr, $r:expr) => { bt::ChannelDepositWithNotesResponse_Unavailable { code: code_val($c), reason: reason_val($r) } };
    (LeaderClaimResponse, $c:expr, $r:expr) => { bt::LeaderClaimResponse_Unavailable { code: code_val($c), reason: reason_val($r) } };
    (PowClaimResponse, $c:expr, $r:expr) => { bt::PowClaimResponse_Unavailable { code: code_val($c), reason: reason_val($r) } };
    (BlendJoinAsCoreNodeResponse, $c:expr, $r:expr) => { bt::BlendJoinAsCoreNodeResponse_Unavailable { code: code_val($c), reason: reason_val($r) } };
    (BlendWithdrawResponse, $c:expr, $r:expr) => { bt::BlendWithdrawResponse_Unavailable { code: code_val($c), reason: reason_val($r) } };
    (WalletFundTxResponse, $c:expr, $r:expr) => { bt::WalletFundTxResponse_Unavailable { code: code_val($c), reason: reason_val($r) } };
    (SubmitSignedTransactionResponse, $c:expr, $r:expr) => { bt::SubmitSignedTransactionResponse_Unavailable { code: code_val($c), reason: reason_val($r) } };
    (SpendStatusResponse, $c:expr, $r:expr) => { bt::SpendStatusResponse_Unavailable { code: code_val($c), reason: reason_val($r) } };
    (GenerateKeyResponse, $c:expr, $r:expr) => { bt::GenerateKeyResponse_Unavailable { code: code_val($c), reason: reason_val($r) } };
    (AddPlacedKeyResponse, $c:expr, $r:expr) => { bt::AddPlacedKeyResponse_Unavailable { code: code_val($c), reason: reason_val($r) } };
}

// --- Pure mapping helpers (library structs -> contract types) ------------------------

fn map_time_info(t: TimeInfoData) -> Result<bt::TimeInfoResponse_Ok, ReadError> {
    if t.eras.len() > MAX_LIST_ITEMS {
        return Err(ReadError::too_large(format!(
            "time_info's eras: {} items, past {MAX_LIST_ITEMS}",
            t.eras.len()
        )));
    }
    if t.eras.is_empty() {
        return Err(ReadError::unmapped("time_info with no era"));
    }
    let eras = t
        .eras
        .into_iter()
        .map(|e| bt::EraTiming {
            first_epoch: e.first_epoch,
            slot_duration_ms: e.slot_duration_ms,
            slots_per_epoch: e.slots_per_epoch,
        })
        .collect();
    Ok(bt::TimeInfoResponse_Ok {
        genesis_time: t.genesis_time_unix,
        current_slot: t.current_slot,
        current_epoch: t.current_epoch,
        eras,
    })
}

fn map_known_addresses(addrs: Vec<[u8; 32]>) -> Result<bt::KnownAddressesResponse_Ok, ReadError> {
    if addrs.len() > MAX_LIST_ITEMS {
        return Err(ReadError::too_large(format!(
            "known_addresses: {} items, past {MAX_LIST_ITEMS}",
            addrs.len()
        )));
    }
    Ok(bt::KnownAddressesResponse_Ok {
        addresses: addrs.into_iter().map(bt::Key).collect(),
    })
}

fn map_wallet_notes(w: WalletNotesData) -> Result<bt::WalletNotesResponse_Ok, ReadError> {
    if w.notes.len() > MAX_LIST_ITEMS {
        return Err(ReadError::too_large(format!(
            "wallet_notes: {} items, past {MAX_LIST_ITEMS}",
            w.notes.len()
        )));
    }
    Ok(bt::WalletNotesResponse_Ok {
        tip: bt::HeaderId(w.tip),
        notes: w
            .notes
            .into_iter()
            .map(|n| bt::WalletNote {
                id: bt::NoteId(n.id),
                value: n.value,
            })
            .collect(),
    })
}

fn map_leader_aged_notes(l: LeaderAgedNotesData) -> Result<bt::LeaderAgedNotesResponse_Ok, ReadError> {
    if l.notes.len() > MAX_LIST_ITEMS {
        return Err(ReadError::too_large(format!(
            "leader_aged_notes: {} items, past {MAX_LIST_ITEMS}",
            l.notes.len()
        )));
    }
    Ok(bt::LeaderAgedNotesResponse_Ok {
        tip: bt::HeaderId(l.tip),
        notes: l
            .notes
            .into_iter()
            .map(|n| bt::LeaderAgedNote {
                id: bt::NoteId(n.id),
                value: n.value,
                public_key: bt::Key(n.public_key),
            })
            .collect(),
        total_value: l.total_value,
    })
}

fn map_claimable_vouchers(
    v: ClaimableVouchersData,
) -> Result<bt::ClaimableVouchersResponse_Ok, ReadError> {
    if v.vouchers.len() > MAX_LIST_ITEMS {
        return Err(ReadError::too_large(format!(
            "claimable_vouchers: {} items, past {MAX_LIST_ITEMS}",
            v.vouchers.len()
        )));
    }
    Ok(bt::ClaimableVouchersResponse_Ok {
        tip: bt::HeaderId(v.tip),
        vouchers: v
            .vouchers
            .into_iter()
            .map(|c| bt::ClaimableVoucher {
                commitment: bt::Hash(c.commitment),
                nullifier: bt::Hash(c.nullifier),
            })
            .collect(),
        reward_amount: v.reward_amount,
        total_claimable: v.total_claimable,
    })
}

fn map_pow_status(p: PowStatusData) -> Result<bt::PowStatusResponse_Ok, ReadError> {
    if p.targets.len() > MAX_LIST_ITEMS {
        return Err(ReadError::too_large(format!(
            "pow_status's targets: {} items, past {MAX_LIST_ITEMS}",
            p.targets.len()
        )));
    }
    let tick_unit = match p.tick_unit {
        0 => bt::TickUnit::Seconds,
        1 => bt::TickUnit::Slots,
        other => return Err(ReadError::unmapped(format!("a tick unit {other}"))),
    };
    let targets = p
        .targets
        .into_iter()
        .map(|t| bt::PowClaimTarget {
            public_key: bt::Key(t.public_key),
            threshold: t.threshold,
            balance: t.balance,
        })
        .collect();
    Ok(bt::PowStatusResponse_Ok {
        mining: p.is_mining,
        rewards_enabled: p.are_rewards_enabled,
        auto_claim: bt::PowAutoClaim {
            armed: p.is_armed,
            tick: p.tick,
            tick_unit,
            targets,
        },
    })
}

fn map_pow_rewards(r: PowRewardsData) -> Result<bt::PowClaimableRewardsResponse_Ok, ReadError> {
    if r.slots_until_expiry.len() > MAX_LIST_ITEMS {
        return Err(ReadError::too_large(format!(
            "pow_claimable_rewards: {} items, past {MAX_LIST_ITEMS}",
            r.slots_until_expiry.len()
        )));
    }
    Ok(bt::PowClaimableRewardsResponse_Ok {
        claimable_tickets: r.claimable_tickets,
        slots_until_expiry: r.slots_until_expiry,
    })
}

fn map_blend_requirements(
    b: BlendRequirementsData,
) -> Result<bt::BlendRequirementsResponse_Ok, ReadError> {
    Ok(bt::BlendRequirementsResponse_Ok {
        minimum_stake: b.minimum_stake,
        declaration_activation_delay_epochs: b.declaration_activation_delay_epochs,
        withdrawal_unlock_delay_epochs: b.withdrawal_unlock_delay_epochs,
        inactivity_timeout_epochs: b.inactivity_timeout_epochs,
        minimum_network_size_for_rewards: b.minimum_network_size_for_rewards,
    })
}

fn map_blend_rewards(b: BlendRewardsData) -> Result<bt::BlendRewardsResponse_Ok, ReadError> {
    let estimate = b.estimate.map(|e| bt::BlendRewardEstimate {
        activity_epoch: e.activity_epoch,
        pool: e.pool,
        network_size: e.network_size,
        network_proofs: e.network_proofs,
        in_activity_epoch: e.in_activity_epoch,
        did_submit_proof: e.did_submit_proof,
        is_premium: e.is_premium,
        estimated_reward: e.estimated_reward,
    });
    Ok(bt::BlendRewardsResponse_Ok {
        zk_id: bt::Key(b.zk_id),
        estimate,
    })
}

fn map_declaration_state(v: i32) -> Result<bt::DeclarationState, ReadError> {
    match v {
        0 => Ok(bt::DeclarationState::NotDeclared),
        1 => Ok(bt::DeclarationState::Pending),
        2 => Ok(bt::DeclarationState::Activating),
        3 => Ok(bt::DeclarationState::Active),
        4 => Ok(bt::DeclarationState::Inactive),
        5 => Ok(bt::DeclarationState::Withdrawn),
        other => Err(ReadError::unmapped(format!("a declaration state {other}"))),
    }
}

fn map_proof_state(v: i32) -> Result<bt::ProofState, ReadError> {
    match v {
        0 => Ok(bt::ProofState::Pending),
        1 => Ok(bt::ProofState::Accepted),
        2 => Ok(bt::ProofState::Failed),
        3 => Ok(bt::ProofState::NotRequired),
        other => Err(ReadError::unmapped(format!("a proof state {other}"))),
    }
}

fn map_proof_reason(v: i32) -> Result<bt::ProofReason, ReadError> {
    match v {
        0 => Ok(bt::ProofReason::NoProof),
        1 => Ok(bt::ProofReason::DeclarationNotFound),
        2 => Ok(bt::ProofReason::FundingFailed),
        3 => Ok(bt::ProofReason::TransactionBuildFailed),
        4 => Ok(bt::ProofReason::MempoolRejected),
        5 => Ok(bt::ProofReason::FirstEpoch),
        6 => Ok(bt::ProofReason::NetworkBelowMinimum),
        7 => Ok(bt::ProofReason::NotInActivityEpoch),
        other => Err(ReadError::unmapped(format!("a proof reason {other}"))),
    }
}

fn map_deployment_info(d: DeploymentInfoData) -> Result<bt::DeploymentInfoResponse_Ok, ReadError> {
    let bt_text_256 = |s: String| -> Result<BoundedText<1, 256>, ReadError> {
        BoundedText::<1, 256>::new(s)
            .map_err(|_| ReadError::unmapped("a deployment name the contract cannot carry"))
    };
    let bt_text_64 = |s: String| -> Result<BoundedText<1, 64>, ReadError> {
        BoundedText::<1, 64>::new(s)
            .map_err(|_| ReadError::unmapped("a deployment name the contract cannot carry"))
    };
    Ok(bt::DeploymentInfoResponse_Ok {
        chain_id: bt_text_256(d.chain_id)?,
        genesis_time: d.genesis_time,
        node_version: bt_text_64(d.node_version)?,
        protocol_names: bt::ProtocolNames {
            blend: bt_text_256(d.blend)?,
            cryptarchia: bt_text_256(d.cryptarchia)?,
            kademlia: bt_text_256(d.kademlia)?,
            identify: bt_text_256(d.identify)?,
            chain_sync: bt_text_256(d.chain_sync)?,
            mempool: bt_text_256(d.mempool)?,
        },
    })
}

fn map_blend_status(b: BlendStatusData) -> Result<bt::BlendStatusResponse_Ok, ReadError> {
    let declaration_state = map_declaration_state(b.declaration_state)?;
    let declaration = match b.declaration {
        None => None,
        Some(d) => {
            if d.locators.len() > MAX_LIST_ITEMS {
                return Err(ReadError::too_large(format!(
                    "locator: {}",
                    d.locators.len()
                )));
            }
            let mut locators = Vec::with_capacity(d.locators.len());
            for loc in d.locators {
                let s = BoundedText::<0, 512>::new(loc)
                    .map_err(|_| ReadError::unmapped("a locator the contract cannot carry"))?;
                locators.push(s);
            }
            Some(bt::BlendDeclaration {
                id: bt::Hash(d.id),
                provider_id: bt::Key(d.provider_id),
                locked_note_id: bt::NoteId(d.locked_note_id),
                locators,
                zk_id: bt::Key(d.zk_id),
                created_epoch: d.created_epoch,
                withdraw_at: d.withdraw_at,
                first_epoch_in_snapshot: d.first_epoch_in_snapshot,
            })
        }
    };
    let activity = match b.activity {
        None => None,
        Some(a) => {
            let proof = map_proof_state(a.proof_state)?;
            let proof_reason = match a.proof_reason {
                Some(r) => Some(map_proof_reason(r)?),
                None => None,
            };
            Some(bt::BlendActivity {
                activity_epoch: a.activity_epoch,
                proof,
                proof_reason,
                last_active_epoch: a.last_active_epoch,
                last_fee: a.last_fee,
            })
        }
    };
    let core = b.core.map(|c| bt::BlendCore {
        epoch_peers_total: c.epoch_peers_total,
        epoch_peers_healthy: c.epoch_peers_healthy,
        tokens_collected_in_current_epoch: c.tokens_collected_in_current_epoch,
    });
    Ok(bt::BlendStatusResponse_Ok {
        declaration_state,
        current_epoch: b.current_epoch,
        declaration,
        activity,
        core,
    })
}

fn reason_of(code: &str) -> &'static str {
    match code {
        CODE_SPEND_REFUSED => "the wallet does not hold enough spendable funds",
        CODE_CHANNEL_UNKNOWN => "the node does not know the channel",
        CODE_ID_REUSED => "the request id was used for another request",
        CODE_IN_FLIGHT => "the spend with this request id is running",
        CODE_INTERRUPTED => "the spend with this request id was interrupted: its outcome is unknown",
        CODE_CANCELLED => "the spend was cancelled before it started; nothing was spent",
        CODE_NO_REWARDS => "there is nothing to claim",
        CODE_RECORD_FAILED => "the spend's record cannot be written; nothing was spent",
        CODE_BUSY => "the module is busy",
        CODE_NODE_STOPPED => "the node has stopped",
        CODE_BAD_REQUEST => "an argument is out of the module's bounds",
        _ => "the library refused the call",
    }
}

fn refused_as(code: impl Into<String>, reason: &str) -> SpendAnswer {
    let c = code.into();
    let r = if !reason.is_empty() {
        reason.to_owned()
    } else {
        reason_of(&c).to_owned()
    };
    SpendAnswer::Refused { code: c, reason: r }
}

fn recorded_answer(r: &SpendRecord) -> SpendAnswer {
    match r.state {
        SpendState::Running => refused_as(CODE_IN_FLIGHT, ""),
        SpendState::Interrupted => refused_as(CODE_INTERRUPTED, ""),
        SpendState::Failed => refused_as(r.code.clone(), ""),
        SpendState::Done => SpendAnswer::Done {
            outcome: r.outcome,
            hash: r.hash,
            unlocks_at_epoch: r.unlocks_at_epoch,
        },
    }
}

// --- NodeState helper methods (all called on confined module thread) -----------------

impl NodeState {
    fn note_call(&mut self, name: &str, ms: f64) {
        let l = self.call_ms.entry(name.to_owned()).or_default();
        l.push(ms);
        if l.len() > 64 {
            l.remove(0);
        }
    }

    fn unmapped_log(&mut self, what: &str) {
        self.unmapped_count += 1;
        log(&format!(
            "the library answered what the mapping cannot represent ({}): {what}",
            self.unmapped_count
        ));
    }

    fn node_stopped(&mut self, library: &str) {
        if self.stopped {
            return;
        }
        self.stopped = true;
        let reason = clip(&format!("the blockchain node stopped by itself: {library}"), MAX_REASON);
        log(&reason);
        let rc_reason = RcReason(
            BoundedText::<0, 512>::new(reason)
                .unwrap_or_else(|_| BoundedText::<0, 512>::new("").expect("empty valid")),
        );
        let req = ReportFailureRequest {
            reason: Some(rc_reason),
        };
        if self.routes.is_none() {
            match RouteSet::new_confined(&self.services) {
                Ok(rs) => self.routes = Some(rs),
                Err(e) => {
                    log(&format!("report_failure was not prepared: {e:?}"));
                    return;
                }
            }
        }
        let Some(routes) = self.routes.as_ref() else {
            return;
        };
        match routes.prepare_rc_typed::<ReportFailureRequest, ReportFailureResponse>(
            "report_failure",
            &req,
            None,
            |outcome| {
                let code = match outcome {
                    Ok(_) => ErrorCode::Ok as i32,
                    Err(f) => f.code() as i32,
                };
                REPORT_OUTCOME.store(code, Ordering::SeqCst);
            },
        ) {
            Ok(prep) => {
                prep.submit();
                self.report = Some(prep);
            }
            Err(e) => {
                log(&format!("report_failure was not prepared: {e:?}"));
            }
        }
    }

    fn refusal(&mut self, err: &LibError) -> (String, String) {
        if err.code == STATUS_NODE_STOPPED || err.code == LBG_NO_NODE {
            self.node_stopped(&err.message);
            (CODE_NODE_STOPPED.into(), "the node has stopped".into())
        } else if spends::refused_for_funds(&err.message) {
            log(&format!("the wallet cannot fund the call: {}", err.message));
            (
                CODE_SPEND_REFUSED.into(),
                "the wallet does not hold enough spendable funds".into(),
            )
        } else {
            log(&format!(
                "the library refused a call ({}): {}",
                err.code, err.message
            ));
            (
                CODE_LIBRARY_ERROR.into(),
                "the library refused the call".into(),
            )
        }
    }

    fn spend_code(&mut self, kind: SpendKind, err: &LibError) -> String {
        if err.code == STATUS_NODE_STOPPED || err.code == LBG_NO_NODE {
            self.node_stopped(&err.message);
            CODE_NODE_STOPPED.into()
        } else if kind == SpendKind::PowClaim && err.code == STATUS_NOT_FOUND {
            CODE_NO_REWARDS.into()
        } else if spends::refused_for_funds(&err.message) {
            log(&format!("the wallet cannot fund a spend: {}", err.message));
            CODE_SPEND_REFUSED.into()
        } else {
            log(&format!(
                "the library refused a spend ({}): {}",
                err.code, err.message
            ));
            CODE_LIBRARY_ERROR.into()
        }
    }

    fn bound_prover_log(&mut self) {
        match sys::bound_log(&self.prover_log, self.log_bound) {
            Err(e) => {
                if !self.log_refused {
                    self.log_refused = true;
                    log(&format!("the prover's log is not bounded: {e}"));
                }
            }
            Ok(true) => {
                self.log_emptied += 1;
                log(&format!(
                    "the prover's {PROVER_LOG_NAME} passed {} bytes and was emptied ({})",
                    self.log_bound, self.log_emptied
                ));
            }
            Ok(false) => {}
        }
    }

    fn leave_prover_dir(&mut self) {
        if let Some(prior) = self.prior_dir.take() {
            if let Err(e) = std::env::set_current_dir(&prior) {
                log(&format!("cannot return to {}: {e}", prior.display()));
            }
        }
    }

    fn note_written(&mut self, w: &Result<(), String>) {
        if let Err(e) = w {
            if self.writes_failed == 0 {
                log(&format!(
                    "the spend records were not written (each processed block tries again): {e}"
                ));
            }
            self.writes_failed += 1;
        } else if self.writes_failed > 0 {
            log(&format!(
                "the spend records are written again, after {} failed",
                self.writes_failed
            ));
            self.writes_failed = 0;
        }
    }

    fn start_write(&mut self) {
        let bytes = self.book.encoded();
        let path = self.book.path.clone();
        if let Some(id) = self
            .engine
            .submit(WorkerClass::Store, JobRequest::WriteDurable { path, data: bytes })
        {
            self.write_job = Some(id);
            return;
        }
        // Fallback when engine is closed or full: write synchronously here.
        let w = self.book.save();
        self.note_written(&w);
        let waiters = std::mem::take(&mut self.write_then);
        for slot in waiters {
            slot.complete(w.clone());
        }
    }

    fn persist(&mut self, waiter: Option<Slot<Result<(), String>>>) {
        if self.write_job.is_some() {
            self.write_again = true;
            if let Some(s) = waiter {
                self.next_then.push(s);
            }
            return;
        }
        if let Some(s) = waiter {
            self.write_then.push(s);
        }
        self.start_write();
    }

    fn persisted(&mut self) -> Slot<Result<(), String>> {
        let s = Slot::new();
        self.persist(Some(s.clone()));
        s
    }

    fn publish_counted<E: ::logos_sdk::provider::Event>(&mut self, event: &E) {
        match self.services.publish(event) {
            Err(e) => {
                self.events_dropped += 1;
                log(&format!("an event was not published: {:?}", e.code()));
            }
            Ok(()) => {
                self.events_published += 1;
            }
        }
    }

    fn dropped(&mut self, what: &str, why: &str) {
        self.events_dropped += 1;
        log(&format!(
            "{what} was dropped ({}): {why}",
            self.events_dropped
        ));
    }

    fn note_block(&mut self, b: &bt::NewBlockEvent) {
        let hashes: Vec<[u8; 32]> = b.transactions.iter().map(|h| h.0).collect();
        let mut changed = false;
        for h in &hashes {
            if self.book.mark_included(h, &b.header_id.0, b.slot) {
                changed = true;
            }
        }
        self.seen.push(SeenBlock {
            header: b.header_id.0,
            slot: b.slot,
            hashes,
        });
        if self.seen.len() > RECENT_BLOCKS {
            self.seen.remove(0);
        }
        if changed || self.writes_failed > 0 {
            self.persist(None);
        }
    }

    fn mark_seen(&mut self, i: usize) {
        let target = self.book.records()[i].hash;
        for b in &self.seen {
            if b.hashes.iter().any(|h| *h == target) {
                let _ = self.book.mark_included(&target, &b.header, b.slot);
                return;
            }
        }
    }

    fn finish_spend_outcome(
        &mut self,
        job: &SpendJob,
        outcome: Option<JobOutcome>,
        persist_async: bool,
    ) {
        let mut recorded = false;
        if let Some(out) = outcome {
            self.note_call(job.name, out.call_ms);
            if let Some(i) = self.book.find(&job.rid) {
                match out.result {
                    Ok(payload) => {
                        let (so, hash, unlocks) = match (job.kind, payload) {
                            (SpendKind::BlendJoin, JobPayload::Hash(h)) => {
                                (SpendOutcome::Declared, h, 0)
                            }
                            (
                                SpendKind::BlendWithdraw,
                                JobPayload::Withdrawn {
                                    tx_hash,
                                    unlocks_at_epoch,
                                },
                            ) => (SpendOutcome::Withdrawn, tx_hash, unlocks_at_epoch),
                            (_, JobPayload::Hash(h)) => (SpendOutcome::Submitted, h, 0),
                            _ => (SpendOutcome::Submitted, [0u8; 32], 0),
                        };
                        self.book.finish_done(i, so, hash, unlocks);
                        if so != SpendOutcome::Declared {
                            self.mark_seen(i);
                        }
                    }
                    // `failed` says that nothing was spent, and a panic or a lost
                    // reply may have come after the post. `interrupted` says what is
                    // known: the outcome is not, so look at the chain.
                    Err(e) if out.panicked || spends::reply_lost(&e.message) => {
                        log(&format!(
                            "a spend's outcome is unknown, it is recorded `interrupted` ({}): {}",
                            e.code, e.message
                        ));
                        self.book.finish_interrupted(i);
                    }
                    Err(e) => {
                        let code = self.spend_code(job.kind, &e);
                        self.book.finish_failed(i, code);
                    }
                }
                if persist_async {
                    let waiter = job.waiter.clone();
                    let wslot = self.persisted();
                    spawn_local(async move {
                        let w = wslot.wait().await;
                        if let Err(e) = w {
                            log(&format!(
                                "a spend's record was not written (it reads `interrupted` after a restart): {e}"
                            ));
                        }
                        waiter.complete(());
                    });
                }
                recorded = true;
            } else {
                log(&format!("a spend ended with no record: {}", job.name));
            }
        } else {
            log("a spend's result is gone: its record stays `running`");
        }
        if !recorded || !persist_async {
            job.waiter.complete(());
        }
    }

    fn cancel_queued_spend(&mut self, id: u64, persist_async: bool) -> bool {
        if !self.engine.cancel_queued(id) {
            return false;
        }
        if let Some(job) = self.spend_jobs.remove(&id) {
            if let Some(i) = self.book.find(&job.rid) {
                self.book.finish_failed(i, CODE_CANCELLED);
                if persist_async {
                    let waiter = job.waiter.clone();
                    let wslot = self.persisted();
                    spawn_local(async move {
                        let w = wslot.wait().await;
                        if let Err(e) = w {
                            log(&format!(
                                "a cancelled spend's record was not written (it reads `interrupted` after a restart): {e}"
                            ));
                        }
                        waiter.complete(());
                    });
                } else {
                    job.waiter.complete(());
                }
            } else {
                job.waiter.complete(());
            }
        }
        true
    }

    fn wake_key_turns(&mut self) {
        let turns = std::mem::take(&mut self.key_turns);
        for s in turns {
            s.complete(());
        }
    }

    fn count_added(&mut self, title: &str, zk: bool, public_section: &str) -> Option<(String, [u8; 32])> {
        let section = keys::parse_public_section(public_section);
        let id = keys::id_of(&section, title)?.to_owned();
        let key = keys::hex_key(&id)?;
        if zk && keys::titles_holding(&section, &id) == 1 {
            self.added_keys.push(key);
        }
        Some((id, key))
    }

    fn apply_key_answer(&mut self, job: &mut KeyJobState, kr: KeyJobOutcome) {
        if kr.code == STATUS_OK {
            if !kr.message.is_empty() {
                log(&format!("a key method: {}", kr.message));
            }
            let Some((id, key)) = self.count_added(&job.title, job.zk, &kr.public_section) else {
                self.unmapped_log("the new keystore names no 32-byte key for the title");
                job.code = CODE_UNMAPPED.into();
                job.reason = "the key is in the keystore, but its public key cannot be read".into();
                return;
            };
            if !kr.made_id.is_empty() && !kr.made_id.eq_ignore_ascii_case(&id) {
                log("generate_key: the library's key id differs from its keystore's");
            }
            job.ok = true;
            job.public_key = key;
            return;
        }
        if kr.code == LBG_KEY_NOT_SYNCED {
            log(&format!("a key method: {}", kr.message));
            if self.count_added(&job.title, job.zk, &kr.public_section).is_none() {
                self.unmapped_log("the new keystore names no 32-byte key for the title");
            }
            job.code = CODE_KEYSTORE_NOT_SYNCED.into();
            job.reason = if job.placed {
                format!(
                    "the key is in the keystore, but its directory was not synced, so a \
                     power cut may lose it: keep {KEY_IMPORT_NAME}; after the next start add it \
                     again: title-exists then means the key is in, and the file can go"
                )
            } else {
                "the key is in the keystore, but its directory was not synced, so a \
                 power cut may lose it: do not use it; make another under a new title"
                    .into()
            };
            return;
        }
        let left = if kr.file_left {
            "; the key file is left in place"
        } else {
            ""
        };
        match kr.code {
            LBG_KEY_TITLE_EXISTS => {
                job.code = CODE_TITLE_EXISTS.into();
                job.reason = "the keystore holds that title".into();
            }
            LBG_KEY_MISSING => {
                job.code = CODE_KEY_FILE_MISSING.into();
                job.reason = format!(
                    "no key is placed at {KEY_IMPORT_NAME} in the state directory"
                );
            }
            LBG_KEY_UNSAFE => {
                job.code = CODE_KEY_FILE_UNSAFE.into();
                job.reason = clip(&format!("{}{left}", kr.message), MAX_REASON);
            }
            LBG_KEY_MALFORMED => {
                job.code = CODE_KEY_FILE_MALFORMED.into();
                job.reason = format!(
                    "the placed key is not 64 hex digits and at most one newline{left}"
                );
            }
            LBG_IO_ERROR | LBG_TRUNCATED => {
                log(&format!("a key method: {}", kr.message));
                job.code = CODE_KEYSTORE_FAILED.into();
                job.reason = format!("the keystore is unchanged{left}");
            }
            STATUS_NODE_STOPPED | LBG_NO_NODE => {
                job.code = CODE_NODE_STOPPED.into();
                job.reason = format!("the node is stopping{left}");
            }
            _ => {
                log(&format!("a key method: {}", kr.message));
                job.code = CODE_LIBRARY_ERROR.into();
                job.reason = format!("the library refused the call{left}");
            }
        }
    }

    fn finish_key_outcome(&mut self, job_rc: Option<Rc<RefCell<KeyJobState>>>, outcome: Option<JobOutcome>) {
        if let Some(ref jrc) = job_rc {
            let mut j = jrc.borrow_mut();
            match outcome {
                Some(out) => match out.result {
                    Ok(JobPayload::KeyResult(kr)) => self.apply_key_answer(&mut j, kr),
                    Err(e) => {
                        let kr = KeyJobOutcome {
                            code: e.code,
                            message: e.message,
                            made_id: String::new(),
                            public_section: String::new(),
                            file_left: false,
                        };
                        self.apply_key_answer(&mut j, kr);
                    }
                    Ok(_) => {
                        j.code = CODE_LIBRARY_ERROR.into();
                        j.reason = "the library refused the call".into();
                    }
                },
                None => {
                    j.code = CODE_NODE_STOPPED.into();
                    j.reason = "the node is stopping".into();
                }
            }
            j.done.complete(());
        }
        self.wake_key_turns();
    }

    #[cfg(feature = "test-hooks")]
    fn read_test_hooks(&mut self) {
        let path = self.state_dir.join("lcn-test-hooks");
        let Ok(text) = std::fs::read_to_string(&path) else {
            return;
        };
        for raw in text.lines() {
            let line = raw.trim();
            let Some((k, v)) = line.split_once('=') else {
                continue;
            };
            match k {
                "watchdog_ms" => {
                    if let Ok(n) = v.parse::<u64>() {
                        self.watch_ms = n;
                    }
                }
                "network_slow_ms" => {
                    if let Ok(n) = v.parse::<u32>() {
                        self.engine.configure_hooks(|h| h.network_slow_ms = n);
                    }
                }
                "swap_deployment" => {
                    self.swap_deployment = v.to_owned();
                }
                "prover_log_bound" => {
                    if let Ok(n) = v.parse::<usize>() {
                        self.log_bound = n;
                    }
                }
                "fail_start_mining" => {
                    self.fail_mining = v == "1";
                }
                "metrics_bound" => {
                    if let Ok(n) = v.parse::<usize>() {
                        self.metrics_bound = n;
                    }
                }
                "metrics_off" => {
                    self.metrics_off = v == "1";
                }
                "long_slow_ms" => {
                    if let Ok(n) = v.parse::<u32>() {
                        self.engine.configure_hooks(|h| h.long_slow_ms = n);
                    }
                }
                "panic_job" => self.engine.configure_hooks(|h| match v {
                    "network" => h.panic_network = true,
                    "long" => h.panic_long = true,
                    _ => {}
                }),
                "key_pause_ms" => {
                    if let Ok(n) = v.parse::<u32>() {
                        self.engine.configure_hooks(|h| h.key_pause_ms = n);
                    }
                }
                "key_dir_sync_fail" => {
                    let mode = match v {
                        "flush" => 1,
                        "open" => 2,
                        _ => 0,
                    };
                    self.engine.configure_hooks(|h| h.key_dir_fail = mode);
                }
                "spend_keep_ms" => {
                    if let Ok(n) = v.parse::<i64>() {
                        self.spend_keep_ms = n;
                    }
                }
                "spend_cap" => {
                    if let Ok(n) = v.parse::<usize>() {
                        self.spend_cap_hook = n;
                    }
                }
                "channel_deposit_stock" => {
                    self.deposit_stock = v == "1";
                }
                "withdraw_stub" => {
                    if let Some((hex_s, ep_s)) = v.split_once(':') {
                        if hex_s.len() == 64 {
                            if let (Ok(raw_b), Ok(ep)) = (hex::decode(hex_s), ep_s.parse::<u32>()) {
                                if let Ok(arr) = <[u8; 32]>::try_from(raw_b) {
                                    self.engine
                                        .configure_hooks(|h| h.withdraw_stub = Some((arr, ep)));
                                }
                            }
                        }
                    }
                }
                "capture_dir" => {
                    let dir = PathBuf::from(v);
                    self.engine.configure_hooks(|h| h.capture_dir = Some(dir));
                }
                "block_stream_faults" | "lib_stream_faults" => {
                    if let Some((a, b)) = v.split_once(',') {
                        if let (Ok(end_at), Ok(corrupt_at)) = (a.parse::<u64>(), b.parse::<u64>()) {
                            let stream = if k == "lib_stream_faults" { 1 } else { 0 };
                            self.engine.configure_hooks(|h| {
                                h.end_at[stream] = end_at;
                                h.corrupt_at[stream] = corrupt_at;
                            });
                        }
                    }
                }
                _ => {}
            }
        }
    }

    #[cfg(feature = "test-hooks")]
    fn write_spend_report(&self) {
        let writes_csv: Vec<String> = self
            .book
            .write_ms
            .iter()
            .map(|x| format!("{x:.3}"))
            .collect();
        let mut calls_lines = Vec::new();
        for (name, l) in &self.call_ms {
            let parts: Vec<String> = l.iter().map(|x| format!("{x:.1}")).collect();
            calls_lines.push(format!("{name}={}", parts.join(",")));
        }
        let body = format!(
            "writes={} last_write_ms={:.3} max_write_ms={:.3} max_encode_ms={:.3} records={} write_ms={}\n{}\n",
            self.book.writes,
            self.book.last_write_ms,
            self.book.max_write_ms,
            self.book.max_encode_ms,
            self.book.records().len(),
            writes_csv.join(","),
            calls_lines.join("\n"),
        );
        let _ = std::fs::write(self.state_dir.join("lcn-test-hooks.spends"), body);
    }

    #[cfg(feature = "test-hooks")]
    fn write_module_report(&self) {
        let body = format!(
            "resubscribes={} events_dropped={} events_published={} unmapped={}\n",
            self.resubscribes, self.events_dropped, self.events_published, self.unmapped_count,
        );
        let _ = std::fs::write(self.state_dir.join("lcn-test-hooks.module"), body);
    }
}

// --- Standalone state helpers (invoked from posted callbacks & methods) --------------

fn on_done_state(state: &Rc<RefCell<NodeState>>, id: u64) {
    enum Kind {
        Write,
        Key(Option<Rc<RefCell<KeyJobState>>>),
        Spend(SpendJob),
        Pending(Slot<JobOutcome>),
        None,
    }
    let (engine, kind) = {
        let mut s = state.borrow_mut();
        let engine = Arc::clone(&s.engine);
        let k = if s.write_job == Some(id) {
            s.write_job = None;
            Kind::Write
        } else if s.key_job == Some(id) {
            s.key_job = None;
            Kind::Key(s.key_run.take())
        } else if let Some(job) = s.spend_jobs.remove(&id) {
            Kind::Spend(job)
        } else if let Some(slot) = s.pending.remove(&id) {
            Kind::Pending(slot)
        } else {
            Kind::None
        };
        (engine, k)
    };
    let taken = match engine.take(id) {
        TakeResult::Found(out) => Some(out),
        TakeResult::Gone | TakeResult::Closed => None,
    };
    match kind {
        Kind::Write => {
            let mut s = state.borrow_mut();
            let w = match taken {
                Some(out) => {
                    s.book.note_write(out.call_ms);
                    match out.result {
                        Ok(_) => Ok(()),
                        Err(e) => Err(e.message),
                    }
                }
                None => Err("the write's result is gone".into()),
            };
            s.note_written(&w);
            let waiters = std::mem::take(&mut s.write_then);
            if s.write_again {
                s.write_again = false;
                s.write_then = std::mem::take(&mut s.next_then);
                s.start_write();
            }
            drop(s);
            for slot in waiters {
                slot.complete(w.clone());
            }
        }
        Kind::Key(job_rc) => {
            let mut s = state.borrow_mut();
            s.finish_key_outcome(job_rc, taken);
        }
        Kind::Spend(job) => {
            let mut s = state.borrow_mut();
            s.finish_spend_outcome(&job, taken, true);
        }
        Kind::Pending(slot) => {
            if let Some(out) = taken {
                slot.complete(out);
            }
        }
        Kind::None => {}
    }
}

async fn run_internal_state(
    state: &Rc<RefCell<NodeState>>,
    class: WorkerClass,
    req: JobRequest,
) -> Result<JobOutcome, Failure> {
    let slot = {
        let mut s = state.borrow_mut();
        let Some(id) = s.engine.submit(class, req) else {
            return Err(Failure::new(ErrorCode::NotReady, CODE_BUSY));
        };
        let slot = Slot::new();
        s.pending.insert(id, slot.clone());
        slot
    };
    Ok(slot.wait().await)
}

fn on_event_state(state: &Rc<RefCell<NodeState>>, id: u64) {
    let engine = Arc::clone(&state.borrow().engine);
    let TakeEventResult::Found { stream, event } = engine.take_event(id) else {
        return;
    };
    let is_lib = stream == 1;
    match event {
        StreamEvent::Ended => {
            let should_resub = {
                let mut s = state.borrow_mut();
                if !s.stopped && !s.closing {
                    s.resubscribes += 1;
                    log(&format!(
                        "{} ended; subscribing again ({})",
                        if is_lib {
                            "the LIB stream"
                        } else {
                            "the block stream"
                        },
                        s.resubscribes
                    ));
                    true
                } else {
                    false
                }
            };
            if should_resub {
                let st = Rc::clone(state);
                spawn_local(async move {
                    let req = if is_lib {
                        JobRequest::SubscribeLib
                    } else {
                        JobRequest::SubscribeBlocks
                    };
                    if let Ok(out) = run_internal_state(&st, WorkerClass::Short, req).await {
                        if let Err(e) = out.result {
                            let _ = st.borrow_mut().refusal(&e);
                        }
                    }
                });
            }
        }
        #[cfg(feature = "test-hooks")]
        StreamEvent::Corrupt(why) => {
            let mut s = state.borrow_mut();
            s.dropped(
                if is_lib {
                    "a LIB block"
                } else {
                    "a processed block"
                },
                &why,
            );
        }
        StreamEvent::LibBlock { event, .. } => {
            state.borrow_mut().publish_counted(&event);
        }
        StreamEvent::ProcessedBlock {
            progress,
            new_block,
            online,
            ..
        } => {
            let mut s = state.borrow_mut();
            s.publish_counted(&progress);
            s.note_block(&new_block);
            s.publish_counted(&new_block);
            if online {
                s.publish_counted(&pr::ChainMovedEvent {
                    lib: pr::Hash(progress.lib.0),
                    lib_slot: progress.lib_slot,
                    tip: pr::Hash(progress.tip.0),
                    tip_slot: progress.tip_slot,
                });
            }
        }
    }
}

fn watchdog_tick_state(state: &Rc<RefCell<NodeState>>) {
    let should_probe = {
        let mut s = state.borrow_mut();
        if s.stopped || s.closing {
            return;
        }
        s.bound_prover_log();
        if s.watch_in_flight {
            false
        } else {
            s.watch_in_flight = true;
            true
        }
    };
    if !should_probe {
        return;
    }
    let st = Rc::clone(state);
    spawn_local(async move {
        let res = run_internal_state(&st, WorkerClass::Watch, JobRequest::Cryptarchia).await;
        let mut s = st.borrow_mut();
        s.watch_in_flight = false;
        if let Ok(out) = res {
            if let Err(e) = out.result {
                if e.code == STATUS_NODE_STOPPED || e.code == LBG_NO_NODE {
                    s.node_stopped(&e.message);
                }
            }
        }
    });
}

// --- BlockchainModule core methods ---------------------------------------------------

impl BlockchainModule {

    async fn run_job(
        self: &Rc<Self>,
        inv: &Invocation,
        class: WorkerClass,
        req: JobRequest,
    ) -> Result<JobOutcome, Failure> {
        if inv.is_cancelled() {
            return Err(Failure::new(ErrorCode::Cancelled, "cancelled"));
        }
        let (id, slot) = {
            let mut s = self.state.borrow_mut();
            let Some(id) = s.engine.submit(class, req) else {
                return Err(Failure::new(ErrorCode::NotReady, CODE_BUSY));
            };
            let slot = Slot::new();
            s.pending.insert(id, slot.clone());
            (id, slot)
        };
        match WaitOrCancel::new(slot, inv.clone()).await {
            Some(out) => Ok(out),
            None => {
                let engine = {
                    let mut s = self.state.borrow_mut();
                    s.pending.remove(&id);
                    Arc::clone(&s.engine)
                };
                engine.cancel(id);
                Err(Failure::new(ErrorCode::Cancelled, "cancelled"))
            }
        }
    }

    fn map_outcome<T>(
        &self,
        out: JobOutcome,
        not_found: NotFoundAs,
        call_name: &str,
        convert: impl FnOnce(JobPayload) -> Result<T, ReadError>,
    ) -> Taken<T> {
        let mut s = self.state.borrow_mut();
        if !call_name.is_empty() {
            s.note_call(call_name, out.call_ms);
        }
        match out.result {
            Err(e) if e.code == STATUS_NOT_FOUND && not_found == NotFoundAs::Arm => Taken::NotFound,
            Err(e) if e.code == STATUS_NOT_FOUND && not_found == NotFoundAs::MetricsOff => {
                Taken::Refused {
                    code: CODE_METRICS_OFF.into(),
                    reason: "the node's metrics are off".into(),
                }
            }
            Err(e) if e.code == STATUS_NOT_FOUND && not_found == NotFoundAs::NotDeclared => {
                Taken::Refused {
                    code: CODE_NOT_DECLARED.into(),
                    reason: "the node has no Blend declaration".into(),
                }
            }
            Err(e) if e.code == LBG_TOO_LARGE => Taken::Refused {
                code: CODE_TOO_LARGE.into(),
                reason: "the answer is over the module's bound".into(),
            },
            Err(e) => {
                let (code, reason) = s.refusal(&e);
                Taken::Refused { code, reason }
            }
            Ok(payload) => match convert(payload) {
                Ok(v) => Taken::Ok(v),
                Err(re) => {
                    if let Some(code) = re.code {
                        log(&format!("a read was refused: {}", re.what));
                        Taken::Refused {
                            code: code.to_owned(),
                            reason: re.reason.unwrap_or_default().to_owned(),
                        }
                    } else if re.too_large {
                        Taken::Refused {
                            code: CODE_TOO_LARGE.into(),
                            reason: "the answer is over the module's bound".into(),
                        }
                    } else {
                        s.unmapped_log(&re.what);
                        Taken::Refused {
                            code: CODE_UNMAPPED.into(),
                            reason: "the node answered what the module cannot represent".into(),
                        }
                    }
                }
            },
        }
    }

    async fn serve_read<T>(
        self: &Rc<Self>,
        inv: &Invocation,
        class: WorkerClass,
        req: JobRequest,
        not_found: NotFoundAs,
        call_name: &str,
        convert: impl FnOnce(JobPayload) -> Result<T, ReadError>,
    ) -> Result<Taken<T>, Failure> {
        if self.state.borrow().stopped {
            return Ok(Taken::Refused {
                code: CODE_NODE_STOPPED.into(),
                reason: "the node has stopped".into(),
            });
        }
        match self.run_job(inv, class, req).await {
            Ok(out) => Ok(self.map_outcome(out, not_found, call_name, convert)),
            Err(f) if f.code() == ErrorCode::NotReady => Ok(Taken::Refused {
                code: CODE_BUSY.into(),
                reason: "the module is busy".into(),
            }),
            Err(f) => Err(f),
        }
    }

    async fn spend(
        self: &Rc<Self>,
        inv: &Invocation,
        name: &'static str,
        rid: [u8; REQUEST_ID_LEN],
        digest: [u8; 32],
        kind: SpendKind,
        req: JobRequest,
        channel: Option<[u8; 32]>,
    ) -> SpendAnswer {
        {
            let s = self.state.borrow();
            if s.closing {
                return refused_as(CODE_NODE_STOPPED, "the node is stopping");
            }
            if s.stopped {
                return refused_as(CODE_NODE_STOPPED, "");
            }
            let (lk, idx) = s.book.lookup(&rid, &digest);
            if lk == Lookup::Reused {
                return refused_as(CODE_ID_REUSED, "");
            }
            if let Some(i) = idx {
                if lk != Lookup::None {
                    return recorded_answer(&s.book.records()[i]);
                }
            }
        }

        if let Some(ch) = channel {
            match self
                .serve_read(
                    inv,
                    WorkerClass::Short,
                    JobRequest::ChannelState { channel_id: ch },
                    NotFoundAs::Arm,
                    "",
                    |p| match p {
                        JobPayload::ChannelState(c) => convert::channel_state_of(&c),
                        _ => Err(ReadError::unmapped("unexpected payload")),
                    },
                )
                .await
            {
                Err(f) if f.code() == ErrorCode::Cancelled => return SpendAnswer::Cancelled,
                Err(_) => return refused_as(CODE_LIBRARY_ERROR, ""),
                Ok(Taken::NotFound) => return refused_as(CODE_CHANNEL_UNKNOWN, ""),
                Ok(Taken::Refused { code, reason }) => return refused_as(code, &reason),
                Ok(Taken::Ok(_)) => {}
            }
            let s = self.state.borrow();
            if s.closing || s.stopped {
                return refused_as(CODE_NODE_STOPPED, "the node is stopping");
            }
        }

        // Second check + begin + start durable write with no await between check and begin.
        let write_slot = {
            let mut s = self.state.borrow_mut();
            let (lk, idx) = s.book.lookup(&rid, &digest);
            if lk == Lookup::Reused {
                return refused_as(CODE_ID_REUSED, "");
            }
            if let Some(i) = idx {
                if lk != Lookup::None {
                    return recorded_answer(&s.book.records()[i]);
                }
            }
            if !s.book.has_room(spends::now_ms()) || s.engine.long_room() <= s.starting {
                return refused_as(CODE_BUSY, "");
            }
            if let Err(e) = s.book.begin(rid, digest) {
                log(&format!("a spend's record cannot be made: {e}"));
                return refused_as(CODE_RECORD_FAILED, "");
            }
            s.starting += 1;
            s.persisted()
        };

        let waited = WaitOrCancel::new(write_slot, inv.clone()).await;
        let cancelled = waited.is_none();

        let (id, waiter) = {
            let mut s = self.state.borrow_mut();
            s.starting = s.starting.saturating_sub(1);
            if cancelled || s.closing || s.stopped {
                let code = if cancelled || s.closing {
                    CODE_CANCELLED
                } else {
                    CODE_NODE_STOPPED
                };
                if let Some(j) = s.book.find(&rid) {
                    s.book.finish_failed(j, code);
                    s.persist(None);
                }
                if cancelled {
                    return SpendAnswer::Cancelled;
                }
                return refused_as(code, "");
            }
            if let Some(Err(e)) = waited {
                log(&format!("a spend's record cannot be written: {e}"));
                s.book.drop_id(&rid);
                s.persist(None);
                return refused_as(CODE_RECORD_FAILED, "");
            }
            let Some(id) = s.engine.submit(WorkerClass::Long, req) else {
                s.book.drop_id(&rid);
                s.persist(None);
                return refused_as(CODE_BUSY, "");
            };
            let waiter = Slot::new();
            s.spend_jobs.insert(
                id,
                SpendJob {
                    rid,
                    name,
                    kind,
                    waiter: waiter.clone(),
                },
            );
            (id, waiter)
        };

        if WaitOrCancel::new(waiter, inv.clone()).await.is_none() {
            self.state.borrow_mut().cancel_queued_spend(id, true);
            return SpendAnswer::Cancelled;
        }
        let s = self.state.borrow();
        let Some(j) = s.book.find(&rid) else {
            return refused_as(CODE_LIBRARY_ERROR, "");
        };
        recorded_answer(&s.book.records()[j])
    }

    async fn key_method(
        self: &Rc<Self>,
        inv: &Invocation,
        placed: bool,
        title: String,
        key_type: bt::KeyType,
    ) -> Result<Rc<RefCell<KeyJobState>>, Failure> {
        let zk = matches!(key_type, bt::KeyType::Zk);
        let job = Rc::new(RefCell::new(KeyJobState {
            title: title.clone(),
            zk,
            placed,
            ok: false,
            public_key: [0u8; 32],
            code: String::new(),
            reason: String::new(),
            done: Slot::new(),
        }));
        {
            let s = self.state.borrow();
            if s.closing || s.stopped {
                {
                    let mut j = job.borrow_mut();
                    j.code = CODE_NODE_STOPPED.into();
                    j.reason = "the node has stopped".into();
                }
                return Ok(job);
            }
        }
        if !keys::valid_title(&title) {
            {
                let mut j = job.borrow_mut();
                j.code = CODE_BAD_REQUEST.into();
                j.reason = "a title is 1 to 64 of A-Z, a-z, 0-9, _ and -".into();
            }
            return Ok(job);
        }
        loop {
            let turn = {
                let mut s = self.state.borrow_mut();
                if s.closing || s.stopped {
                    {
                        let mut j = job.borrow_mut();
                        j.code = CODE_NODE_STOPPED.into();
                        j.reason = "the node has stopped".into();
                    }
                    return Ok(job);
                }
                if s.key_job.is_none() {
                    None
                } else {
                    let slot = Slot::new();
                    s.key_turns.push(slot.clone());
                    Some(slot)
                }
            };
            let Some(slot) = turn else {
                break;
            };
            if WaitOrCancel::new(slot, inv.clone()).await.is_none() {
                return Err(Failure::new(ErrorCode::Cancelled, "cancelled"));
            }
        }
        let (id, done_slot) = {
            let mut s = self.state.borrow_mut();
            if s.closing || s.stopped {
                {
                    let mut j = job.borrow_mut();
                    j.code = CODE_NODE_STOPPED.into();
                    j.reason = "the node has stopped".into();
                }
                return Ok(job);
            }
            let keystore_path = keystore::keystore_path(&s.state_dir);
            let key_type_u = if zk { 1u32 } else { 0u32 };
            let req = if placed {
                JobRequest::AddPlacedKey {
                    keystore_path,
                    title,
                    key_type: key_type_u,
                    placed_path: s.state_dir.join(KEY_IMPORT_NAME),
                }
            } else {
                JobRequest::GenerateKey {
                    keystore_path,
                    title,
                    key_type: key_type_u,
                }
            };
            let Some(id) = s.engine.submit(WorkerClass::Short, req) else {
                {
                    let mut j = job.borrow_mut();
                    j.code = CODE_BUSY.into();
                    j.reason = "the module is busy".into();
                }
                return Ok(job);
            };
            let done_slot = job.borrow().done.clone();
            s.key_job = Some(id);
            s.key_run = Some(Rc::clone(&job));
            (id, done_slot)
        };
        if WaitOrCancel::new(done_slot, inv.clone()).await.is_none() {
            let mut s = self.state.borrow_mut();
            if s.engine.cancel_queued(id) {
                s.key_job = None;
                s.key_run = None;
                s.wake_key_turns();
            }
            return Err(Failure::new(ErrorCode::Cancelled, "cancelled"));
        }
        Ok(job)
    }

    async fn wallet_read_balance(
        self: &Rc<Self>,
        inv: &Invocation,
        address: [u8; 32],
        request_tip: Option<[u8; 32]>,
    ) -> Result<bt::BalanceResponse, Failure> {
        {
            let s = self.state.borrow();
            if s.stopped {
                return Ok(unavail!(
                    BalanceResponse,
                    CODE_NODE_STOPPED,
                    "the node has stopped"
                ));
            }
            if s.added_keys.contains(&address) {
                return Ok(unavail!(
                    BalanceResponse,
                    CODE_KEY_NOT_LOADED,
                    "the key was added since this start: the next start loads it"
                ));
            }
        }
        let tip = match request_tip {
            Some(t) => t,
            None => match self
                .run_job(inv, WorkerClass::Short, JobRequest::Cryptarchia)
                .await
            {
                Err(f) if f.code() == ErrorCode::NotReady => {
                    return Ok(unavail!(BalanceResponse, CODE_BUSY, "the module is busy"));
                }
                Err(f) => return Err(f),
                Ok(out) => match out.result {
                    Ok(JobPayload::Cryptarchia(c)) => c.tip,
                    Err(e) => {
                        let (c, r) = self.state.borrow_mut().refusal(&e);
                        return Ok(unavail!(BalanceResponse, &c, &r));
                    }
                    _ => {
                        return Ok(unavail!(
                            BalanceResponse,
                            CODE_LIBRARY_ERROR,
                            "the library refused the call"
                        ));
                    }
                },
            },
        };
        match self
            .serve_read(
                inv,
                WorkerClass::Short,
                JobRequest::Balance {
                    address,
                    tip: Some(tip),
                },
                NotFoundAs::Arm,
                "",
                |p| match p {
                    JobPayload::Balance(b) => Ok(b),
                    _ => Err(ReadError::unmapped("unexpected payload")),
                },
            )
            .await?
        {
            Taken::Ok(balance) => {
                return Ok(bt::BalanceResponse::Ok(bt::BalanceResponse_Ok {
                    tip: bt::HeaderId(tip),
                    balance,
                }));
            }
            Taken::Refused { code, reason } => {
                return Ok(unavail!(BalanceResponse, &code, &reason));
            }
            Taken::NotFound => {}
        }
        match self
            .serve_read(
                inv,
                WorkerClass::Short,
                JobRequest::KnownAddresses,
                NotFoundAs::Refused,
                "",
                |p| match p {
                    JobPayload::KnownAddresses(a) => map_known_addresses(a),
                    _ => Err(ReadError::unmapped("unexpected payload")),
                },
            )
            .await?
        {
            Taken::Ok(known) => match convert::wallet_miss(&known.addresses, &bt::Key(address)) {
                WalletMiss::Empty => Ok(bt::BalanceResponse::Ok(bt::BalanceResponse_Ok {
                    tip: bt::HeaderId(tip),
                    balance: 0,
                })),
                WalletMiss::Foreign => {
                    Ok(bt::BalanceResponse::NotFound(bt::BalanceResponse_NotFound {}))
                }
            },
            Taken::Refused { code, reason } => Ok(unavail!(BalanceResponse, &code, &reason)),
            Taken::NotFound => Ok(unavail!(
                BalanceResponse,
                CODE_LIBRARY_ERROR,
                "the library refused the call"
            )),
        }
    }

    async fn wallet_read_notes(
        self: &Rc<Self>,
        inv: &Invocation,
        address: [u8; 32],
        request_tip: Option<[u8; 32]>,
    ) -> Result<bt::WalletNotesResponse, Failure> {
        {
            let s = self.state.borrow();
            if s.stopped {
                return Ok(unavail!(
                    WalletNotesResponse,
                    CODE_NODE_STOPPED,
                    "the node has stopped"
                ));
            }
            if s.added_keys.contains(&address) {
                return Ok(unavail!(
                    WalletNotesResponse,
                    CODE_KEY_NOT_LOADED,
                    "the key was added since this start: the next start loads it"
                ));
            }
        }
        let tip = match request_tip {
            Some(t) => t,
            None => match self
                .run_job(inv, WorkerClass::Short, JobRequest::Cryptarchia)
                .await
            {
                Err(f) if f.code() == ErrorCode::NotReady => {
                    return Ok(unavail!(WalletNotesResponse, CODE_BUSY, "the module is busy"));
                }
                Err(f) => return Err(f),
                Ok(out) => match out.result {
                    Ok(JobPayload::Cryptarchia(c)) => c.tip,
                    Err(e) => {
                        let (c, r) = self.state.borrow_mut().refusal(&e);
                        return Ok(unavail!(WalletNotesResponse, &c, &r));
                    }
                    _ => {
                        return Ok(unavail!(
                            WalletNotesResponse,
                            CODE_LIBRARY_ERROR,
                            "the library refused the call"
                        ));
                    }
                },
            },
        };
        match self
            .serve_read(
                inv,
                WorkerClass::Short,
                JobRequest::WalletNotes {
                    address,
                    tip: Some(tip),
                },
                NotFoundAs::Arm,
                "",
                |p| match p {
                    JobPayload::WalletNotes(w) => map_wallet_notes(w),
                    _ => Err(ReadError::unmapped("unexpected payload")),
                },
            )
            .await?
        {
            Taken::Ok(v) => {
                if v.tip.0 != tip {
                    log("wallet_notes: the library read at another tip than it was given");
                }
                return Ok(bt::WalletNotesResponse::Ok(v));
            }
            Taken::Refused { code, reason } => {
                return Ok(unavail!(WalletNotesResponse, &code, &reason));
            }
            Taken::NotFound => {}
        }
        match self
            .serve_read(
                inv,
                WorkerClass::Short,
                JobRequest::KnownAddresses,
                NotFoundAs::Refused,
                "",
                |p| match p {
                    JobPayload::KnownAddresses(a) => map_known_addresses(a),
                    _ => Err(ReadError::unmapped("unexpected payload")),
                },
            )
            .await?
        {
            Taken::Ok(known) => match convert::wallet_miss(&known.addresses, &bt::Key(address)) {
                WalletMiss::Empty => Ok(bt::WalletNotesResponse::Ok(bt::WalletNotesResponse_Ok {
                    tip: bt::HeaderId(tip),
                    notes: Vec::new(),
                })),
                WalletMiss::Foreign => Ok(bt::WalletNotesResponse::NotFound(
                    bt::WalletNotesResponse_NotFound {},
                )),
            },
            Taken::Refused { code, reason } => Ok(unavail!(WalletNotesResponse, &code, &reason)),
            Taken::NotFound => Ok(unavail!(
                WalletNotesResponse,
                CODE_LIBRARY_ERROR,
                "the library refused the call"
            )),
        }
    }
}

fn parse_build_version() -> (String, String) {
    let (raw_ver, raw_commit) = node::get_build_version_info();
    let ver = clip(&raw_ver, 64);
    let ver = if ver.is_empty() {
        "unknown".into()
    } else {
        ver
    };
    let commit = clip(&raw_commit, 64);
    (ver, commit)
}

fn start_watchdog(poster: ::logos_sdk::executor::Poster, watch_ms: u64) -> WatchdogHandle {
    let stop = Arc::new((Mutex::new(false), Condvar::new()));
    let stop_bg = Arc::clone(&stop);
    let interval = Duration::from_millis(watch_ms.max(1));
    let join = thread::Builder::new()
        .name("lbm-watchdog".into())
        .spawn(move || {
            let (lock, cv) = &*stop_bg;
            let mut g = lock.lock().unwrap_or_else(|e| e.into_inner());
            loop {
                if *g {
                    break;
                }
                let (ng, _) = cv
                    .wait_timeout(g, interval)
                    .unwrap_or_else(|e| e.into_inner());
                g = ng;
                if *g {
                    break;
                }
                drop(g);
                if !poster.post(handle_watchdog_tick) {
                    break;
                }
                g = lock.lock().unwrap_or_else(|e| e.into_inner());
            }
        })
        .ok();
    WatchdogHandle { stop, join }
}

fn spend_digest<T: Encode>(name: &str, req: &T) -> [u8; 32] {
    spends::digest_of(name, req)
}

// --- ConfinedProvider implementation -------------------------------------------------

fn terms_unavailable(code: &str, reason: &str) -> pr::TransactionTermsResponse {
    let (code, reason) = public::read_refusal(code, reason);
    pr::TransactionTermsResponse::Unavailable(pr::TransactionTermsResponse_Unavailable {
        code,
        reason,
    })
}

impl ConfinedProvider for BlockchainModule {
    fn init(init: ConfinedModuleInit, config: cfg::Root) -> Result<Self, Failure> {
        // 0. [IMPL] I133: refuse if any library env var is present before calling the library.
        if let Some(named) = libenv::library_env_present() {
            return Err(Failure::module(libenv::library_env_refusal(named)));
        }
        // 1. Validate state_dir and configuration.
        let Some(sd_str) = init.state_dir.as_deref() else {
            return Err(Failure::module(
                "the blockchain module needs an absolute state directory",
            ));
        };
        let sd = PathBuf::from(sd_str);
        if !sd.is_absolute() {
            return Err(Failure::module(
                "the blockchain module needs an absolute state directory",
            ));
        }
        let send_limits =
            match userconfig::check(&config).and_then(|()| userconfig::send_limits(&config)) {
                Ok(limits) => limits,
                Err(why) => {
                    return Err(Failure::module(clip(
                        &format!("configuration: {why}"),
                        MAX_REASON,
                    )));
                }
            };
        let mut deployment_path: Option<String> = None;
        let mut pinned: Option<Vec<u8>> = None;
        if let cfg::Root_Deployment::Arm0(ref d) = config.deployment {
            let dep_str = d.file.0.as_str().to_owned();
            if !Path::new(&dep_str).is_file() {
                return Err(Failure::module(clip(
                    &format!("deployment.file is not a readable file: {dep_str}"),
                    MAX_REASON,
                )));
            }
            if let Some(expected_sha) = d.sha256 {
                let bytes = sys::read_bounded_regular(
                    Path::new(&dep_str),
                    deployment::MAX_DEPLOYMENT_BYTES,
                )
                .map_err(|e| {
                    Failure::module(clip(
                        &format!("deployment.file cannot be read: {e}"),
                        MAX_REASON,
                    ))
                })?;
                if let Err(e) = deployment::self_contained(&bytes) {
                    return Err(Failure::module(clip(
                        &format!(
                            "deployment.file must be self-contained when deployment.sha256 is set: {e}"
                        ),
                        MAX_REASON,
                    )));
                }
                if deployment::sha256(&bytes) != expected_sha {
                    return Err(Failure::module(
                        "deployment.file does not match deployment.sha256",
                    ));
                }
                pinned = Some(bytes);
            }
            deployment_path = Some(dep_str);
        }

        // 2. State directory layout & Engine singleton gate (G111).
        if let Err(e) = keystore::lay_out(&sd) {
            return Err(Failure::module(clip(&e, MAX_REASON)));
        }
        REPORT_OUTCOME.store(-1, Ordering::SeqCst);

        let poster_done = init.services.poster();
        let on_done: Arc<dyn Fn(u64) + Send + Sync> = Arc::new(move |id| {
            let _ = poster_done.post(move || handle_done(id));
        });
        let poster_event = init.services.poster();
        let on_event: Arc<dyn Fn(u64) + Send + Sync> = Arc::new(move |id| {
            let _ = poster_event.post(move || handle_event(id));
        });
        let engine = Engine::start(on_done, on_event, &sd).map_err(Failure::module)?;

        let config_path = keystore::user_config_path(&sd)
            .to_string_lossy()
            .into_owned();
        let prover_log = keystore::prover_log_path(&sd);

        let mut st = NodeState {
            services: init.services.clone(),
            engine: Arc::clone(&engine),
            state_dir: sd.clone(),
            config_path: config_path.clone(),
            deployment_path: None,
            deploy_answer: None,
            deploy_digest: String::new(),
            deploy_load: None,
            pending: HashMap::new(),
            unmapped_count: 0,
            watch_ms: WATCHDOG_INTERVAL_MS,
            watch_in_flight: false,
            watchdog: None,
            stopped: false,
            routes: None,
            report: None,
            version: "unknown".into(),
            commit: String::new(),
            peer_id: String::new(),
            resubscribes: 0,
            events_dropped: 0,
            events_published: 0,
            participations: 0,
            prior_dir: None,
            prover_log,
            log_bound: PROVER_LOG_BOUND,
            send_limits: send_limits.map(Arc::new),
            log_emptied: 0,
            log_refused: false,
            metrics_bound: MAX_METRICS,
            book: SpendBook::new(spends::spends_path(&sd), SPEND_KEEP_MS, spends::SPEND_CAP),
            spend_jobs: HashMap::new(),
            closing: false,
            starting: 0,
            write_job: None,
            write_again: false,
            write_then: Vec::new(),
            next_then: Vec::new(),
            writes_failed: 0,
            seen: Vec::new(),
            call_ms: BTreeMap::new(),
            key_job: None,
            key_run: None,
            key_turns: Vec::new(),
            added_keys: Vec::new(),
            #[cfg(feature = "test-hooks")]
            swap_deployment: String::new(),
            #[cfg(feature = "test-hooks")]
            fail_mining: false,
            #[cfg(feature = "test-hooks")]
            metrics_off: false,
            #[cfg(feature = "test-hooks")]
            spend_keep_ms: 0,
            #[cfg(feature = "test-hooks")]
            spend_cap_hook: 0,
            #[cfg(feature = "test-hooks")]
            deposit_stock: false,
        };

        #[cfg(feature = "test-hooks")]
        st.read_test_hooks();

        let init_fail = |st: &mut NodeState, msg: String| -> Failure {
            st.engine.destroy();
            st.leave_prover_dir();
            Failure::module(clip(&msg, MAX_REASON))
        };

        // Switch working directory to `<state_dir>/prover/` for rapidsnark's MyLogFile.log.
        let prior = std::env::current_dir().ok();
        let pdir = keystore::prover_dir(&sd);
        if let Err(e) = std::env::set_current_dir(&pdir) {
            return Err(init_fail(
                &mut st,
                format!("cannot work in {}: {e}", pdir.display()),
            ));
        }
        st.prior_dir = prior;
        st.bound_prover_log();

        // Load spend records before any spend can run.
        let mut keep = SPEND_KEEP_MS;
        #[cfg(feature = "test-hooks")]
        if st.spend_keep_ms > 0 {
            keep = st.spend_keep_ms;
        }
        match SpendBook::load(&sd, keep) {
            Ok((mut book, interrupted)) => {
                #[cfg(feature = "test-hooks")]
                if st.spend_cap_hook > 0 {
                    book.cap = st.spend_cap_hook;
                }
                if interrupted > 0 {
                    log(&format!(
                        "{interrupted} spend(s) were running when the last process ended: \
                         interrupted, their outcome unknown"
                    ));
                }
                st.book = book;
            }
            Err(e) => {
                return Err(init_fail(&mut st, format!("the spend records: {e}")));
            }
        }

        // 3. Keystore generation/load & config version discovery.
        let kg = match sys::make_keygen_dir(&sd) {
            Ok(d) => d,
            Err(e) => return Err(init_fail(&mut st, e)),
        };
        let existing = keystore::has_keystore(&sd);
        let kms_file = if existing {
            keystore::keystore_path(&sd).to_string_lossy().into_owned()
        } else {
            KEYSTORE_NAME.to_owned()
        };
        let gen_out = st.engine.run_sync(
            WorkerClass::Short,
            JobRequest::GenConfig {
                output: kg.join(GENERATED_CONFIG).to_string_lossy().into_owned(),
                kms_file,
            },
        );
        match gen_out {
            Some(JobOutcome { result: Ok(_), .. }) => {}
            Some(JobOutcome { result: Err(e), .. }) => {
                keystore::remove_keygen_dir(&kg);
                return Err(init_fail(
                    &mut st,
                    format!("the keystore cannot be used: {}", e.message),
                ));
            }
            None => {
                keystore::remove_keygen_dir(&kg);
                return Err(init_fail(
                    &mut st,
                    "the keystore cannot be used: worker busy".into(),
                ));
            }
        }
        if !existing {
            if let Err(e) = keystore::install_keystore(&kg, &sd) {
                keystore::remove_keygen_dir(&kg);
                return Err(init_fail(&mut st, e));
            }
        }
        let version = match keystore::config_version(&kg) {
            Ok(v) => {
                keystore::remove_keygen_dir(&kg);
                v
            }
            Err(e) => {
                keystore::remove_keygen_dir(&kg);
                return Err(init_fail(&mut st, e));
            }
        };

        // 4. Render & write private user configuration + pinned deployment copy.
        let mut rendered = userconfig::render(&config, sd_str, &version);
        #[cfg(feature = "test-hooks")]
        if st.metrics_off && !rendered.yaml.contains("open_metrics:") {
            rendered.yaml = rendered.yaml.replacen(
                "\ntracing:\n",
                "\ntracing:\n  metrics:\n    open_metrics:\n      enabled: false\n",
                1,
            );
        }
        if let Err(e) = sys::write_private(Path::new(&config_path), rendered.yaml.as_bytes()) {
            return Err(init_fail(&mut st, e));
        }
        let copy_path = keystore::deployment_copy_path(&sd);
        if let Some(ref bytes) = pinned {
            if let Err(e) = sys::write_private(&copy_path, bytes) {
                return Err(init_fail(&mut st, e));
            }
            #[cfg(feature = "test-hooks")]
            if !st.swap_deployment.is_empty() {
                if let Some(ref orig_dep) = deployment_path {
                    if let Err(e) = std::fs::copy(&st.swap_deployment, orig_dep) {
                        log(&format!("swap_deployment: {e}"));
                    }
                }
            }
            deployment_path = Some(copy_path.to_string_lossy().into_owned());
        } else {
            let _ = std::fs::remove_file(&copy_path);
        }
        if let Some(bp) = rendered.bootstrap_period {
            log(&format!(
                "cryptarchia.prolonged_bootstrap_period is {bp} s, in place of the library's default"
            ));
        }
        let (ver, commit) = parse_build_version();
        st.version = ver;
        st.commit = commit;
        st.deployment_path = deployment_path.clone();

        // 5. Start the inner node & read its peer id.
        match st.engine.run_sync(
            WorkerClass::Short,
            JobRequest::Start {
                config_path: config_path.clone(),
                deployment_path,
            },
        ) {
            Some(JobOutcome { result: Ok(_), .. }) => {}
            Some(JobOutcome { result: Err(e), .. }) => {
                return Err(init_fail(
                    &mut st,
                    format!("the node did not start: {}", e.message),
                ));
            }
            None => {
                return Err(init_fail(
                    &mut st,
                    "the node did not start: worker busy".into(),
                ));
            }
        }
        match st.engine.run_sync(
            WorkerClass::Short,
            JobRequest::PeerId {
                config_path: config_path.clone(),
            },
        ) {
            Some(JobOutcome {
                result: Ok(JobPayload::Text(pid)),
                ..
            }) => {
                st.peer_id = pid;
            }
            Some(JobOutcome { result: Err(e), .. }) => {
                return Err(init_fail(
                    &mut st,
                    format!("the node's peer id is unknown: {}", e.message),
                ));
            }
            _ => {
                return Err(init_fail(
                    &mut st,
                    "the node's peer id is unknown: worker busy".into(),
                ));
            }
        }

        // 6. Subscribe to processed blocks and LIB blocks.
        match st
            .engine
            .run_sync(WorkerClass::Short, JobRequest::SubscribeBlocks)
        {
            Some(JobOutcome { result: Ok(_), .. }) => {}
            Some(JobOutcome { result: Err(e), .. }) => {
                return Err(init_fail(
                    &mut st,
                    format!("the node's block stream did not open: {}", e.message),
                ));
            }
            None => {
                return Err(init_fail(
                    &mut st,
                    "the node's block stream did not open: worker busy".into(),
                ));
            }
        }
        match st
            .engine
            .run_sync(WorkerClass::Short, JobRequest::SubscribeLib)
        {
            Some(JobOutcome { result: Ok(_), .. }) => {}
            Some(JobOutcome { result: Err(e), .. }) => {
                return Err(init_fail(
                    &mut st,
                    format!("the node's LIB stream did not open: {}", e.message),
                ));
            }
            None => {
                return Err(init_fail(
                    &mut st,
                    "the node's LIB stream did not open: worker busy".into(),
                ));
            }
        }

        // 7. [G474] Start mining if configured.
        let want_mining = config
            .pow
            .as_ref()
            .and_then(|p| p.mining)
            .unwrap_or(false);
        if want_mining {
            let mined = st
                .engine
                .run_sync(WorkerClass::Short, JobRequest::PowStartMining);
            #[cfg(feature = "test-hooks")]
            let mined = if st.fail_mining && matches!(mined, Some(JobOutcome { result: Ok(_), .. }))
            {
                Some(JobOutcome {
                    result: Err(LibError::new(-1, "test hook: fail_start_mining")),
                    call_ms: 0.0,
                    panicked: false,
                })
            } else {
                mined
            };
            match mined {
                Some(JobOutcome { result: Ok(_), .. }) => {}
                Some(JobOutcome { result: Err(e), .. }) => {
                    return Err(init_fail(
                        &mut st,
                        format!("mining did not start: {}", e.message),
                    ));
                }
                None => {
                    return Err(init_fail(
                        &mut st,
                        "mining did not start: worker busy".into(),
                    ));
                }
            }
        }

        st.watchdog = Some(start_watchdog(init.services.poster(), st.watch_ms));

        let state = Rc::new(RefCell::new(st));
        CURRENT.with(|c| {
            *c.borrow_mut() = Some(Rc::clone(&state));
        });
        Ok(Self { state })
    }

    fn destroy(&self) {
        // 0. [IMPL] §4.3 (Fable S1): no new spend starts; queued spends are removed and
        // recorded `cancelled`; any running spend or key job finishes and its outcome is
        // persisted before the node shuts down.
        let (engine, queued_ids) = {
            let mut s = self.state.borrow_mut();
            s.closing = true;
            let ids: Vec<u64> = s.spend_jobs.keys().copied().collect();
            (Arc::clone(&s.engine), ids)
        };
        let mut spend_dirty = false;
        for id in queued_ids {
            if self.state.borrow_mut().cancel_queued_spend(id, false) {
                spend_dirty = true;
            }
        }
        // Drain any remaining running spend jobs synchronously.
        loop {
            let next = {
                let mut s = self.state.borrow_mut();
                let first_id = s.spend_jobs.keys().next().copied();
                first_id.and_then(|id| s.spend_jobs.remove(&id).map(|job| (id, job)))
            };
            let Some((id, job)) = next else {
                break;
            };
            let outcome = engine.wait_and_take(id);
            let mut s = self.state.borrow_mut();
            s.finish_spend_outcome(&job, outcome, false);
            spend_dirty = true;
        }
        // Drain any running key job synchronously so no keystore rename is interrupted.
        let active_key = {
            let mut s = self.state.borrow_mut();
            s.key_job.take().map(|id| (id, s.key_run.take()))
        };
        if let Some((id, job_rc)) = active_key {
            let outcome = engine.wait_and_take(id);
            self.state.borrow_mut().finish_key_outcome(job_rc, outcome);
        }
        // Wait for any in-flight store write, and flush synchronously if dirty.
        let active_write = self.state.borrow_mut().write_job.take();
        if let Some(wid) = active_write {
            let out = engine.wait_and_take(wid);
            let mut s = self.state.borrow_mut();
            let w = match out {
                Some(o) => {
                    s.book.note_write(o.call_ms);
                    match o.result {
                        Ok(_) => Ok(()),
                        Err(e) => Err(e.message),
                    }
                }
                None => Err("the write's result is gone".into()),
            };
            s.note_written(&w);
            let waiters = std::mem::take(&mut s.write_then);
            drop(s);
            for slot in waiters {
                slot.complete(w.clone());
            }
        }
        {
            let mut s = self.state.borrow_mut();
            if s.write_again || spend_dirty {
                s.write_again = false;
                let w = s.book.save();
                s.note_written(&w);
                let waiters = std::mem::take(&mut s.next_then);
                drop(s);
                for slot in waiters {
                    slot.complete(w.clone());
                }
            }
        }
        #[cfg(feature = "test-hooks")]
        self.state.borrow().write_spend_report();

        // 1. Stop & join watchdog thread.
        let wd = self.state.borrow_mut().watchdog.take();
        if let Some(mut h) = wd {
            {
                let (lock, cv) = &*h.stop;
                let mut g = lock.lock().unwrap_or_else(|e| e.into_inner());
                *g = true;
                cv.notify_all();
            }
            if let Some(j) = h.join.take() {
                let _ = j.join();
            }
        }

        // Close RouteSet (`report_failure` call) before the binding goes away.
        let routes = self.state.borrow_mut().routes.take();
        if let Some(rs) = routes {
            rs.close();
        }

        // 2-6. Destroy engine (marks closed, cancels queued, waits for running, shuts down node, joins workers).
        let report = engine.destroy();
        log(&format!(
            "destroy: abandoned={} wait_ms={:.3} shutdown_ms={:.3} total_ms={:.3}",
            report.abandoned, report.wait_ms, report.shutdown_ms, report.total_ms
        ));
        if report.shutdown_code != STATUS_OK && report.shutdown_code != STATUS_NODE_STOPPED {
            log(&format!("shutdown_node: {}", report.shutdown_message));
        }

        #[cfg(feature = "test-hooks")]
        self.state.borrow().write_module_report();

        {
            let mut s = self.state.borrow_mut();
            s.pending.clear();
            s.leave_prover_dir();
        }
        CURRENT.with(|c| {
            *c.borrow_mut() = None;
        });
    }

    fn cryptarchia_info(
        self: Rc<Self>,
        inv: Invocation,
        _request: bt::CryptarchiaInfoRequest,
    ) -> Pin<Box<dyn Future<Output = Result<bt::CryptarchiaInfoResponse, Failure>> + 'static>> {
        ensure_current(&self);
        Box::pin(async move {
            if self.state.borrow().stopped {
                return Ok(unavail!(
                    CryptarchiaInfoResponse,
                    CODE_NODE_STOPPED,
                    "the node has stopped"
                ));
            }
            let out = match self
                .run_job(&inv, WorkerClass::Short, JobRequest::Cryptarchia)
                .await
            {
                Ok(o) => o,
                Err(f) if f.code() == ErrorCode::NotReady => {
                    return Ok(unavail!(
                        CryptarchiaInfoResponse,
                        CODE_BUSY,
                        "the module is busy"
                    ));
                }
                Err(f) => return Err(f),
            };
            match out.result {
                Err(e) => {
                    let (c, r) = self.state.borrow_mut().refusal(&e);
                    Ok(unavail!(CryptarchiaInfoResponse, &c, &r))
                }
                Ok(JobPayload::Cryptarchia(c)) => {
                    let mode = match c.mode {
                        0 => bt::CryptarchiaInfoResponse_Ok_Mode::Bootstrapping,
                        1 => bt::CryptarchiaInfoResponse_Ok_Mode::Online,
                        _ => bt::CryptarchiaInfoResponse_Ok_Mode::Other,
                    };
                    Ok(bt::CryptarchiaInfoResponse::Ok(
                        bt::CryptarchiaInfoResponse_Ok {
                            mode,
                            tip: bt::HeaderId(c.tip),
                            lib: bt::HeaderId(c.lib),
                            slot: c.slot,
                            height: c.height,
                        },
                    ))
                }
                Ok(_) => Ok(unavail!(
                    CryptarchiaInfoResponse,
                    CODE_LIBRARY_ERROR,
                    "the library refused the call"
                )),
            }
        })
    }

    fn network_info(
        self: Rc<Self>,
        inv: Invocation,
        _request: bt::NetworkInfoRequest,
    ) -> Pin<Box<dyn Future<Output = Result<bt::NetworkInfoResponse, Failure>> + 'static>> {
        ensure_current(&self);
        Box::pin(async move {
            if self.state.borrow().stopped {
                return Ok(unavail!(
                    NetworkInfoResponse,
                    CODE_NODE_STOPPED,
                    "the node has stopped"
                ));
            }
            let out = match self
                .run_job(&inv, WorkerClass::Short, JobRequest::Network)
                .await
            {
                Ok(o) => o,
                Err(f) if f.code() == ErrorCode::NotReady => {
                    return Ok(unavail!(
                        NetworkInfoResponse,
                        CODE_BUSY,
                        "the module is busy"
                    ));
                }
                Err(f) => return Err(f),
            };
            match out.result {
                Err(e) => {
                    let (c, r) = self.state.borrow_mut().refusal(&e);
                    Ok(unavail!(NetworkInfoResponse, &c, &r))
                }
                Ok(JobPayload::Network(n)) => {
                    Ok(bt::NetworkInfoResponse::Ok(bt::NetworkInfoResponse_Ok {
                        peers: saturated_u32(n.peers),
                        connections: n.connections,
                        pending_connections: n.pending_connections,
                        discovered_peers: saturated_u32(n.discovered_peers),
                    }))
                }
                Ok(_) => Ok(unavail!(
                    NetworkInfoResponse,
                    CODE_LIBRARY_ERROR,
                    "the library refused the call"
                )),
            }
        })
    }

    fn node_info(
        self: Rc<Self>,
        inv: Invocation,
        _request: bt::NodeInfoRequest,
    ) -> Pin<Box<dyn Future<Output = Result<bt::NodeInfoResponse, Failure>> + 'static>> {
        ensure_current(&self);
        Box::pin(async move {
            if self.state.borrow().stopped {
                return Ok(unavail!(
                    NodeInfoResponse,
                    CODE_NODE_STOPPED,
                    "the node has stopped"
                ));
            }
            let out = match self
                .run_job(&inv, WorkerClass::Short, JobRequest::NodeInfo)
                .await
            {
                Ok(o) => o,
                Err(f) if f.code() == ErrorCode::NotReady => {
                    return Ok(unavail!(NodeInfoResponse, CODE_BUSY, "the module is busy"));
                }
                Err(f) => return Err(f),
            };
            match out.result {
                Err(e) => {
                    let (c, r) = self.state.borrow_mut().refusal(&e);
                    Ok(unavail!(NodeInfoResponse, &c, &r))
                }
                Ok(JobPayload::NodeInfo { chain_id }) => {
                    if chain_id.is_empty() {
                        return Ok(unavail!(
                            NodeInfoResponse,
                            CODE_LIBRARY_ERROR,
                            "the node names no chain"
                        ));
                    }
                    let (ver, commit, peer_id) = {
                        let s = self.state.borrow();
                        (s.version.clone(), s.commit.clone(), s.peer_id.clone())
                    };
                    let Ok(cid) = BoundedText::<1, 256>::new(chain_id) else {
                        return Ok(unavail!(
                            NodeInfoResponse,
                            CODE_UNMAPPED,
                            "the node answered what the module cannot represent"
                        ));
                    };
                    let Ok(v) = BoundedText::<1, 64>::new(ver) else {
                        return Ok(unavail!(
                            NodeInfoResponse,
                            CODE_UNMAPPED,
                            "the node answered what the module cannot represent"
                        ));
                    };
                    let Ok(cm) = BoundedText::<0, 64>::new(commit) else {
                        return Ok(unavail!(
                            NodeInfoResponse,
                            CODE_UNMAPPED,
                            "the node answered what the module cannot represent"
                        ));
                    };
                    let Ok(pid) = BoundedText::<1, 128>::new(peer_id) else {
                        return Ok(unavail!(
                            NodeInfoResponse,
                            CODE_UNMAPPED,
                            "the node answered what the module cannot represent"
                        ));
                    };
                    Ok(bt::NodeInfoResponse::Ok(bt::NodeInfoResponse_Ok {
                        version: v,
                        commit: cm,
                        chain_id: cid,
                        peer_id: pid,
                    }))
                }
                Ok(_) => Ok(unavail!(
                    NodeInfoResponse,
                    CODE_LIBRARY_ERROR,
                    "the library refused the call"
                )),
            }
        })
    }

    fn fork_digest(
        self: Rc<Self>,
        inv: Invocation,
        _request: bt::ForkDigestRequest,
    ) -> Pin<Box<dyn Future<Output = Result<bt::ForkDigestResponse, Failure>> + 'static>> {
        ensure_current(&self);
        Box::pin(async move {
            match self
                .serve_read(
                    &inv,
                    WorkerClass::Short,
                    JobRequest::ForkDigest,
                    NotFoundAs::Refused,
                    "",
                    |p| match p {
                        JobPayload::ForkDigest(bytes) => Ok(bt::ForkDigestResponse_Ok {
                            fork_digest: bytes,
                        }),
                        _ => Err(ReadError::unmapped("unexpected payload")),
                    },
                )
                .await?
            {
                Taken::Ok(v) => Ok(bt::ForkDigestResponse::Ok(v)),
                Taken::Refused { code, reason } => Ok(unavail!(ForkDigestResponse, &code, &reason)),
                Taken::NotFound => Ok(unavail!(
                    ForkDigestResponse,
                    CODE_LIBRARY_ERROR,
                    "the library refused the call"
                )),
            }
        })
    }

    fn time_info(
        self: Rc<Self>,
        inv: Invocation,
        _request: bt::TimeInfoRequest,
    ) -> Pin<Box<dyn Future<Output = Result<bt::TimeInfoResponse, Failure>> + 'static>> {
        ensure_current(&self);
        Box::pin(async move {
            match self
                .serve_read(
                    &inv,
                    WorkerClass::Short,
                    JobRequest::TimeInfo,
                    NotFoundAs::Refused,
                    "",
                    |p| match p {
                        JobPayload::TimeInfo(t) => map_time_info(t),
                        _ => Err(ReadError::unmapped("unexpected payload")),
                    },
                )
                .await?
            {
                Taken::Ok(v) => Ok(bt::TimeInfoResponse::Ok(v)),
                Taken::Refused { code, reason } => Ok(unavail!(TimeInfoResponse, &code, &reason)),
                Taken::NotFound => Ok(unavail!(
                    TimeInfoResponse,
                    CODE_LIBRARY_ERROR,
                    "the library refused the call"
                )),
            }
        })
    }

    fn deployment_info(
        self: Rc<Self>,
        inv: Invocation,
        _request: bt::DeploymentInfoRequest,
    ) -> Pin<Box<dyn Future<Output = Result<bt::DeploymentInfoResponse, Failure>> + 'static>> {
        ensure_current(&self);
        Box::pin(async move {
            loop {
                let load = self.state.borrow().deploy_load.clone();
                let Some(barrier) = load else {
                    break;
                };
                if !BarrierOrCancel::new(barrier, inv.clone()).await {
                    return Err(Failure::new(ErrorCode::Cancelled, "cancelled"));
                }
            }
            {
                let s = self.state.borrow();
                if s.stopped {
                    if let Some(ref ans) = s.deploy_answer {
                        return Ok(ans.clone());
                    }
                    return Ok(unavail!(
                        DeploymentInfoResponse,
                        CODE_NODE_STOPPED,
                        "the node has stopped"
                    ));
                }
            }
            let digest_res = self
                .serve_read(
                    &inv,
                    WorkerClass::Short,
                    JobRequest::ForkDigest,
                    NotFoundAs::Refused,
                    "",
                    |p| match p {
                        JobPayload::ForkDigest(bytes) => Ok(bt::ForkDigestResponse_Ok {
                            fork_digest: bytes,
                        }),
                        _ => Err(ReadError::unmapped("unexpected payload")),
                    },
                )
                .await?;
            let digest = match digest_res {
                Taken::Ok(ok) => convert::digest_hex(&ok.fork_digest),
                Taken::Refused { code, reason } => {
                    let s = self.state.borrow();
                    if s.stopped {
                        if let Some(ref ans) = s.deploy_answer {
                            return Ok(ans.clone());
                        }
                    }
                    return Ok(unavail!(DeploymentInfoResponse, &code, &reason));
                }
                Taken::NotFound => {
                    return Ok(unavail!(
                        DeploymentInfoResponse,
                        CODE_LIBRARY_ERROR,
                        "the library refused the call"
                    ));
                }
            };
            {
                let s = self.state.borrow();
                if let Some(ref ans) = s.deploy_answer {
                    if s.deploy_digest == digest {
                        return Ok(ans.clone());
                    }
                }
            }
            let (barrier, config_path, deployment_path) = {
                let mut s = self.state.borrow_mut();
                let b = Barrier::new();
                s.deploy_load = Some(b.clone());
                (b, s.config_path.clone(), s.deployment_path.clone())
            };
            let res = self
                .serve_read(
                    &inv,
                    WorkerClass::Short,
                    JobRequest::DeploymentInfo {
                        config_path,
                        deployment_path,
                    },
                    NotFoundAs::Refused,
                    "",
                    |p| match p {
                        JobPayload::DeploymentInfo(d) => map_deployment_info(d),
                        _ => Err(ReadError::unmapped("unexpected payload")),
                    },
                )
                .await;
            let out = match res {
                Ok(Taken::Ok(v)) => {
                    let resp = bt::DeploymentInfoResponse::Ok(v.clone());
                    let mut s = self.state.borrow_mut();
                    if convert::names_carry(&v.protocol_names, &digest) {
                        s.deploy_answer = Some(resp.clone());
                        s.deploy_digest = digest;
                    } else {
                        log(
                            "deployment_info: the protocol names do not carry the fork digest the \
                             node reported; the answer is not kept",
                        );
                    }
                    s.deploy_load = None;
                    drop(s);
                    barrier.complete();
                    Ok(resp)
                }
                Ok(Taken::Refused { code, reason }) => {
                    self.state.borrow_mut().deploy_load = None;
                    barrier.complete();
                    Ok(unavail!(DeploymentInfoResponse, &code, &reason))
                }
                Ok(Taken::NotFound) => {
                    self.state.borrow_mut().deploy_load = None;
                    barrier.complete();
                    Ok(unavail!(
                        DeploymentInfoResponse,
                        CODE_LIBRARY_ERROR,
                        "the library refused the call"
                    ))
                }
                Err(f) => {
                    self.state.borrow_mut().deploy_load = None;
                    barrier.complete();
                    Err(f)
                }
            };
            out
        })
    }

    fn collect_metrics(
        self: Rc<Self>,
        _inv: Invocation,
        _request: mt::CollectMetricsRequest,
    ) -> Pin<Box<dyn Future<Output = Result<mt::CollectMetricsResponse, Failure>> + 'static>> {
        ensure_current(&self);
        Box::pin(async move {
            Ok(mt::CollectMetricsResponse::MapFailure(
                mt::CollectMetricsResponse_MapFailure {
                    failure: mt::Failure {
                        code: mt::Failure_Code::Unavailable,
                        detail: BoundedText::<1, 256>::new("use collect_open_metrics_text").ok(),
                    },
                },
            ))
        })
    }

    fn collect_open_metrics_text(
        self: Rc<Self>,
        inv: Invocation,
        _request: mt::CollectOpenMetricsTextRequest,
    ) -> Pin<
        Box<dyn Future<Output = Result<mt::CollectOpenMetricsTextResponse, Failure>> + 'static>,
    > {
        ensure_current(&self);
        Box::pin(async move {
            let max_big = self.state.borrow().metrics_bound.min(MAX_METRICS);
            let fail = |code: mt::Failure_Code, detail: &str| {
                let clipped = clip(detail, 256);
                mt::CollectOpenMetricsTextResponse::MapFailure(
                    mt::CollectOpenMetricsTextResponse_MapFailure {
                        failure: mt::Failure {
                            code,
                            detail: if clipped.is_empty() {
                                None
                            } else {
                                BoundedText::<1, 256>::new(clipped).ok()
                            },
                        },
                    },
                )
            };
            match self
                .serve_read(
                    &inv,
                    WorkerClass::Short,
                    JobRequest::OpenMetrics { max_big },
                    NotFoundAs::MetricsOff,
                    "",
                    |p| match p {
                        JobPayload::Text(t) => Ok(t),
                        _ => Err(ReadError::unmapped("unexpected payload")),
                    },
                )
                .await?
            {
                Taken::Ok(t) => match BoundedText::<0, 1048576>::new(t) {
                    Ok(text) => Ok(mt::CollectOpenMetricsTextResponse::MapText(
                        mt::CollectOpenMetricsTextResponse_MapText { text },
                    )),
                    Err(_) => Ok(fail(
                        mt::Failure_Code::TooLarge,
                        "openmetrics payload exceeds 1 MiB",
                    )),
                },
                Taken::Refused { code, reason } => {
                    let mapped = match code.as_str() {
                        CODE_METRICS_OFF => mt::Failure_Code::MetricsOff,
                        CODE_TOO_LARGE => mt::Failure_Code::TooLarge,
                        CODE_NODE_STOPPED | CODE_BUSY => mt::Failure_Code::Unavailable,
                        _ => mt::Failure_Code::Failed,
                    };
                    Ok(fail(mapped, &reason))
                }
                Taken::NotFound => Ok(fail(
                    mt::Failure_Code::Failed,
                    "the library refused the call",
                )),
            }
        })
    }

    fn open_metrics(
        self: Rc<Self>,
        inv: Invocation,
        _request: bt::OpenMetricsRequest,
    ) -> Pin<Box<dyn Future<Output = Result<bt::OpenMetricsResponse, Failure>> + 'static>> {
        ensure_current(&self);
        Box::pin(async move {
            let max_big = self.state.borrow().metrics_bound;
            match self
                .serve_read(
                    &inv,
                    WorkerClass::Short,
                    JobRequest::OpenMetrics { max_big },
                    NotFoundAs::MetricsOff,
                    "",
                    |p| match p {
                        JobPayload::Text(t) => convert::open_metrics_of(t),
                        _ => Err(ReadError::unmapped("unexpected payload")),
                    },
                )
                .await?
            {
                Taken::Ok(v) => Ok(bt::OpenMetricsResponse::Ok(v)),
                Taken::Refused { code, reason } => {
                    Ok(unavail!(OpenMetricsResponse, &code, &reason))
                }
                Taken::NotFound => Ok(unavail!(
                    OpenMetricsResponse,
                    CODE_LIBRARY_ERROR,
                    "the library refused the call"
                )),
            }
        })
    }

    fn known_addresses(
        self: Rc<Self>,
        inv: Invocation,
        _request: bt::KnownAddressesRequest,
    ) -> Pin<Box<dyn Future<Output = Result<bt::KnownAddressesResponse, Failure>> + 'static>> {
        ensure_current(&self);
        Box::pin(async move {
            match self
                .serve_read(
                    &inv,
                    WorkerClass::Short,
                    JobRequest::KnownAddresses,
                    NotFoundAs::Refused,
                    "",
                    |p| match p {
                        JobPayload::KnownAddresses(a) => map_known_addresses(a),
                        _ => Err(ReadError::unmapped("unexpected payload")),
                    },
                )
                .await?
            {
                Taken::Ok(v) => Ok(bt::KnownAddressesResponse::Ok(v)),
                Taken::Refused { code, reason } => {
                    Ok(unavail!(KnownAddressesResponse, &code, &reason))
                }
                Taken::NotFound => Ok(unavail!(
                    KnownAddressesResponse,
                    CODE_LIBRARY_ERROR,
                    "the library refused the call"
                )),
            }
        })
    }

    fn balance(
        self: Rc<Self>,
        inv: Invocation,
        request: bt::BalanceRequest,
    ) -> Pin<Box<dyn Future<Output = Result<bt::BalanceResponse, Failure>> + 'static>> {
        ensure_current(&self);
        Box::pin(async move {
            self.wallet_read_balance(&inv, request.address.0, request.tip.map(|h| h.0))
                .await
        })
    }

    fn wallet_notes(
        self: Rc<Self>,
        inv: Invocation,
        request: bt::WalletNotesRequest,
    ) -> Pin<Box<dyn Future<Output = Result<bt::WalletNotesResponse, Failure>> + 'static>> {
        ensure_current(&self);
        Box::pin(async move {
            self.wallet_read_notes(&inv, request.address.0, request.tip.map(|h| h.0))
                .await
        })
    }

    fn leader_aged_notes(
        self: Rc<Self>,
        inv: Invocation,
        request: bt::LeaderAgedNotesRequest,
    ) -> Pin<Box<dyn Future<Output = Result<bt::LeaderAgedNotesResponse, Failure>> + 'static>> {
        ensure_current(&self);
        Box::pin(async move {
            match self
                .serve_read(
                    &inv,
                    WorkerClass::Short,
                    JobRequest::LeaderAgedNotes {
                        tip: request.tip.map(|h| h.0),
                    },
                    NotFoundAs::Refused,
                    "",
                    |p| match p {
                        JobPayload::LeaderAgedNotes(l) => map_leader_aged_notes(l),
                        _ => Err(ReadError::unmapped("unexpected payload")),
                    },
                )
                .await?
            {
                Taken::Ok(v) => Ok(bt::LeaderAgedNotesResponse::Ok(v)),
                Taken::Refused { code, reason } => {
                    Ok(unavail!(LeaderAgedNotesResponse, &code, &reason))
                }
                Taken::NotFound => Ok(unavail!(
                    LeaderAgedNotesResponse,
                    CODE_LIBRARY_ERROR,
                    "the library refused the call"
                )),
            }
        })
    }

    fn claimable_vouchers(
        self: Rc<Self>,
        inv: Invocation,
        request: bt::ClaimableVouchersRequest,
    ) -> Pin<Box<dyn Future<Output = Result<bt::ClaimableVouchersResponse, Failure>> + 'static>> {
        ensure_current(&self);
        Box::pin(async move {
            match self
                .serve_read(
                    &inv,
                    WorkerClass::Short,
                    JobRequest::ClaimableVouchers {
                        tip: request.tip.map(|h| h.0),
                    },
                    NotFoundAs::Refused,
                    "",
                    |p| match p {
                        JobPayload::ClaimableVouchers(v) => map_claimable_vouchers(v),
                        _ => Err(ReadError::unmapped("unexpected payload")),
                    },
                )
                .await?
            {
                Taken::Ok(v) => Ok(bt::ClaimableVouchersResponse::Ok(v)),
                Taken::Refused { code, reason } => {
                    Ok(unavail!(ClaimableVouchersResponse, &code, &reason))
                }
                Taken::NotFound => Ok(unavail!(
                    ClaimableVouchersResponse,
                    CODE_LIBRARY_ERROR,
                    "the library refused the call"
                )),
            }
        })
    }

    fn pow_start_mining(
        self: Rc<Self>,
        inv: Invocation,
        _request: bt::PowStartMiningRequest,
    ) -> Pin<Box<dyn Future<Output = Result<bt::PowStartMiningResponse, Failure>> + 'static>> {
        ensure_current(&self);
        Box::pin(async move {
            match self
                .serve_read(
                    &inv,
                    WorkerClass::Short,
                    JobRequest::PowStartMining,
                    NotFoundAs::Refused,
                    "",
                    |p| match p {
                        JobPayload::Unit => Ok(bt::PowStartMiningResponse_Ok {}),
                        _ => Err(ReadError::unmapped("unexpected payload")),
                    },
                )
                .await?
            {
                Taken::Ok(v) => Ok(bt::PowStartMiningResponse::Ok(v)),
                Taken::Refused { code, reason } => {
                    Ok(unavail!(PowStartMiningResponse, &code, &reason))
                }
                Taken::NotFound => Ok(unavail!(
                    PowStartMiningResponse,
                    CODE_LIBRARY_ERROR,
                    "the library refused the call"
                )),
            }
        })
    }

    fn pow_stop_mining(
        self: Rc<Self>,
        inv: Invocation,
        _request: bt::PowStopMiningRequest,
    ) -> Pin<Box<dyn Future<Output = Result<bt::PowStopMiningResponse, Failure>> + 'static>> {
        ensure_current(&self);
        Box::pin(async move {
            match self
                .serve_read(
                    &inv,
                    WorkerClass::Short,
                    JobRequest::PowStopMining,
                    NotFoundAs::Refused,
                    "",
                    |p| match p {
                        JobPayload::Unit => Ok(bt::PowStopMiningResponse_Ok {}),
                        _ => Err(ReadError::unmapped("unexpected payload")),
                    },
                )
                .await?
            {
                Taken::Ok(v) => Ok(bt::PowStopMiningResponse::Ok(v)),
                Taken::Refused { code, reason } => {
                    Ok(unavail!(PowStopMiningResponse, &code, &reason))
                }
                Taken::NotFound => Ok(unavail!(
                    PowStopMiningResponse,
                    CODE_LIBRARY_ERROR,
                    "the library refused the call"
                )),
            }
        })
    }

    fn pow_status(
        self: Rc<Self>,
        inv: Invocation,
        _request: bt::PowStatusRequest,
    ) -> Pin<Box<dyn Future<Output = Result<bt::PowStatusResponse, Failure>> + 'static>> {
        ensure_current(&self);
        Box::pin(async move {
            match self
                .serve_read(
                    &inv,
                    WorkerClass::Short,
                    JobRequest::PowStatus,
                    NotFoundAs::Refused,
                    "",
                    |p| match p {
                        JobPayload::PowStatus(ps) => map_pow_status(ps),
                        _ => Err(ReadError::unmapped("unexpected payload")),
                    },
                )
                .await?
            {
                Taken::Ok(v) => Ok(bt::PowStatusResponse::Ok(v)),
                Taken::Refused { code, reason } => Ok(unavail!(PowStatusResponse, &code, &reason)),
                Taken::NotFound => Ok(unavail!(
                    PowStatusResponse,
                    CODE_LIBRARY_ERROR,
                    "the library refused the call"
                )),
            }
        })
    }

    fn pow_claimable_rewards(
        self: Rc<Self>,
        inv: Invocation,
        _request: bt::PowClaimableRewardsRequest,
    ) -> Pin<Box<dyn Future<Output = Result<bt::PowClaimableRewardsResponse, Failure>> + 'static>>
    {
        ensure_current(&self);
        Box::pin(async move {
            match self
                .serve_read(
                    &inv,
                    WorkerClass::Short,
                    JobRequest::PowRewards,
                    NotFoundAs::Refused,
                    "",
                    |p| match p {
                        JobPayload::PowRewards(pr) => map_pow_rewards(pr),
                        _ => Err(ReadError::unmapped("unexpected payload")),
                    },
                )
                .await?
            {
                Taken::Ok(v) => Ok(bt::PowClaimableRewardsResponse::Ok(v)),
                Taken::Refused { code, reason } => {
                    Ok(unavail!(PowClaimableRewardsResponse, &code, &reason))
                }
                Taken::NotFound => Ok(unavail!(
                    PowClaimableRewardsResponse,
                    CODE_LIBRARY_ERROR,
                    "the library refused the call"
                )),
            }
        })
    }

    fn blend_requirements(
        self: Rc<Self>,
        inv: Invocation,
        _request: bt::BlendRequirementsRequest,
    ) -> Pin<Box<dyn Future<Output = Result<bt::BlendRequirementsResponse, Failure>> + 'static>> {
        ensure_current(&self);
        Box::pin(async move {
            match self
                .serve_read(
                    &inv,
                    WorkerClass::Short,
                    JobRequest::BlendRequirements,
                    NotFoundAs::Refused,
                    "",
                    |p| match p {
                        JobPayload::BlendRequirements(b) => map_blend_requirements(b),
                        _ => Err(ReadError::unmapped("unexpected payload")),
                    },
                )
                .await?
            {
                Taken::Ok(v) => Ok(bt::BlendRequirementsResponse::Ok(v)),
                Taken::Refused { code, reason } => {
                    Ok(unavail!(BlendRequirementsResponse, &code, &reason))
                }
                Taken::NotFound => Ok(unavail!(
                    BlendRequirementsResponse,
                    CODE_LIBRARY_ERROR,
                    "the library refused the call"
                )),
            }
        })
    }

    fn blend_rewards(
        self: Rc<Self>,
        inv: Invocation,
        _request: bt::BlendRewardsRequest,
    ) -> Pin<Box<dyn Future<Output = Result<bt::BlendRewardsResponse, Failure>> + 'static>> {
        ensure_current(&self);
        Box::pin(async move {
            match self
                .serve_read(
                    &inv,
                    WorkerClass::Short,
                    JobRequest::BlendRewards,
                    NotFoundAs::NotDeclared,
                    "",
                    |p| match p {
                        JobPayload::BlendRewards(b) => map_blend_rewards(b),
                        _ => Err(ReadError::unmapped("unexpected payload")),
                    },
                )
                .await?
            {
                Taken::Ok(v) => Ok(bt::BlendRewardsResponse::Ok(v)),
                Taken::Refused { code, reason } => {
                    Ok(unavail!(BlendRewardsResponse, &code, &reason))
                }
                Taken::NotFound => Ok(unavail!(
                    BlendRewardsResponse,
                    CODE_LIBRARY_ERROR,
                    "the library refused the call"
                )),
            }
        })
    }

    fn blend_status(
        self: Rc<Self>,
        inv: Invocation,
        _request: bt::BlendStatusRequest,
    ) -> Pin<Box<dyn Future<Output = Result<bt::BlendStatusResponse, Failure>> + 'static>> {
        ensure_current(&self);
        Box::pin(async move {
            match self
                .serve_read(
                    &inv,
                    WorkerClass::Short,
                    JobRequest::BlendStatus,
                    NotFoundAs::Refused,
                    "",
                    |p| match p {
                        JobPayload::BlendStatus(b) => map_blend_status(b),
                        _ => Err(ReadError::unmapped("unexpected payload")),
                    },
                )
                .await?
            {
                Taken::Ok(v) => Ok(bt::BlendStatusResponse::Ok(v)),
                Taken::Refused { code, reason } => {
                    Ok(unavail!(BlendStatusResponse, &code, &reason))
                }
                Taken::NotFound => Ok(unavail!(
                    BlendStatusResponse,
                    CODE_LIBRARY_ERROR,
                    "the library refused the call"
                )),
            }
        })
    }

    fn block(
        self: Rc<Self>,
        inv: Invocation,
        request: bt::BlockRequest,
    ) -> Pin<Box<dyn Future<Output = Result<bt::BlockResponse, Failure>> + 'static>> {
        ensure_current(&self);
        Box::pin(async move {
            match self
                .serve_read(
                    &inv,
                    WorkerClass::Short,
                    JobRequest::Block {
                        header_id: request.header_id.0,
                    },
                    NotFoundAs::Arm,
                    "",
                    |p| match p {
                        JobPayload::Block(b) => convert::block_of(&b),
                        _ => Err(ReadError::unmapped("unexpected payload")),
                    },
                )
                .await?
            {
                Taken::Ok(v) => Ok(bt::BlockResponse::Ok(v)),
                Taken::NotFound => Ok(bt::BlockResponse::NotFound(bt::BlockResponse_NotFound {})),
                Taken::Refused { code, reason } => Ok(unavail!(BlockResponse, &code, &reason)),
            }
        })
    }

    fn transaction(
        self: Rc<Self>,
        inv: Invocation,
        request: bt::TransactionRequest,
    ) -> Pin<Box<dyn Future<Output = Result<bt::TransactionResponse, Failure>> + 'static>> {
        ensure_current(&self);
        Box::pin(async move {
            match self
                .serve_read(
                    &inv,
                    WorkerClass::Short,
                    JobRequest::Transaction {
                        tx_hash: request.hash.0,
                    },
                    NotFoundAs::Arm,
                    "",
                    |p| match p {
                        JobPayload::Transaction(t) => convert::transaction_of(&t),
                        _ => Err(ReadError::unmapped("unexpected payload")),
                    },
                )
                .await?
            {
                Taken::Ok(v) => Ok(bt::TransactionResponse::Ok(v)),
                Taken::NotFound => Ok(bt::TransactionResponse::NotFound(
                    bt::TransactionResponse_NotFound {},
                )),
                Taken::Refused { code, reason } => {
                    Ok(unavail!(TransactionResponse, &code, &reason))
                }
            }
        })
    }

    fn block_events(
        self: Rc<Self>,
        inv: Invocation,
        request: bt::BlockEventsRequest,
    ) -> Pin<Box<dyn Future<Output = Result<bt::BlockEventsResponse, Failure>> + 'static>> {
        ensure_current(&self);
        Box::pin(async move {
            match self
                .serve_read(
                    &inv,
                    WorkerClass::Short,
                    JobRequest::BlockEvents {
                        header_id: request.header_id.0,
                    },
                    NotFoundAs::Arm,
                    "",
                    |p| match p {
                        JobPayload::BlockEvents(e) => convert::block_events_of(&e),
                        _ => Err(ReadError::unmapped("unexpected payload")),
                    },
                )
                .await?
            {
                Taken::Ok(v) => Ok(bt::BlockEventsResponse::Ok(v)),
                Taken::NotFound => Ok(bt::BlockEventsResponse::NotFound(
                    bt::BlockEventsResponse_NotFound {},
                )),
                Taken::Refused { code, reason } => {
                    Ok(unavail!(BlockEventsResponse, &code, &reason))
                }
            }
        })
    }

    fn channel_state(
        self: Rc<Self>,
        inv: Invocation,
        request: bt::ChannelStateRequest,
    ) -> Pin<Box<dyn Future<Output = Result<bt::ChannelStateResponse, Failure>> + 'static>> {
        ensure_current(&self);
        Box::pin(async move {
            match self
                .serve_read(
                    &inv,
                    WorkerClass::Short,
                    JobRequest::ChannelState {
                        channel_id: request.channel_id.0,
                    },
                    NotFoundAs::Arm,
                    "",
                    |p| match p {
                        JobPayload::ChannelState(c) => convert::channel_state_of(&c),
                        _ => Err(ReadError::unmapped("unexpected payload")),
                    },
                )
                .await?
            {
                Taken::Ok(v) => Ok(bt::ChannelStateResponse::Ok(v)),
                Taken::NotFound => Ok(bt::ChannelStateResponse::NotFound(
                    bt::ChannelStateResponse_NotFound {},
                )),
                Taken::Refused { code, reason } => {
                    Ok(unavail!(ChannelStateResponse, &code, &reason))
                }
            }
        })
    }

    fn blend_info(
        self: Rc<Self>,
        inv: Invocation,
        _request: bt::BlendInfoRequest,
    ) -> Pin<Box<dyn Future<Output = Result<bt::BlendInfoResponse, Failure>> + 'static>> {
        ensure_current(&self);
        Box::pin(async move {
            match self
                .serve_read(
                    &inv,
                    WorkerClass::Short,
                    JobRequest::BlendInfo,
                    NotFoundAs::Refused,
                    "",
                    |p| match p {
                        JobPayload::BlendInfo(bi) => convert::blend_info_of(bi.as_ref()),
                        _ => Err(ReadError::unmapped("unexpected payload")),
                    },
                )
                .await?
            {
                Taken::Ok(v) => Ok(bt::BlendInfoResponse::Ok(v)),
                Taken::Refused { code, reason } => Ok(unavail!(BlendInfoResponse, &code, &reason)),
                Taken::NotFound => Ok(unavail!(
                    BlendInfoResponse,
                    CODE_LIBRARY_ERROR,
                    "the library refused the call"
                )),
            }
        })
    }

    fn blocks(
        self: Rc<Self>,
        inv: Invocation,
        request: bt::BlocksRequest,
    ) -> Pin<Box<dyn Future<Output = Result<bt::BlocksResponse, Failure>> + 'static>> {
        ensure_current(&self);
        Box::pin(async move {
            if request.to_slot < request.from_slot {
                return Ok(unavail!(
                    BlocksResponse,
                    CODE_BAD_REQUEST,
                    "the range is empty: to_slot is below from_slot"
                ));
            }
            if self.state.borrow().stopped {
                return Ok(unavail!(
                    BlocksResponse,
                    CODE_NODE_STOPPED,
                    "the node has stopped"
                ));
            }
            let c = match self
                .run_job(&inv, WorkerClass::Short, JobRequest::Cryptarchia)
                .await
            {
                Err(f) if f.code() == ErrorCode::NotReady => {
                    return Ok(unavail!(BlocksResponse, CODE_BUSY, "the module is busy"));
                }
                Err(f) => return Err(f),
                Ok(out) => match out.result {
                    Ok(JobPayload::Cryptarchia(c)) => c,
                    Err(e) => {
                        let (code, reason) = self.state.borrow_mut().refusal(&e);
                        return Ok(unavail!(BlocksResponse, &code, &reason));
                    }
                    _ => {
                        return Ok(unavail!(
                            BlocksResponse,
                            CODE_LIBRARY_ERROR,
                            "the library refused the call"
                        ));
                    }
                },
            };
            let mut pager = BlocksPager::new(
                request.from_slot,
                request.to_slot,
                c.lib_slot,
                c.height,
                convert::BLOCKS_BUDGET,
            );
            while pager.pending() {
                let (lo, hi) = pager.span();
                let res = self
                    .serve_read(
                        &inv,
                        WorkerClass::Short,
                        JobRequest::Blocks {
                            from_slot: lo,
                            to_slot: hi,
                        },
                        NotFoundAs::Refused,
                        "",
                        |p| match p {
                            JobPayload::Blocks(blks) => convert::blocks_window_of(&blks),
                            _ => Err(ReadError::unmapped("unexpected payload")),
                        },
                    )
                    .await?;
                match res {
                    Taken::Ok(win) => pager.feed(Ok(win)),
                    Taken::Refused { code, reason } => pager.feed(Err(WindowRefusal {
                        too_large: code == CODE_TOO_LARGE,
                        code,
                        reason,
                    })),
                    Taken::NotFound => pager.feed(Err(WindowRefusal {
                        too_large: false,
                        code: CODE_LIBRARY_ERROR.into(),
                        reason: "the library refused the call".into(),
                    })),
                }
            }
            for why in &pager.unmapped {
                self.state.borrow_mut().unmapped_log(why);
            }
            if pager.failed {
                return Ok(unavail!(
                    BlocksResponse,
                    &pager.fail_code,
                    &pager.fail_reason
                ));
            }
            Ok(bt::BlocksResponse::Ok(pager.answer()))
        })
    }

    fn participation_data(
        self: Rc<Self>,
        inv: Invocation,
        _request: bt::ParticipationDataRequest,
    ) -> Pin<Box<dyn Future<Output = Result<bt::ParticipationDataResponse, Failure>> + 'static>> {
        ensure_current(&self);
        Box::pin(async move {
            let (dir, config_path) = {
                let mut s = self.state.borrow_mut();
                if s.stopped {
                    return Ok(unavail!(
                        ParticipationDataResponse,
                        CODE_NODE_STOPPED,
                        "the node has stopped"
                    ));
                }
                s.participations += 1;
                let dir = s
                    .state_dir
                    .join(format!("participation-{}", s.participations));
                (dir, s.config_path.clone())
            };
            let _ = std::fs::remove_dir_all(&dir);
            if let Err(e) = sys::private_dir(&dir) {
                log(&format!("participation_data: no private directory: {e}"));
                return Ok(unavail!(
                    ParticipationDataResponse,
                    CODE_LIBRARY_ERROR,
                    "the module cannot write its state directory"
                ));
            }
            struct CleanupDir(PathBuf);
            impl Drop for CleanupDir {
                fn drop(&mut self) {
                    if let Err(e) = std::fs::remove_dir_all(&self.0) {
                        log(&format!(
                            "participation_data: {} is left: {e}",
                            self.0.display()
                        ));
                    }
                }
            }
            let _cleanup = CleanupDir(dir.clone());
            let out = match self
                .run_job(
                    &inv,
                    WorkerClass::Short,
                    JobRequest::Participate {
                        config_path,
                        output_dir: dir.to_string_lossy().into_owned(),
                    },
                )
                .await
            {
                Ok(o) => o,
                Err(f) if f.code() == ErrorCode::NotReady => {
                    return Ok(unavail!(
                        ParticipationDataResponse,
                        CODE_BUSY,
                        "the module is busy"
                    ));
                }
                Err(f) => return Err(f),
            };
            if let Err(e) = out.result {
                let (c, r) = self.state.borrow_mut().refusal(&e);
                return Ok(unavail!(ParticipationDataResponse, &c, &r));
            }
            let file = dir.join("participation_data.yaml");
            let meta = match std::fs::metadata(&file) {
                Ok(m) => m,
                Err(e) => {
                    log(&format!(
                        "participation_data: the library wrote no file: {e}"
                    ));
                    return Ok(unavail!(
                        ParticipationDataResponse,
                        CODE_LIBRARY_ERROR,
                        "the library refused the call"
                    ));
                }
            };
            if meta.len() > participation::MAX_PARTICIPATION_FILE as u64 {
                self.state.borrow_mut().unmapped_log(&format!(
                    "participation data: the file is past {} bytes",
                    participation::MAX_PARTICIPATION_FILE
                ));
                return Ok(unavail!(
                    ParticipationDataResponse,
                    CODE_UNMAPPED,
                    "the node answered what the module cannot represent"
                ));
            }
            let text = match std::fs::read_to_string(&file) {
                Ok(t) => t,
                Err(e) => {
                    log(&format!(
                        "participation_data: the library wrote no file: {e}"
                    ));
                    return Ok(unavail!(
                        ParticipationDataResponse,
                        CODE_LIBRARY_ERROR,
                        "the library refused the call"
                    ));
                }
            };
            match participation::map_participation(&text) {
                Ok(v) => Ok(bt::ParticipationDataResponse::Ok(v)),
                Err(why) => {
                    self.state.borrow_mut().unmapped_log(&why);
                    Ok(unavail!(
                        ParticipationDataResponse,
                        CODE_UNMAPPED,
                        "the node answered what the module cannot represent"
                    ))
                }
            }
        })
    }

    fn transfer_funds(
        self: Rc<Self>,
        inv: Invocation,
        request: bt::TransferFundsRequest,
    ) -> Pin<Box<dyn Future<Output = Result<bt::TransferFundsResponse, Failure>> + 'static>> {
        ensure_current(&self);
        Box::pin(async move {
            if request.funding_public_keys.is_empty()
                || request.funding_public_keys.len() > MAX_FUNDING_KEYS
            {
                return Ok(unavail!(
                    TransferFundsResponse,
                    CODE_BAD_REQUEST,
                    "funding_public_keys holds 1 to 32 keys"
                ));
            }
            let digest = spend_digest("transfer_funds", &request);
            let job = JobRequest::Transfer {
                tip: request.tip.map(|h| h.0),
                change_pk: request.change_public_key.0,
                funding_pks: request.funding_public_keys.iter().map(|k| k.0).collect(),
                recipient_pk: request.recipient_public_key.0,
                amount: request.amount,
            };
            match self
                .spend(
                    &inv,
                    "transfer_funds",
                    request.request_id.0,
                    digest,
                    SpendKind::Submitted,
                    job,
                    None,
                )
                .await
            {
                SpendAnswer::Cancelled => Err(Failure::new(ErrorCode::Cancelled, "cancelled")),
                SpendAnswer::Refused { code, reason } => {
                    Ok(unavail!(TransferFundsResponse, &code, &reason))
                }
                SpendAnswer::Done { hash, .. } => Ok(bt::TransferFundsResponse::Submitted(
                    bt::TransferFundsResponse_Submitted {
                        tx_hash: bt::Hash(hash),
                    },
                )),
            }
        })
    }

    fn channel_deposit(
        self: Rc<Self>,
        inv: Invocation,
        request: bt::ChannelDepositRequest,
    ) -> Pin<Box<dyn Future<Output = Result<bt::ChannelDepositResponse, Failure>> + 'static>> {
        ensure_current(&self);
        Box::pin(async move {
            #[cfg(feature = "test-hooks")]
            let guarded = !self.state.borrow().deposit_stock;
            #[cfg(not(feature = "test-hooks"))]
            let guarded = true;
            if guarded {
                return Ok(unavail!(
                    ChannelDepositResponse,
                    CODE_UNSUPPORTED,
                    "the library's amount-based deposit cannot land a transaction (ISSUES.md 218); \
                     use channel_deposit_with_notes"
                ));
            }
            let meta = request.metadata.as_bytes();
            if meta.len() > MAX_METADATA {
                return Ok(unavail!(
                    ChannelDepositResponse,
                    CODE_BAD_REQUEST,
                    "metadata is over 1024 bytes"
                ));
            }
            let digest = spend_digest("channel_deposit", &request);
            let ch = request.channel_id.0;
            let job = JobRequest::Deposit {
                tip: request.tip.map(|h| h.0),
                channel_id: ch,
                funding_pk: request.funding_public_key.0,
                amount: request.amount,
                metadata: meta.to_vec(),
            };
            match self
                .spend(
                    &inv,
                    "channel_deposit",
                    request.request_id.0,
                    digest,
                    SpendKind::Submitted,
                    job,
                    Some(ch),
                )
                .await
            {
                SpendAnswer::Cancelled => Err(Failure::new(ErrorCode::Cancelled, "cancelled")),
                SpendAnswer::Refused { code, reason } => {
                    Ok(unavail!(ChannelDepositResponse, &code, &reason))
                }
                SpendAnswer::Done { hash, .. } => Ok(bt::ChannelDepositResponse::Submitted(
                    bt::ChannelDepositResponse_Submitted {
                        tx_hash: bt::Hash(hash),
                    },
                )),
            }
        })
    }

    fn channel_deposit_with_notes(
        self: Rc<Self>,
        inv: Invocation,
        request: bt::ChannelDepositWithNotesRequest,
    ) -> Pin<Box<dyn Future<Output = Result<bt::ChannelDepositWithNotesResponse, Failure>> + 'static>>
    {
        ensure_current(&self);
        Box::pin(async move {
            if request.funding_public_keys.is_empty()
                || request.funding_public_keys.len() > MAX_FUNDING_KEYS
            {
                return Ok(unavail!(
                    ChannelDepositWithNotesResponse,
                    CODE_BAD_REQUEST,
                    "funding_public_keys holds 1 to 32 keys"
                ));
            }
            if request.input_note_ids.is_empty() || request.input_note_ids.len() > MAX_FUNDING_KEYS
            {
                return Ok(unavail!(
                    ChannelDepositWithNotesResponse,
                    CODE_BAD_REQUEST,
                    "input_note_ids holds 1 to 32 note ids"
                ));
            }
            let meta = request.metadata.as_bytes();
            if meta.len() > MAX_METADATA {
                return Ok(unavail!(
                    ChannelDepositWithNotesResponse,
                    CODE_BAD_REQUEST,
                    "metadata is over 1024 bytes"
                ));
            }
            let digest = spend_digest("channel_deposit_with_notes", &request);
            let ch = request.channel_id.0;
            let job = JobRequest::DepositNotes {
                tip: request.tip.map(|h| h.0),
                channel_id: ch,
                input_note_ids: request.input_note_ids.iter().map(|n| n.0).collect(),
                metadata: meta.to_vec(),
                change_pk: request.change_public_key.0,
                funding_pks: request.funding_public_keys.iter().map(|k| k.0).collect(),
                max_tx_fee: request.max_tx_fee,
            };
            match self
                .spend(
                    &inv,
                    "channel_deposit_with_notes",
                    request.request_id.0,
                    digest,
                    SpendKind::Submitted,
                    job,
                    Some(ch),
                )
                .await
            {
                SpendAnswer::Cancelled => Err(Failure::new(ErrorCode::Cancelled, "cancelled")),
                SpendAnswer::Refused { code, reason } => {
                    Ok(unavail!(ChannelDepositWithNotesResponse, &code, &reason))
                }
                SpendAnswer::Done { hash, .. } => {
                    Ok(bt::ChannelDepositWithNotesResponse::Submitted(
                        bt::ChannelDepositWithNotesResponse_Submitted {
                            tx_hash: bt::Hash(hash),
                        },
                    ))
                }
            }
        })
    }

    fn leader_claim(
        self: Rc<Self>,
        inv: Invocation,
        request: bt::LeaderClaimRequest,
    ) -> Pin<Box<dyn Future<Output = Result<bt::LeaderClaimResponse, Failure>> + 'static>> {
        ensure_current(&self);
        Box::pin(async move {
            let digest = spend_digest("leader_claim", &request);
            match self
                .spend(
                    &inv,
                    "leader_claim",
                    request.request_id.0,
                    digest,
                    SpendKind::Submitted,
                    JobRequest::LeaderClaim,
                    None,
                )
                .await
            {
                SpendAnswer::Cancelled => Err(Failure::new(ErrorCode::Cancelled, "cancelled")),
                SpendAnswer::Refused { code, reason } => {
                    Ok(unavail!(LeaderClaimResponse, &code, &reason))
                }
                SpendAnswer::Done { hash, .. } => Ok(bt::LeaderClaimResponse::Submitted(
                    bt::LeaderClaimResponse_Submitted {
                        tx_hash: bt::Hash(hash),
                    },
                )),
            }
        })
    }

    fn pow_claim(
        self: Rc<Self>,
        inv: Invocation,
        request: bt::PowClaimRequest,
    ) -> Pin<Box<dyn Future<Output = Result<bt::PowClaimResponse, Failure>> + 'static>> {
        ensure_current(&self);
        Box::pin(async move {
            let digest = spend_digest("pow_claim", &request);
            let job = JobRequest::PowClaim {
                claim_address: request.claim_address.map(|k| k.0),
            };
            match self
                .spend(
                    &inv,
                    "pow_claim",
                    request.request_id.0,
                    digest,
                    SpendKind::PowClaim,
                    job,
                    None,
                )
                .await
            {
                SpendAnswer::Cancelled => Err(Failure::new(ErrorCode::Cancelled, "cancelled")),
                SpendAnswer::Refused { code, reason } => {
                    Ok(unavail!(PowClaimResponse, &code, &reason))
                }
                SpendAnswer::Done { hash, .. } => {
                    Ok(bt::PowClaimResponse::Submitted(bt::PowClaimResponse_Submitted {
                        tx_hash: bt::Hash(hash),
                    }))
                }
            }
        })
    }

    fn blend_join_as_core_node(
        self: Rc<Self>,
        inv: Invocation,
        request: bt::BlendJoinAsCoreNodeRequest,
    ) -> Pin<Box<dyn Future<Output = Result<bt::BlendJoinAsCoreNodeResponse, Failure>> + 'static>>
    {
        ensure_current(&self);
        Box::pin(async move {
            let loc = request.locator.as_str();
            if loc.is_empty() || loc.len() > MAX_LOCATOR || loc.contains('\0') {
                return Ok(unavail!(
                    BlendJoinAsCoreNodeResponse,
                    CODE_BAD_REQUEST,
                    "the locator is not 1 to 512 bytes of text"
                ));
            }
            let digest = spend_digest("blend_join_as_core_node", &request);
            let job = JobRequest::BlendJoin {
                locator: loc.to_owned(),
                service_note_id: request.service_note_id.map(|n| n.0),
            };
            match self
                .spend(
                    &inv,
                    "blend_join_as_core_node",
                    request.request_id.0,
                    digest,
                    SpendKind::BlendJoin,
                    job,
                    None,
                )
                .await
            {
                SpendAnswer::Cancelled => Err(Failure::new(ErrorCode::Cancelled, "cancelled")),
                SpendAnswer::Refused { code, reason } => {
                    Ok(unavail!(BlendJoinAsCoreNodeResponse, &code, &reason))
                }
                SpendAnswer::Done { hash, .. } => Ok(bt::BlendJoinAsCoreNodeResponse::Declared(
                    bt::BlendJoinAsCoreNodeResponse_Declared {
                        declaration_id: bt::Hash(hash),
                    },
                )),
            }
        })
    }

    fn blend_withdraw(
        self: Rc<Self>,
        inv: Invocation,
        request: bt::BlendWithdrawRequest,
    ) -> Pin<Box<dyn Future<Output = Result<bt::BlendWithdrawResponse, Failure>> + 'static>> {
        ensure_current(&self);
        Box::pin(async move {
            let digest = spend_digest("blend_withdraw", &request);
            match self
                .spend(
                    &inv,
                    "blend_withdraw",
                    request.request_id.0,
                    digest,
                    SpendKind::BlendWithdraw,
                    JobRequest::BlendWithdraw,
                    None,
                )
                .await
            {
                SpendAnswer::Cancelled => Err(Failure::new(ErrorCode::Cancelled, "cancelled")),
                SpendAnswer::Refused { code, reason } => {
                    Ok(unavail!(BlendWithdrawResponse, &code, &reason))
                }
                SpendAnswer::Done {
                    hash,
                    unlocks_at_epoch,
                    ..
                } => Ok(bt::BlendWithdrawResponse::Withdrawn(
                    bt::BlendWithdrawResponse_Withdrawn {
                        tx_hash: bt::Hash(hash),
                        unlocks_at_epoch,
                    },
                )),
            }
        })
    }

    fn wallet_fund_tx(
        self: Rc<Self>,
        inv: Invocation,
        request: bt::WalletFundTxRequest,
    ) -> Pin<Box<dyn Future<Output = Result<bt::WalletFundTxResponse, Failure>> + 'static>> {
        ensure_current(&self);
        Box::pin(async move {
            if request.ops.len() > MAX_OPS_PER_TX - 1 {
                return Ok(unavail!(
                    WalletFundTxResponse,
                    CODE_BAD_REQUEST,
                    "more than 254 operations"
                ));
            }
            if request.funding_public_keys.is_empty()
                || request.funding_public_keys.len() > MAX_FUNDING_KEYS
            {
                return Ok(unavail!(
                    WalletFundTxResponse,
                    CODE_BAD_REQUEST,
                    "an argument is not 32 bytes"
                ));
            }
            match self
                .serve_read(
                    &inv,
                    WorkerClass::Long,
                    JobRequest::WalletFund {
                        request: Box::new(request),
                    },
                    NotFoundAs::Refused,
                    "wallet_fund_tx",
                    |p| match p {
                        JobPayload::FundedTx(f) => convert::funded_of(&f),
                        _ => Err(ReadError::unmapped("unexpected payload")),
                    },
                )
                .await?
            {
                Taken::Ok(v) => Ok(bt::WalletFundTxResponse::Ok(v)),
                Taken::Refused { code, reason } => {
                    Ok(unavail!(WalletFundTxResponse, &code, &reason))
                }
                Taken::NotFound => Ok(unavail!(
                    WalletFundTxResponse,
                    CODE_LIBRARY_ERROR,
                    "the library refused the call"
                )),
            }
        })
    }

    // --- blockchain_public_read -----------------------------------------------------

    fn transaction_terms(
        self: Rc<Self>,
        inv: Invocation,
        _request: pr::TransactionTermsRequest,
    ) -> Pin<Box<dyn Future<Output = Result<pr::TransactionTermsResponse, Failure>> + 'static>>
    {
        ensure_current(&self);
        Box::pin(async move {
            match self
                .serve_read(
                    &inv,
                    WorkerClass::PublicRead,
                    JobRequest::TransactionTerms,
                    NotFoundAs::Refused,
                    "",
                    |p| match p {
                        JobPayload::Terms(d) => public::terms_of(&d),
                        _ => Err(ReadError::unmapped("unexpected payload")),
                    },
                )
                .await?
            {
                Taken::Ok(v) => Ok(pr::TransactionTermsResponse::Ok(v)),
                Taken::NotFound => Ok(terms_unavailable(CODE_LIBRARY_ERROR, "")),
                Taken::Refused { code, reason } => Ok(terms_unavailable(&code, &reason)),
            }
        })
    }

    fn chain_effects(
        self: Rc<Self>,
        inv: Invocation,
        request: pr::ChainEffectsRequest,
    ) -> Pin<Box<dyn Future<Output = Result<pr::ChainEffectsResponse, Failure>> + 'static>> {
        ensure_current(&self);
        Box::pin(async move {
            match self
                .serve_read(
                    &inv,
                    WorkerClass::PublicRead,
                    JobRequest::ChainEffects {
                        from_slot: request.from_slot,
                        tip: request.tip.map(|h| h.0),
                    },
                    NotFoundAs::Arm,
                    "",
                    |p| match p {
                        JobPayload::Effects(d) => Ok(public::effects_of(d)),
                        _ => Err(ReadError::unmapped("unexpected payload")),
                    },
                )
                .await?
            {
                Taken::Ok(v) => Ok(pr::ChainEffectsResponse::Ok(v)),
                Taken::NotFound => Ok(pr::ChainEffectsResponse::NotFound(
                    pr::ChainEffectsResponse_NotFound {},
                )),
                Taken::Refused { code, reason } => {
                    let (code, reason) = public::read_refusal(&code, &reason);
                    Ok(pr::ChainEffectsResponse::Unavailable(
                        pr::ChainEffectsResponse_Unavailable { code, reason },
                    ))
                }
            }
        })
    }

    fn channel_view(
        self: Rc<Self>,
        inv: Invocation,
        request: pr::ChannelViewRequest,
    ) -> Pin<Box<dyn Future<Output = Result<pr::ChannelViewResponse, Failure>> + 'static>> {
        ensure_current(&self);
        Box::pin(async move {
            match self
                .serve_read(
                    &inv,
                    WorkerClass::PublicRead,
                    JobRequest::ChannelView {
                        channel_id: request.channel_id.0,
                    },
                    NotFoundAs::Arm,
                    "",
                    |p| match p {
                        JobPayload::ChannelView { tip, channel } => {
                            Ok(public::channel_view_of(tip, &channel))
                        }
                        _ => Err(ReadError::unmapped("unexpected payload")),
                    },
                )
                .await?
            {
                Taken::Ok(v) => Ok(pr::ChannelViewResponse::Ok(v)),
                Taken::NotFound => Ok(pr::ChannelViewResponse::NotFound(
                    pr::ChannelViewResponse_NotFound {},
                )),
                Taken::Refused { code, reason } => {
                    let (code, reason) = public::read_refusal(&code, &reason);
                    Ok(pr::ChannelViewResponse::Unavailable(
                        pr::ChannelViewResponse_Unavailable { code, reason },
                    ))
                }
            }
        })
    }

    fn raw_transaction(
        self: Rc<Self>,
        inv: Invocation,
        request: pr::RawTransactionRequest,
    ) -> Pin<Box<dyn Future<Output = Result<pr::RawTransactionResponse, Failure>> + 'static>> {
        ensure_current(&self);
        Box::pin(async move {
            match self
                .serve_read(
                    &inv,
                    WorkerClass::PublicRead,
                    JobRequest::RawTransaction {
                        tx_hash: request.tx_hash.0,
                        header_id: request.header_id.map(|h| h.0),
                    },
                    NotFoundAs::Arm,
                    "",
                    |p| match p {
                        JobPayload::RawTransaction(raw) => public::raw_transaction_of(raw),
                        _ => Err(ReadError::unmapped("unexpected payload")),
                    },
                )
                .await?
            {
                Taken::Ok(v) => Ok(pr::RawTransactionResponse::Ok(v)),
                Taken::NotFound => Ok(pr::RawTransactionResponse::NotFound(
                    pr::RawTransactionResponse_NotFound {},
                )),
                Taken::Refused { code, reason } => {
                    let (code, reason) = public::read_refusal(&code, &reason);
                    Ok(pr::RawTransactionResponse::Unavailable(
                        pr::RawTransactionResponse_Unavailable { code, reason },
                    ))
                }
            }
        })
    }

    // --- blockchain_public_send -----------------------------------------------------

    fn send_terms(
        self: Rc<Self>,
        _inv: Invocation,
        _request: ps::SendTermsRequest,
    ) -> Pin<Box<dyn Future<Output = Result<ps::SendTermsResponse, Failure>> + 'static>> {
        ensure_current(&self);
        Box::pin(async move {
            Ok(sending::terms_of(
                self.state.borrow().send_limits.as_deref(),
            ))
        })
    }

    fn send_transaction(
        self: Rc<Self>,
        inv: Invocation,
        request: ps::SendTransactionRequest,
    ) -> Pin<Box<dyn Future<Output = Result<ps::SendTransactionResponse, Failure>> + 'static>> {
        ensure_current(&self);
        Box::pin(async move {
            let Some(limits) = self.state.borrow().send_limits.clone() else {
                return Ok(sending::answer_of(SendAnswer::Unavailable(
                    NoJudgement::NotOffered,
                )));
            };
            // Here already, so that bytes nobody will read take no place in
            // the queue.
            if request.transaction.len() > limits.max_size as usize {
                return Ok(sending::answer_of(SendAnswer::Refused(Refusal::TooLarge)));
            }
            Ok(
                match self
                    .serve_read(
                        &inv,
                        WorkerClass::PublicSend,
                        JobRequest::SendTransaction {
                            limits,
                            bytes: request.transaction,
                        },
                        NotFoundAs::Refused,
                        "",
                        |p| match p {
                            JobPayload::Sent(answer) => Ok(answer),
                            _ => Err(ReadError::unmapped("unexpected payload")),
                        },
                    )
                    .await?
                {
                    Taken::Ok(answer) => sending::answer_of(answer),
                    Taken::NotFound => sending::send_unavailable(CODE_LIBRARY_ERROR, ""),
                    Taken::Refused { code, reason } => {
                        let (code, reason) = public::public_code(&code, &reason);
                        sending::send_unavailable(code, reason)
                    }
                },
            )
        })
    }

    fn submit_signed_transaction(
        self: Rc<Self>,
        inv: Invocation,
        request: bt::SubmitSignedTransactionRequest,
    ) -> Pin<Box<dyn Future<Output = Result<bt::SubmitSignedTransactionResponse, Failure>> + 'static>>
    {
        ensure_current(&self);
        Box::pin(async move {
            if self.state.borrow().stopped {
                return Ok(unavail!(
                    SubmitSignedTransactionResponse,
                    CODE_NODE_STOPPED,
                    "the node has stopped"
                ));
            }
            if request.transaction.ops.len() > MAX_OPS_PER_TX {
                return Ok(unavail!(
                    SubmitSignedTransactionResponse,
                    CODE_BAD_REQUEST,
                    "more than 255 operations"
                ));
            }
            let out = match self
                .run_job(
                    &inv,
                    WorkerClass::Long,
                    JobRequest::SubmitTx {
                        transaction: Box::new(request.transaction),
                    },
                )
                .await
            {
                Ok(o) => o,
                Err(f) if f.code() == ErrorCode::NotReady => {
                    return Ok(unavail!(
                        SubmitSignedTransactionResponse,
                        CODE_BUSY,
                        "the module is busy"
                    ));
                }
                Err(f) => return Err(f),
            };
            self.state
                .borrow_mut()
                .note_call("submit_signed_transaction", out.call_ms);
            match out.result {
                Err(e) => {
                    let (c, r) = self.state.borrow_mut().refusal(&e);
                    Ok(unavail!(SubmitSignedTransactionResponse, &c, &r))
                }
                Ok(JobPayload::Hash(h)) => Ok(bt::SubmitSignedTransactionResponse::Submitted(
                    bt::SubmitSignedTransactionResponse_Submitted {
                        tx_hash: bt::Hash(h),
                    },
                )),
                Ok(_) => Ok(unavail!(
                    SubmitSignedTransactionResponse,
                    CODE_LIBRARY_ERROR,
                    "the library refused the call"
                )),
            }
        })
    }

    fn spend_status(
        self: Rc<Self>,
        _inv: Invocation,
        request: bt::SpendStatusRequest,
    ) -> Pin<Box<dyn Future<Output = Result<bt::SpendStatusResponse, Failure>> + 'static>> {
        ensure_current(&self);
        Box::pin(async move {
            let s = self.state.borrow();
            let Some(i) = s.book.find(&request.request_id.0) else {
                return Ok(bt::SpendStatusResponse::Unknown(
                    bt::SpendStatusResponse_Unknown {},
                ));
            };
            let r = &s.book.records()[i];
            let resp = match r.state {
                SpendState::Running => {
                    bt::SpendStatusResponse::Running(bt::SpendStatusResponse_Running {})
                }
                SpendState::Interrupted => {
                    bt::SpendStatusResponse::Interrupted(bt::SpendStatusResponse_Interrupted {})
                }
                SpendState::Failed => {
                    bt::SpendStatusResponse::Failed(bt::SpendStatusResponse_Failed {
                        code: code_val(&r.code),
                    })
                }
                SpendState::Done => {
                    if r.included {
                        bt::SpendStatusResponse::Included(bt::SpendStatusResponse_Included {
                            tx_hash: bt::Hash(r.hash),
                            header_id: bt::HeaderId(r.header_id),
                            slot: r.slot,
                        })
                    } else {
                        match r.outcome {
                            SpendOutcome::Submitted | SpendOutcome::None => {
                                bt::SpendStatusResponse::Submitted(
                                    bt::SpendStatusResponse_Submitted {
                                        tx_hash: bt::Hash(r.hash),
                                    },
                                )
                            }
                            SpendOutcome::Withdrawn => bt::SpendStatusResponse::Withdrawn(
                                bt::SpendStatusResponse_Withdrawn {
                                    tx_hash: bt::Hash(r.hash),
                                    unlocks_at_epoch: r.unlocks_at_epoch,
                                },
                            ),
                            SpendOutcome::Declared => bt::SpendStatusResponse::Declared(
                                bt::SpendStatusResponse_Declared {
                                    declaration_id: bt::Hash(r.hash),
                                },
                            ),
                        }
                    }
                }
            };
            Ok(resp)
        })
    }

    fn generate_key(
        self: Rc<Self>,
        inv: Invocation,
        request: bt::GenerateKeyRequest,
    ) -> Pin<Box<dyn Future<Output = Result<bt::GenerateKeyResponse, Failure>> + 'static>> {
        ensure_current(&self);
        Box::pin(async move {
            let jrc = self
                .key_method(&inv, false, request.title.0.as_str().to_owned(), request.key_type)
                .await?;
            let j = jrc.borrow();
            if j.ok {
                let title = bt::KeyTitle(
                    BoundedText::<1, 64>::new(j.title.clone()).unwrap_or_else(|_| request.title.0),
                );
                Ok(bt::GenerateKeyResponse::NextStartOk(
                    bt::GenerateKeyResponse_NextStartOk {
                        title,
                        public_key: bt::Key(j.public_key),
                    },
                ))
            } else {
                Ok(unavail!(GenerateKeyResponse, &j.code, &j.reason))
            }
        })
    }

    fn add_placed_key(
        self: Rc<Self>,
        inv: Invocation,
        request: bt::AddPlacedKeyRequest,
    ) -> Pin<Box<dyn Future<Output = Result<bt::AddPlacedKeyResponse, Failure>> + 'static>> {
        ensure_current(&self);
        Box::pin(async move {
            let jrc = self
                .key_method(&inv, true, request.title.0.as_str().to_owned(), request.key_type)
                .await?;
            let j = jrc.borrow();
            if j.ok {
                let title = bt::KeyTitle(
                    BoundedText::<1, 64>::new(j.title.clone()).unwrap_or_else(|_| request.title.0),
                );
                Ok(bt::AddPlacedKeyResponse::NextStartOk(
                    bt::AddPlacedKeyResponse_NextStartOk {
                        title,
                        public_key: bt::Key(j.public_key),
                    },
                ))
            } else {
                Ok(unavail!(AddPlacedKeyResponse, &j.code, &j.reason))
            }
        })
    }
}

/// No-op now that `CURRENT` is registered inside `init`; kept as a lightweight assertion hook.
fn ensure_current(_me: &Rc<BlockchainModule>) {}
