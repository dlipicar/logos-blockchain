//! Pure-Rust worker pool, job table, event buffer, and node lifecycle engine
//! (stepN-3-plan.md §3.5, §3.6; stepN-5-plan.md §4.3-§4.5).
//!
//! Zero `unsafe` code: all node calls go through [`crate::node`] and all
//! POSIX durability calls go through [`crate::sys`].

use std::collections::VecDeque;
use std::panic::{self, AssertUnwindSafe};
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Condvar, Mutex};
use std::thread::{self, JoinHandle};
#[cfg(feature = "test-hooks")]
use std::time::Duration;
use std::time::Instant;

use crate::convert;
use crate::generated::blockchain_module_types::blockchain as bt;
use crate::keys::{extract_public_section, section_has};
use crate::keystore::tmp_of;
use crate::node::{
    self, BlendRequirementsData, BlendRewardsData, BlendStatusData, ClaimableVouchersData,
    CoreBlendInfo, CoreBlockEvents, CoreBlockUnverified, CoreChannel, CoreFundResponse,
    CoreSignedTxUnverified, CryptarchiaInfoData, DeploymentInfoData, LBG_IO_ERROR,
    LBG_KEY_MALFORMED, LBG_KEY_MISSING, LBG_KEY_NOT_SYNCED, LBG_KEY_TITLE_EXISTS, LBG_KEY_UNSAFE,
    LBG_NO_NODE, LBG_TRUNCATED, LeaderAgedNotesData, LibError, LibResult, NetworkInfoData,
    NodeHandle, PowRewardsData, PowStatusData, STATUS_OK, STATUS_RUNTIME_ERROR,
    STATUS_VALIDATION_ERROR, StreamEvent, TimeInfoData, WalletNotesData,
};
use crate::public::{EFFECTS_BUDGET, EffectsData, RawTransaction, TermsData};
use crate::sending::{SendAnswer, SendLimits};
use crate::sys::{self, PlacedKeyError};

pub const SHORT_WORKERS: usize = 4;
pub const LONG_QUEUE_BOUND: usize = 8;
/// [IMPL] how many calls of each public interface wait for its workers.
pub const PUBLIC_QUEUE_BOUND: usize = 32;
pub const MAX_JOBS: usize = 256;
pub const MAX_COPIES: usize = 4096;
pub const MAX_WRITE_DATA: usize = 4 << 20;
const KEYSTORE_MAX: usize = 1 << 20;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WorkerClass {
    Short,
    Watch,
    Long,
    Store,
    /// `blockchain_public_read`: workers of its own, so that callers the
    /// operator does not know never hold up the operator's own reads.
    PublicRead,
    /// `blockchain_public_send`: one worker, since each transaction is checked
    /// beside those before it.
    PublicSend,
}

#[derive(Clone, Debug)]
pub enum JobRequest {
    Start {
        config_path: String,
        deployment_path: Option<String>,
    },
    GenConfig {
        output: String,
        kms_file: String,
    },
    PeerId {
        config_path: String,
    },
    Cryptarchia,
    Network,
    NodeInfo,
    SubscribeBlocks,
    SubscribeLib,
    PowStartMining,
    PowStopMining,
    ForkDigest,
    TimeInfo,
    DeploymentInfo {
        config_path: String,
        deployment_path: Option<String>,
    },
    OpenMetrics {
        max_big: usize,
    },
    Participate {
        config_path: String,
        output_dir: String,
    },
    KnownAddresses,
    Balance {
        address: [u8; 32],
        tip: Option<[u8; 32]>,
    },
    WalletNotes {
        address: [u8; 32],
        tip: Option<[u8; 32]>,
    },
    LeaderAgedNotes {
        tip: Option<[u8; 32]>,
    },
    ClaimableVouchers {
        tip: Option<[u8; 32]>,
    },
    PowStatus,
    PowRewards,
    BlendRequirements,
    BlendRewards,
    BlendStatus,
    Block {
        header_id: [u8; 32],
    },
    Transaction {
        tx_hash: [u8; 32],
    },
    Blocks {
        from_slot: u64,
        to_slot: u64,
    },
    BlockEvents {
        header_id: [u8; 32],
    },
    ChannelState {
        channel_id: [u8; 32],
    },
    BlendInfo,
    Transfer {
        tip: Option<[u8; 32]>,
        change_pk: [u8; 32],
        funding_pks: Vec<[u8; 32]>,
        recipient_pk: [u8; 32],
        amount: u64,
    },
    Deposit {
        tip: Option<[u8; 32]>,
        channel_id: [u8; 32],
        funding_pk: [u8; 32],
        amount: u64,
        metadata: Vec<u8>,
    },
    DepositNotes {
        tip: Option<[u8; 32]>,
        channel_id: [u8; 32],
        input_note_ids: Vec<[u8; 32]>,
        metadata: Vec<u8>,
        change_pk: [u8; 32],
        funding_pks: Vec<[u8; 32]>,
        max_tx_fee: u64,
    },
    WalletFund {
        request: Box<bt::WalletFundTxRequest>,
    },
    SubmitTx {
        transaction: Box<bt::TransactionData>,
    },
    LeaderClaim,
    PowClaim {
        claim_address: Option<[u8; 32]>,
    },
    BlendJoin {
        locator: String,
        service_note_id: Option<[u8; 32]>,
    },
    BlendWithdraw,
    WriteDurable {
        path: PathBuf,
        data: Vec<u8>,
    },
    TransactionTerms,
    ChainEffects {
        from_slot: u64,
        tip: Option<[u8; 32]>,
    },
    ChannelView {
        channel_id: [u8; 32],
    },
    RawTransaction {
        tx_hash: [u8; 32],
        header_id: Option<[u8; 32]>,
    },
    SendTransaction {
        limits: Arc<SendLimits>,
        bytes: Vec<u8>,
    },
    GenerateKey {
        keystore_path: PathBuf,
        title: String,
        key_type: u32,
    },
    AddPlacedKey {
        keystore_path: PathBuf,
        title: String,
        key_type: u32,
        placed_path: PathBuf,
    },
}

impl JobRequest {
    pub fn is_spend(&self) -> bool {
        matches!(
            self,
            JobRequest::Transfer { .. }
                | JobRequest::Deposit { .. }
                | JobRequest::DepositNotes { .. }
                | JobRequest::WalletFund { .. }
                | JobRequest::SubmitTx { .. }
                | JobRequest::LeaderClaim
                | JobRequest::PowClaim { .. }
                | JobRequest::BlendJoin { .. }
                | JobRequest::BlendWithdraw
        )
    }

    fn needs_node(&self) -> bool {
        !matches!(
            self,
            JobRequest::Start { .. }
                | JobRequest::GenConfig { .. }
                | JobRequest::PeerId { .. }
                | JobRequest::Participate { .. }
                | JobRequest::DeploymentInfo { .. }
                | JobRequest::WriteDurable { .. }
                | JobRequest::GenerateKey { .. }
                | JobRequest::AddPlacedKey { .. }
        )
    }
}

pub enum JobPayload {
    Unit,
    Text(String),
    ForkDigest([u8; 32]),
    Cryptarchia(CryptarchiaInfoData),
    Network(NetworkInfoData),
    NodeInfo {
        chain_id: String,
    },
    TimeInfo(TimeInfoData),
    DeploymentInfo(DeploymentInfoData),
    KnownAddresses(Vec<[u8; 32]>),
    Balance(u64),
    WalletNotes(WalletNotesData),
    LeaderAgedNotes(LeaderAgedNotesData),
    ClaimableVouchers(ClaimableVouchersData),
    PowStatus(PowStatusData),
    PowRewards(PowRewardsData),
    BlendRequirements(BlendRequirementsData),
    BlendRewards(BlendRewardsData),
    BlendStatus(BlendStatusData),
    Block(Box<CoreBlockUnverified>),
    Transaction(Box<CoreSignedTxUnverified>),
    Blocks(Vec<CoreBlockUnverified>),
    BlockEvents(CoreBlockEvents),
    ChannelState(Box<CoreChannel>),
    BlendInfo(Option<CoreBlendInfo>),
    FundedTx(Box<CoreFundResponse>),
    Hash([u8; 32]),
    Withdrawn {
        tx_hash: [u8; 32],
        unlocks_at_epoch: u32,
    },
    KeyResult(KeyJobOutcome),
    Terms(Box<TermsData>),
    Effects(EffectsData),
    ChannelView {
        tip: [u8; 32],
        channel: Box<CoreChannel>,
    },
    RawTransaction(RawTransaction),
    Sent(SendAnswer),
}

#[derive(Clone, Debug)]
pub struct KeyJobOutcome {
    pub code: i32,
    pub message: String,
    pub made_id: String,
    pub public_section: String,
    pub file_left: bool,
}

pub struct JobOutcome {
    pub result: LibResult<JobPayload>,
    pub call_ms: f64,
    /// True only for a job that panicked, set by the worker's catch. A spend's
    /// outcome is then unknown: the panic may have come after the post. Neither
    /// the status nor the text tells it, since the entries give
    /// `STATUS_RUNTIME_ERROR` for plain refusals too.
    pub panicked: bool,
}

#[derive(Clone, Copy, Debug, Default)]
pub struct EngineCounters {
    pub jobs_made: u64,
    pub jobs_freed: u64,
    pub abandoned_freed: u64,
    pub queued_cancelled: u64,
    pub done_freed_at_destroy: u64,
    pub queued_dropped: u64,
    pub copies_made: u64,
    pub copies_freed: u64,
    pub copies_freed_at_destroy: u64,
    pub copies_overflowed: u64,
    pub callbacks_after_close: u64,
    pub takes_after_close: u64,
    pub long_refused: u64,
}

#[derive(Clone, Debug, Default)]
pub struct DestroyReport {
    pub shutdown_code: i32,
    pub shutdown_message: String,
    pub abandoned: i32,
    pub wait_ms: f64,
    pub shutdown_ms: f64,
    pub join_ms: f64,
    pub total_ms: f64,
    pub counters: EngineCounters,
}

pub enum TakeResult {
    Found(JobOutcome),
    Gone,
    Closed,
}

#[derive(Debug)]
pub enum TakeEventResult {
    Found { stream: usize, event: StreamEvent },
    Gone,
    Closed,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum JobState {
    Queued,
    Running,
    Done,
    Abandoned,
}

struct JobEntry {
    id: u64,
    class: WorkerClass,
    state: JobState,
    request: Option<JobRequest>,
    outcome: Option<JobOutcome>,
}

struct EventCopy {
    id: u64,
    stream: usize,
    event: StreamEvent,
}

#[cfg(feature = "test-hooks")]
#[derive(Default)]
pub struct TestHookConfig {
    pub network_slow_ms: u32,
    pub long_slow_ms: u32,
    /// `network_info`'s job, or every long job, panics on its worker (T7).
    pub panic_network: bool,
    pub panic_long: bool,
    pub key_pause_ms: u32,
    pub key_dir_fail: i32,
    pub withdraw_stub: Option<([u8; 32], u32)>,
    pub state_dir: Option<PathBuf>,
    pub block_captured: bool,
    pub capture_dir: Option<PathBuf>,
    pub capture_seq: u64,
    pub end_at: [u64; 2],
    pub corrupt_at: [u64; 2],
    pub seen: [u64; 2],
    pub ended: [bool; 2],
    pub last_job_id: u64,
    pub last_copy_id: u64,
}

struct EngineState {
    closed: bool,
    jobs: Vec<JobEntry>,
    copies: VecDeque<EventCopy>,
    running: usize,
    node: Option<Arc<NodeHandle>>,
    counters: EngineCounters,
    on_done: Option<Arc<dyn Fn(u64) + Send + Sync>>,
    on_event: Option<Arc<dyn Fn(u64) + Send + Sync>>,
    #[cfg(feature = "test-hooks")]
    hooks: TestHookConfig,
}

/// Global singleton gate (G111: one live instance per process) + monotonic id counter.
static SINGLETON: Mutex<bool> = Mutex::new(false);
static NEXT_ID: AtomicU64 = AtomicU64::new(1);

pub struct Engine {
    state: Mutex<EngineState>,
    work_cv: Condvar,
    idle_cv: Condvar,
    workers: Mutex<Vec<JoinHandle<()>>>,
}

impl Engine {
    pub fn start(
        on_done: Arc<dyn Fn(u64) + Send + Sync>,
        on_event: Arc<dyn Fn(u64) + Send + Sync>,
        state_dir: &std::path::Path,
    ) -> Result<Arc<Self>, &'static str> {
        {
            let mut live = SINGLETON.lock().unwrap_or_else(|e| e.into_inner());
            if *live {
                return Err("another blockchain node is live in this process");
            }
            *live = true;
        }
        #[cfg(not(feature = "test-hooks"))]
        let _ = state_dir;

        let engine = Arc::new(Self {
            state: Mutex::new(EngineState {
                closed: false,
                jobs: Vec::with_capacity(MAX_JOBS),
                copies: VecDeque::with_capacity(64),
                running: 0,
                node: None,
                counters: EngineCounters::default(),
                on_done: Some(on_done),
                on_event: Some(on_event),
                #[cfg(feature = "test-hooks")]
                hooks: TestHookConfig {
                    state_dir: Some(state_dir.to_path_buf()),
                    ..TestHookConfig::default()
                },
            }),
            work_cv: Condvar::new(),
            idle_cv: Condvar::new(),
            workers: Mutex::new(Vec::new()),
        });

        // Register subscription callback sink pointing to this engine instance.
        let sink_engine = Arc::clone(&engine);
        node::install_stream_sink(Some(Box::new(move |stream, event| {
            sink_engine.on_stream(stream, event);
        })));

        let classes = [
            (WorkerClass::Short, "lbm-short-0"),
            (WorkerClass::Short, "lbm-short-1"),
            (WorkerClass::Short, "lbm-short-2"),
            (WorkerClass::Short, "lbm-short-3"),
            (WorkerClass::Watch, "lbm-watch"),
            (WorkerClass::Long, "lbm-long"),
            (WorkerClass::Store, "lbm-store"),
            (WorkerClass::PublicRead, "lbm-public-0"),
            (WorkerClass::PublicRead, "lbm-public-1"),
            (WorkerClass::PublicSend, "lbm-send"),
        ];

        let mut handles = Vec::with_capacity(classes.len());
        for (cls, name) in classes {
            let eng = Arc::clone(&engine);
            match thread::Builder::new()
                .name(name.into())
                .spawn(move || eng.worker_loop(cls))
            {
                Ok(h) => handles.push(h),
                Err(_) => {
                    *engine.workers.lock().unwrap_or_else(|e| e.into_inner()) = handles;
                    engine.destroy();
                    return Err("failed to spawn worker thread");
                }
            }
        }
        *engine.workers.lock().unwrap_or_else(|e| e.into_inner()) = handles;
        Ok(engine)
    }

    #[cfg(feature = "test-hooks")]
    pub fn configure_hooks(&self, f: impl FnOnce(&mut TestHookConfig)) {
        let mut g = self.state.lock().unwrap_or_else(|e| e.into_inner());
        f(&mut g.hooks);
    }

    pub fn long_room(&self) -> usize {
        let g = self.state.lock().unwrap_or_else(|e| e.into_inner());
        if g.closed {
            return 0;
        }
        let free_jobs = MAX_JOBS.saturating_sub(g.jobs.len());
        let long_queued = g
            .jobs
            .iter()
            .filter(|j| j.state == JobState::Queued && j.class == WorkerClass::Long)
            .count();
        LONG_QUEUE_BOUND
            .saturating_sub(long_queued)
            .min(free_jobs)
    }

    pub fn submit(&self, mut class: WorkerClass, req: JobRequest) -> Option<u64> {
        if req.is_spend() {
            class = WorkerClass::Long;
        }
        if matches!(req, JobRequest::WriteDurable { .. }) {
            class = WorkerClass::Store;
        } else if class == WorkerClass::Store {
            return None;
        }
        if matches!(
            req,
            JobRequest::GenerateKey { .. } | JobRequest::AddPlacedKey { .. }
        ) {
            class = WorkerClass::Short;
        }
        if let JobRequest::WriteDurable { ref data, .. } = req {
            if data.len() > MAX_WRITE_DATA {
                return None;
            }
        }
        let mut g = self.state.lock().unwrap_or_else(|e| e.into_inner());
        if g.closed {
            return None;
        }
        if class == WorkerClass::Long {
            let long_queued = g
                .jobs
                .iter()
                .filter(|j| j.state == JobState::Queued && j.class == WorkerClass::Long)
                .count();
            if long_queued >= LONG_QUEUE_BOUND {
                g.counters.long_refused += 1;
                return None;
            }
        }
        if matches!(class, WorkerClass::PublicRead | WorkerClass::PublicSend) {
            let queued = g
                .jobs
                .iter()
                .filter(|j| j.state == JobState::Queued && j.class == class)
                .count();
            if queued >= PUBLIC_QUEUE_BOUND {
                return None;
            }
        }
        if g.jobs.len() >= MAX_JOBS {
            return None;
        }
        let id = NEXT_ID.fetch_add(1, Ordering::Relaxed);
        g.jobs.push(JobEntry {
            id,
            class,
            state: JobState::Queued,
            request: Some(req),
            outcome: None,
        });
        g.counters.jobs_made += 1;
        self.work_cv.notify_all();
        Some(id)
    }

    /// Submits a job and blocks until it finishes, returning its outcome (used during `init`).
    pub fn run_sync(&self, class: WorkerClass, req: JobRequest) -> Option<JobOutcome> {
        let id = self.submit(class, req)?;
        self.wait_and_take(id)
    }

    /// Blocks on `idle_cv` until job `id` is `Done` (or gone/closed), then takes its outcome.
    pub fn wait_and_take(&self, id: u64) -> Option<JobOutcome> {
        let mut g = self.state.lock().unwrap_or_else(|e| e.into_inner());
        loop {
            if let Some(pos) = g.jobs.iter().position(|j| j.id == id) {
                match g.jobs[pos].state {
                    JobState::Done => {
                        let entry = g.jobs.swap_remove(pos);
                        g.counters.jobs_freed += 1;
                        return entry.outcome;
                    }
                    JobState::Queued | JobState::Running => {
                        if g.closed && g.jobs[pos].state == JobState::Queued {
                            return None;
                        }
                        g = self.idle_cv.wait(g).unwrap_or_else(|e| e.into_inner());
                    }
                    JobState::Abandoned => return None,
                }
            } else {
                return None;
            }
        }
    }

    pub fn take(&self, id: u64) -> TakeResult {
        let mut g = self.state.lock().unwrap_or_else(|e| e.into_inner());
        if g.closed {
            g.counters.takes_after_close += 1;
            return TakeResult::Closed;
        }
        if let Some(pos) = g
            .jobs
            .iter()
            .position(|j| j.id == id && j.state == JobState::Done)
        {
            let entry = g.jobs.swap_remove(pos);
            g.counters.jobs_freed += 1;
            if let Some(out) = entry.outcome {
                return TakeResult::Found(out);
            }
        }
        TakeResult::Gone
    }

    pub fn cancel(&self, id: u64) {
        let mut g = self.state.lock().unwrap_or_else(|e| e.into_inner());
        if let Some(pos) = g.jobs.iter().position(|j| j.id == id) {
            match g.jobs[pos].state {
                JobState::Running => {
                    g.jobs[pos].state = JobState::Abandoned;
                }
                JobState::Queued => {
                    g.jobs.swap_remove(pos);
                    g.counters.jobs_freed += 1;
                    g.counters.queued_cancelled += 1;
                }
                JobState::Done => {
                    g.jobs.swap_remove(pos);
                    g.counters.jobs_freed += 1;
                }
                JobState::Abandoned => {}
            }
        }
    }

    pub fn cancel_queued(&self, id: u64) -> bool {
        let mut g = self.state.lock().unwrap_or_else(|e| e.into_inner());
        if let Some(pos) = g
            .jobs
            .iter()
            .position(|j| j.id == id && j.state == JobState::Queued)
        {
            g.jobs.swap_remove(pos);
            g.counters.jobs_freed += 1;
            g.counters.queued_cancelled += 1;
            return true;
        }
        false
    }

    pub fn take_event(&self, id: u64) -> TakeEventResult {
        let mut g = self.state.lock().unwrap_or_else(|e| e.into_inner());
        if g.closed {
            g.counters.takes_after_close += 1;
            return TakeEventResult::Closed;
        }
        if let Some(pos) = g.copies.iter().position(|c| c.id == id) {
            if let Some(copy) = g.copies.remove(pos) {
                g.counters.copies_freed += 1;
                return TakeEventResult::Found {
                    stream: copy.stream,
                    event: copy.event,
                };
            }
        }
        TakeEventResult::Gone
    }

    fn on_stream(&self, stream: usize, #[allow(unused_mut)] mut event: StreamEvent) {
        let post_fn: Option<Arc<dyn Fn(u64) + Send + Sync>>;
        let id: u64;
        #[cfg(feature = "test-hooks")]
        let (first_block_dir, capture_payload): (Option<PathBuf>, Option<String>);
        {
            let mut g = self.state.lock().unwrap_or_else(|e| e.into_inner());
            if g.closed {
                g.counters.callbacks_after_close += 1;
                return;
            }
            let is_data = !matches!(event, StreamEvent::Ended);
            if g.copies.len() >= MAX_COPIES && is_data {
                g.counters.copies_overflowed += 1;
                return;
            }
            #[cfg(feature = "test-hooks")]
            {
                if is_data && g.hooks.ended[stream] {
                    return;
                }
                if is_data {
                    g.hooks.seen[stream] += 1;
                    let seen = g.hooks.seen[stream];
                    if g.hooks.end_at[stream] > 0 && seen == g.hooks.end_at[stream] {
                        g.hooks.ended[stream] = true;
                        event = StreamEvent::Ended;
                    } else if g.hooks.corrupt_at[stream] > 0 && seen == g.hooks.corrupt_at[stream] {
                        event = StreamEvent::Corrupt("injected malformed payload".into());
                    }
                }
                let raw = match &event {
                    StreamEvent::ProcessedBlock { raw_json, .. } => raw_json.clone(),
                    StreamEvent::LibBlock { raw_json, .. } => raw_json.clone(),
                    StreamEvent::Ended | StreamEvent::Corrupt(_) => None,
                };
                first_block_dir = if stream == 0 && raw.is_some() && !g.hooks.block_captured {
                    g.hooks.block_captured = true;
                    g.hooks.state_dir.clone()
                } else {
                    None
                };
                capture_payload = raw;
            }
            id = NEXT_ID.fetch_add(1, Ordering::Relaxed);
            g.copies.push_back(EventCopy { id, stream, event });
            g.counters.copies_made += 1;
            #[cfg(feature = "test-hooks")]
            {
                g.hooks.last_copy_id = id;
            }
            post_fn = g.on_event.clone();
        }
        #[cfg(feature = "test-hooks")]
        {
            if let (Some(dir), Some(data)) = (first_block_dir, &capture_payload) {
                capture_first_block(&dir, data);
            }
            if let Some(ref data) = capture_payload {
                self.capture_text(
                    if stream == 1 {
                        "lib_event"
                    } else {
                        "processed_block"
                    },
                    data,
                );
            }
        }
        if let Some(f) = post_fn {
            f(id);
        }
    }

    #[cfg(feature = "test-hooks")]
    fn capture_text(&self, name: &str, data: &str) {
        let (dir, seq) = {
            let mut g = self.state.lock().unwrap_or_else(|e| e.into_inner());
            g.hooks.capture_seq += 1;
            (g.hooks.capture_dir.clone(), g.hooks.capture_seq)
        };
        if let Some(dir) = dir {
            let path = dir.join(format!("{seq:06}-{name}.json"));
            let tmp = tmp_of(&path);
            if std::fs::write(&tmp, data).is_ok() {
                let _ = std::fs::rename(&tmp, &path);
            }
        }
    }

    #[cfg(feature = "test-hooks")]
    fn capture_json(&self, name: &str, encode: impl FnOnce() -> Result<String, serde_json::Error>) {
        let has_dir = self
            .state
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .hooks
            .capture_dir
            .is_some();
        if has_dir {
            if let Ok(json) = encode() {
                self.capture_text(name, &json);
            }
        }
    }

    fn worker_loop(self: Arc<Self>, class: WorkerClass) {
        loop {
            let (id, req, node) = {
                let mut g = self.state.lock().unwrap_or_else(|e| e.into_inner());
                let pos = loop {
                    if g.closed {
                        return;
                    }
                    // Oldest queued job of `class` (smallest id).
                    let best = g
                        .jobs
                        .iter()
                        .enumerate()
                        .filter(|(_, j)| j.state == JobState::Queued && j.class == class)
                        .min_by_key(|(_, j)| j.id)
                        .map(|(idx, _)| idx);
                    if let Some(idx) = best {
                        break idx;
                    }
                    g = self.work_cv.wait(g).unwrap_or_else(|e| e.into_inner());
                };
                g.jobs[pos].state = JobState::Running;
                g.running += 1;
                let id = g.jobs[pos].id;
                let req = g.jobs[pos].request.take().unwrap();
                let node = g.node.clone();
                (id, req, node)
            };

            // A panic in a job must not end its worker: the call would stay
            // unanswered, and `destroy` would wait for `running` for ever. The
            // unwind drops the job's `node`, so the node still shuts down. The
            // panic hook has written the text to standard error; it is not
            // kept, since it could quote what the job held.
            let outcome =
                panic::catch_unwind(AssertUnwindSafe(|| self.execute_job(class, req, node)))
                    .unwrap_or_else(|_| JobOutcome {
                        result: Err(LibError::new(
                            STATUS_RUNTIME_ERROR,
                            "the call panicked (the text is on standard error)",
                        )),
                        call_ms: 0.0,
                        panicked: true,
                    });

            let post_fn = {
                let mut g = self.state.lock().unwrap_or_else(|e| e.into_inner());
                g.running -= 1;
                let mut post: Option<Arc<dyn Fn(u64) + Send + Sync>> = None;
                if let Some(pos) = g.jobs.iter().position(|j| j.id == id) {
                    if g.jobs[pos].state == JobState::Abandoned {
                        g.jobs.swap_remove(pos);
                        g.counters.jobs_freed += 1;
                        g.counters.abandoned_freed += 1;
                    } else {
                        g.jobs[pos].state = JobState::Done;
                        g.jobs[pos].outcome = Some(outcome);
                        #[cfg(feature = "test-hooks")]
                        {
                            g.hooks.last_job_id = id;
                        }
                        post = g.on_done.clone();
                    }
                }
                self.idle_cv.notify_all();
                post
            };

            if let Some(f) = post_fn {
                f(id);
            }
        }
    }

    fn execute_job(
        &self,
        class: WorkerClass,
        req: JobRequest,
        node: Option<Arc<NodeHandle>>,
    ) -> JobOutcome {
        if req.needs_node() && node.is_none() {
            return JobOutcome {
                result: Err(LibError::new(LBG_NO_NODE, "the node is not running")),
                call_ms: 0.0,
                panicked: false,
            };
        }

        #[cfg(feature = "test-hooks")]
        if class == WorkerClass::Long {
            let (slow, panics) = {
                let g = self.state.lock().unwrap_or_else(|e| e.into_inner());
                (g.hooks.long_slow_ms, g.hooks.panic_long)
            };
            if slow > 0 {
                thread::sleep(Duration::from_millis(u64::from(slow)));
            }
            assert!(!panics, "test hook: panic_job=long");
        }
        #[cfg(not(feature = "test-hooks"))]
        let _ = class;

        let t0 = Instant::now();
        let res = match req {
            JobRequest::Start {
                config_path,
                deployment_path,
            } => match node::start_lb_node(&config_path, deployment_path.as_deref()) {
                Ok(handle) => {
                    let mut g = self.state.lock().unwrap_or_else(|e| e.into_inner());
                    g.node = Some(Arc::new(handle));
                    Ok(JobPayload::Unit)
                }
                Err(e) => Err(e),
            },
            JobRequest::GenConfig { output, kms_file } => {
                node::generate_user_config(&output, &kms_file).map(|()| JobPayload::Unit)
            }
            JobRequest::PeerId { config_path } => {
                node::get_peer_id(&config_path).map(JobPayload::Text)
            }
            JobRequest::Cryptarchia => {
                node::get_cryptarchia_info(node.as_ref().unwrap()).map(JobPayload::Cryptarchia)
            }
            JobRequest::Network => {
                #[cfg(feature = "test-hooks")]
                {
                    let (slow, panics) = {
                        let g = self.state.lock().unwrap_or_else(|e| e.into_inner());
                        (g.hooks.network_slow_ms, g.hooks.panic_network)
                    };
                    if slow > 0 {
                        thread::sleep(Duration::from_millis(u64::from(slow)));
                    }
                    assert!(!panics, "test hook: panic_job=network");
                }
                node::get_network_info(node.as_ref().unwrap()).map(JobPayload::Network)
            }
            JobRequest::NodeInfo => {
                let n = node.as_ref().unwrap();
                match node::get_chain_id(n) {
                    Ok(chain_id) => match node::get_cryptarchia_info(n) {
                        Ok(_) => Ok(JobPayload::NodeInfo { chain_id }),
                        Err(e) => Err(e),
                    },
                    Err(e) => Err(e),
                }
            }
            JobRequest::SubscribeBlocks => {
                #[cfg(feature = "test-hooks")]
                {
                    let mut g = self.state.lock().unwrap_or_else(|e| e.into_inner());
                    if g.hooks.ended[0] {
                        g.hooks.ended[0] = false;
                        return JobOutcome {
                            result: Ok(JobPayload::Unit),
                            call_ms: t0.elapsed().as_secs_f64() * 1e3,
                            panicked: false,
                        };
                    }
                }
                node::subscribe_to_processed_blocks(node.as_ref().unwrap())
                    .map(|()| JobPayload::Unit)
            }
            JobRequest::SubscribeLib => {
                #[cfg(feature = "test-hooks")]
                {
                    let mut g = self.state.lock().unwrap_or_else(|e| e.into_inner());
                    if g.hooks.ended[1] {
                        g.hooks.ended[1] = false;
                        return JobOutcome {
                            result: Ok(JobPayload::Unit),
                            call_ms: t0.elapsed().as_secs_f64() * 1e3,
                            panicked: false,
                        };
                    }
                }
                node::subscribe_to_lib_blocks(node.as_ref().unwrap()).map(|()| JobPayload::Unit)
            }
            JobRequest::PowStartMining => {
                node::pow_start_mining(node.as_ref().unwrap()).map(|()| JobPayload::Unit)
            }
            JobRequest::PowStopMining => {
                node::pow_stop_mining(node.as_ref().unwrap()).map(|()| JobPayload::Unit)
            }
            JobRequest::ForkDigest => {
                let r = node::get_fork_digest(node.as_ref().unwrap());
                #[cfg(feature = "test-hooks")]
                if let Ok(ref fd) = r {
                    self.capture_text("fork_digest", &hex::encode(fd));
                }
                r.map(JobPayload::ForkDigest)
            }
            JobRequest::TimeInfo => {
                node::get_time_info(node.as_ref().unwrap()).map(JobPayload::TimeInfo)
            }
            JobRequest::DeploymentInfo {
                config_path,
                deployment_path,
            } => node::get_deployment_info(&config_path, deployment_path.as_deref())
                .map(JobPayload::DeploymentInfo),
            JobRequest::OpenMetrics { max_big } => {
                let r = node::get_open_metrics(node.as_ref().unwrap(), max_big);
                #[cfg(feature = "test-hooks")]
                if let Ok(ref s) = r {
                    self.capture_text("open_metrics", s);
                }
                r.map(JobPayload::Text)
            }
            JobRequest::Participate {
                config_path,
                output_dir,
            } => node::participate(&config_path, &output_dir).map(|()| JobPayload::Unit),
            JobRequest::KnownAddresses => {
                node::get_known_addresses(node.as_ref().unwrap()).map(JobPayload::KnownAddresses)
            }
            JobRequest::Balance { address, tip } => {
                node::get_balance(node.as_ref().unwrap(), &address, tip.as_ref())
                    .map(JobPayload::Balance)
            }
            JobRequest::WalletNotes { address, tip } => {
                node::get_wallet_notes(node.as_ref().unwrap(), &address, tip.as_ref())
                    .map(JobPayload::WalletNotes)
            }
            JobRequest::LeaderAgedNotes { tip } => {
                node::get_leader_aged_notes(node.as_ref().unwrap(), tip.as_ref())
                    .map(JobPayload::LeaderAgedNotes)
            }
            JobRequest::ClaimableVouchers { tip } => {
                node::get_claimable_vouchers(node.as_ref().unwrap(), tip.as_ref())
                    .map(JobPayload::ClaimableVouchers)
            }
            JobRequest::PowStatus => {
                node::pow_status(node.as_ref().unwrap()).map(JobPayload::PowStatus)
            }
            JobRequest::PowRewards => {
                node::pow_claimable_rewards(node.as_ref().unwrap()).map(JobPayload::PowRewards)
            }
            JobRequest::BlendRequirements => {
                node::blend_requirements(node.as_ref().unwrap()).map(JobPayload::BlendRequirements)
            }
            JobRequest::BlendRewards => {
                node::blend_rewards(node.as_ref().unwrap()).map(JobPayload::BlendRewards)
            }
            JobRequest::BlendStatus => {
                node::blend_status(node.as_ref().unwrap()).map(JobPayload::BlendStatus)
            }
            JobRequest::Block { header_id } => {
                let r = node::get_block(node.as_ref().unwrap(), &header_id);
                #[cfg(feature = "test-hooks")]
                if let Ok(ref b) = r {
                    self.capture_json("block", || serde_json::to_string(b));
                }
                r.map(|b| JobPayload::Block(Box::new(b)))
            }
            JobRequest::Transaction { tx_hash } => {
                let r = node::get_transaction(node.as_ref().unwrap(), &tx_hash);
                #[cfg(feature = "test-hooks")]
                if let Ok(ref tx) = r {
                    self.capture_json("transaction", || serde_json::to_string(tx));
                }
                r.map(|tx| JobPayload::Transaction(Box::new(tx)))
            }
            JobRequest::Blocks { from_slot, to_slot } => {
                let r = node::get_blocks(node.as_ref().unwrap(), from_slot, to_slot);
                #[cfg(feature = "test-hooks")]
                if let Ok(ref bs) = r {
                    self.capture_json("blocks", || serde_json::to_string(bs));
                }
                r.map(JobPayload::Blocks)
            }
            JobRequest::BlockEvents { header_id } => {
                let r = node::get_block_events(node.as_ref().unwrap(), &header_id);
                #[cfg(feature = "test-hooks")]
                if let Ok(ref evs) = r {
                    self.capture_json("block_events", || serde_json::to_string(evs));
                }
                r.map(JobPayload::BlockEvents)
            }
            JobRequest::ChannelState { channel_id } => {
                let r = node::get_channel_state(node.as_ref().unwrap(), &channel_id);
                #[cfg(feature = "test-hooks")]
                if let Ok(ref ch) = r {
                    self.capture_json("channel_state", || serde_json::to_string(ch));
                }
                r.map(|ch| JobPayload::ChannelState(Box::new(ch)))
            }
            JobRequest::TransactionTerms => node::public::transaction_terms(node.as_ref().unwrap())
                .map(|d| JobPayload::Terms(Box::new(d))),
            JobRequest::ChainEffects { from_slot, tip } => {
                node::public::chain_effects(node.as_ref().unwrap(), from_slot, tip, EFFECTS_BUDGET)
                    .map(JobPayload::Effects)
            }
            JobRequest::ChannelView { channel_id } => {
                node::public::channel_view(node.as_ref().unwrap(), &channel_id).map(
                    |(tip, channel)| JobPayload::ChannelView {
                        tip,
                        channel: Box::new(channel),
                    },
                )
            }
            JobRequest::RawTransaction { tx_hash, header_id } => {
                node::public::raw_transaction(node.as_ref().unwrap(), &tx_hash, header_id.as_ref())
                    .map(JobPayload::RawTransaction)
            }
            JobRequest::SendTransaction { limits, bytes } => {
                node::public::send_transaction(node.as_ref().unwrap(), &limits, &bytes)
                    .map(JobPayload::Sent)
            }
            JobRequest::BlendInfo => {
                let r = node::blend_info(node.as_ref().unwrap());
                #[cfg(feature = "test-hooks")]
                if let Ok(ref bi) = r {
                    self.capture_json("blend_info", || serde_json::to_string(bi));
                }
                r.map(JobPayload::BlendInfo)
            }
            JobRequest::Transfer {
                tip,
                change_pk,
                funding_pks,
                recipient_pk,
                amount,
            } => node::transfer_funds(
                node.as_ref().unwrap(),
                tip.as_ref(),
                &change_pk,
                &funding_pks,
                &recipient_pk,
                amount,
            )
            .map(JobPayload::Hash),
            JobRequest::Deposit {
                tip,
                channel_id,
                funding_pk,
                amount,
                metadata,
            } => node::channel_deposit(
                node.as_ref().unwrap(),
                tip.as_ref(),
                &channel_id,
                &funding_pk,
                amount,
                &metadata,
            )
            .map(JobPayload::Hash),
            JobRequest::DepositNotes {
                tip,
                channel_id,
                input_note_ids,
                metadata,
                change_pk,
                funding_pks,
                max_tx_fee,
            } => node::channel_deposit_with_notes(
                node.as_ref().unwrap(),
                tip.as_ref(),
                &channel_id,
                &input_note_ids,
                &metadata,
                &change_pk,
                &funding_pks,
                max_tx_fee,
            )
            .map(JobPayload::Hash),
            JobRequest::WalletFund { request } => match convert::to_fund_request(&request) {
                Ok(core_req) => {
                    let r = node::wallet_fund_tx(node.as_ref().unwrap(), core_req);
                    #[cfg(feature = "test-hooks")]
                    if let Ok(ref resp) = r {
                        self.capture_json("wallet_fund", || serde_json::to_string(resp));
                    }
                    r.map(|resp| JobPayload::FundedTx(Box::new(resp)))
                }
                Err(msg) => Err(LibError::new(STATUS_VALIDATION_ERROR, msg)),
            },
            JobRequest::SubmitTx { transaction } => match convert::to_core_transaction(&transaction) {
                Ok(core_tx) => node::submit_signed_transaction(node.as_ref().unwrap(), core_tx)
                    .map(JobPayload::Hash),
                Err(msg) => Err(LibError::new(STATUS_VALIDATION_ERROR, msg)),
            },
            JobRequest::LeaderClaim => {
                node::leader_claim(node.as_ref().unwrap()).map(JobPayload::Hash)
            }
            JobRequest::PowClaim { claim_address } => {
                node::pow_claim(node.as_ref().unwrap(), claim_address.as_ref())
                    .map(JobPayload::Hash)
            }
            JobRequest::BlendJoin {
                locator,
                service_note_id,
            } => node::blend_join_as_core_node(
                node.as_ref().unwrap(),
                &locator,
                service_note_id.as_ref(),
            )
            .map(JobPayload::Hash),
            JobRequest::BlendWithdraw => {
                #[cfg(feature = "test-hooks")]
                {
                    let stub = self
                        .state
                        .lock()
                        .unwrap_or_else(|e| e.into_inner())
                        .hooks
                        .withdraw_stub;
                    if let Some((tx_hash, unlocks_at_epoch)) = stub {
                        return JobOutcome {
                            result: Ok(JobPayload::Withdrawn {
                                tx_hash,
                                unlocks_at_epoch,
                            }),
                            call_ms: t0.elapsed().as_secs_f64() * 1e3,
                            panicked: false,
                        };
                    }
                }
                node::blend_withdraw(node.as_ref().unwrap()).map(|(tx_hash, unlocks_at_epoch)| {
                    JobPayload::Withdrawn {
                        tx_hash,
                        unlocks_at_epoch,
                    }
                })
            }
            JobRequest::WriteDurable { path, data } => match sys::write_durable(&path, &data) {
                Ok(()) => Ok(JobPayload::Unit),
                Err(msg) => Err(LibError::new(LBG_IO_ERROR, msg)),
            },
            JobRequest::GenerateKey {
                keystore_path,
                title,
                key_type,
            } => Ok(JobPayload::KeyResult(self.run_key_job(
                &keystore_path,
                &title,
                key_type,
                None,
            ))),
            JobRequest::AddPlacedKey {
                keystore_path,
                title,
                key_type,
                placed_path,
            } => Ok(JobPayload::KeyResult(self.run_key_job(
                &keystore_path,
                &title,
                key_type,
                Some(&placed_path),
            ))),
        };

        JobOutcome {
            result: res,
            call_ms: t0.elapsed().as_secs_f64() * 1e3,
            panicked: false,
        }
    }

    fn run_key_job(
        &self,
        ks: &std::path::Path,
        title: &str,
        key_type: u32,
        placed_path: Option<&std::path::Path>,
    ) -> KeyJobOutcome {
        let mut out = KeyJobOutcome {
            code: STATUS_OK,
            message: String::new(),
            made_id: String::new(),
            public_section: String::new(),
            file_left: false,
        };
        let tmp = tmp_of(ks);
        let Some(tmp_str) = tmp.to_str() else {
            out.code = LBG_IO_ERROR;
            out.message = "a key job's path is not UTF-8".into();
            return out;
        };

        // 1. Check title against existing keystore (zeroized automatically on drop).
        let old_bytes = match sys::read_whole_nofollow(ks, KEYSTORE_MAX) {
            Ok(b) => b,
            Err(e) => {
                out.code = LBG_IO_ERROR;
                out.message = format!("cannot read {}: {e}", ks.display());
                return out;
            }
        };
        let Ok(old_str) = std::str::from_utf8(&old_bytes) else {
            out.code = LBG_TRUNCATED;
            out.message = "the keystore is not UTF-8".into();
            return out;
        };
        let Some(sec) = extract_public_section(old_str) else {
            out.code = LBG_TRUNCATED;
            out.message = "the keystore has no public_keys section".into();
            return out;
        };
        if section_has(&sec, title) {
            out.code = LBG_KEY_TITLE_EXISTS;
            out.message = "the keystore holds that title".into();
            return out;
        }

        // 2. Placed key, if any.
        let placed = if let Some(pp) = placed_path {
            match sys::read_placed_key(pp) {
                Ok(pk) => {
                    out.file_left = true;
                    Some(pk)
                }
                Err(PlacedKeyError::Missing(msg)) => {
                    out.code = LBG_KEY_MISSING;
                    out.message = msg;
                    return out;
                }
                Err(PlacedKeyError::Unsafe { message, was_read }) => {
                    out.code = LBG_KEY_UNSAFE;
                    out.message = message;
                    out.file_left = was_read;
                    return out;
                }
                Err(PlacedKeyError::Malformed { message, was_read }) => {
                    out.code = LBG_KEY_MALFORMED;
                    out.message = message;
                    out.file_left = was_read;
                    return out;
                }
                Err(PlacedKeyError::Io { message, was_read }) => {
                    out.code = LBG_IO_ERROR;
                    out.message = message;
                    out.file_left = was_read;
                    return out;
                }
            }
        } else {
            None
        };

        // 3. Copy keystore to 0600 `<ks>.tmp`.
        if let Err(e) = sys::write_new_0600(&tmp, &old_bytes) {
            out.code = LBG_IO_ERROR;
            out.message = format!("cannot write {}: {e}", tmp.display());
            return out;
        }
        drop(old_bytes);

        // 4. Invoke library on copy (discarding library error text).
        if let Some(ref pk) = placed {
            if let Err(code) = node::add_key_in_file(tmp_str, key_type, &pk.hex, title) {
                let _ = std::fs::remove_file(&tmp);
                out.code = code;
                out.message = format!("the library refused the key method (code {code})");
                return out;
            }
        } else {
            match node::generate_key_in_file(tmp_str, key_type, title) {
                Ok(id) => out.made_id = id,
                Err(code) => {
                    let _ = std::fs::remove_file(&tmp);
                    out.code = code;
                    out.message = format!("the library refused the key method (code {code})");
                    return out;
                }
            }
        }

        #[cfg(feature = "test-hooks")]
        {
            let (pause_ms, mark_dir) = {
                let g = self.state.lock().unwrap_or_else(|e| e.into_inner());
                (g.hooks.key_pause_ms, g.hooks.state_dir.clone())
            };
            if pause_ms > 0 {
                if let Some(dir) = mark_dir {
                    let _ = std::fs::write(dir.join("lcn-test-hooks.key-paused"), "");
                }
                thread::sleep(Duration::from_millis(u64::from(pause_ms)));
            }
        }

        // 5. Flush copy, read back `public_keys:`, rename over keystore, sync directory.
        if let Err(e) = sys::flush_file_nofollow(&tmp) {
            let _ = std::fs::remove_file(&tmp);
            out.code = LBG_IO_ERROR;
            out.message = format!("cannot sync {}: {e}", tmp.display());
            return out;
        }
        let made_bytes = match sys::read_whole_nofollow(&tmp, KEYSTORE_MAX) {
            Ok(b) => b,
            Err(e) => {
                let _ = std::fs::remove_file(&tmp);
                out.code = LBG_IO_ERROR;
                out.message = format!("cannot read back {}: {e}", tmp.display());
                return out;
            }
        };
        let made_sec = std::str::from_utf8(&made_bytes)
            .ok()
            .and_then(extract_public_section);
        drop(made_bytes);
        let Some(made_sec) = made_sec else {
            let _ = std::fs::remove_file(&tmp);
            out.code = LBG_TRUNCATED;
            out.message = "the new keystore has no public_keys section".into();
            return out;
        };
        out.public_section = made_sec;

        if let Err(e) = sys::rename_file(&tmp, ks) {
            let _ = std::fs::remove_file(&tmp);
            out.public_section.clear();
            out.code = LBG_IO_ERROR;
            out.message = format!("cannot move into place {}: {e}", tmp.display());
            return out;
        }

        #[cfg(feature = "test-hooks")]
        let dir_fail = self
            .state
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .hooks
            .key_dir_fail;
        #[cfg(not(feature = "test-hooks"))]
        let dir_fail = 0;

        match sys::sync_dir_key_retry(ks, dir_fail) {
            Err(e) => {
                // In place, not known to be on the medium: placed file stays!
                out.code = LBG_KEY_NOT_SYNCED;
                out.message = format!(
                    "the new keystore is in place, its directory not synced: {e}"
                );
                return out;
            }
            Ok(Some(first_err)) => {
                out.message = format!(
                    "the keystore's directory was opened at the second try (the first: {first_err})"
                );
            }
            Ok(None) => {}
        }

        // 6. Erase and remove placed key file on full durable success.
        if let (Some(pp), Some(pk)) = (placed_path, placed) {
            match sys::remove_placed_key(pp, pk.identity) {
                Ok(()) => out.file_left = false,
                Err(msg) => {
                    out.message = msg;
                }
            }
        }
        out
    }

    pub fn destroy(self: &Arc<Self>) -> DestroyReport {
        let mut report = DestroyReport::default();
        let t0 = Instant::now();

        let node_arc: Option<Arc<NodeHandle>> = {
            let mut g = self.state.lock().unwrap_or_else(|e| e.into_inner());
            if g.closed {
                return report;
            }
            g.closed = true;
            g.on_done = None;
            g.on_event = None;

            let mut i = 0;
            while i < g.jobs.len() {
                match g.jobs[i].state {
                    JobState::Queued => {
                        g.jobs.swap_remove(i);
                        g.counters.jobs_freed += 1;
                        g.counters.queued_dropped += 1;
                    }
                    JobState::Running | JobState::Abandoned => {
                        g.jobs[i].state = JobState::Abandoned;
                        report.abandoned += 1;
                        i += 1;
                    }
                    JobState::Done => {
                        i += 1;
                    }
                }
            }
            self.work_cv.notify_all();
            while g.running > 0 {
                g = self.idle_cv.wait(g).unwrap_or_else(|e| e.into_inner());
            }
            g.node.take()
        };

        let t1 = Instant::now();

        // Shut down the inner node on this non-tokio thread.
        if let Some(arc_node) = node_arc {
            if let Ok(handle) = Arc::try_unwrap(arc_node) {
                if let Err(e) = node::shutdown_node(handle) {
                    report.shutdown_code = e.code;
                    report.shutdown_message = e.message;
                }
            }
        }

        let t2 = Instant::now();

        // Join all workers.
        let handles = std::mem::take(&mut *self.workers.lock().unwrap_or_else(|e| e.into_inner()));
        for h in handles {
            let _ = h.join();
        }

        // Uninstall global stream sink now that the node is stopped.
        node::install_stream_sink(None);

        #[cfg(feature = "test-hooks")]
        let (state_dir, last_job, last_copy): (Option<PathBuf>, u64, u64);

        {
            let mut g = self.state.lock().unwrap_or_else(|e| e.into_inner());
            let mut i = 0;
            while i < g.jobs.len() {
                if g.jobs[i].state == JobState::Done {
                    g.jobs.swap_remove(i);
                    g.counters.jobs_freed += 1;
                    g.counters.done_freed_at_destroy += 1;
                } else {
                    i += 1;
                }
            }
            g.jobs.clear();

            let dropped_copies = g.copies.len() as u64;
            g.copies.clear();
            g.counters.copies_freed += dropped_copies;
            g.counters.copies_freed_at_destroy += dropped_copies;

            report.counters = g.counters;
            #[cfg(feature = "test-hooks")]
            {
                state_dir = g.hooks.state_dir.clone();
                last_job = g.hooks.last_job_id;
                last_copy = g.hooks.last_copy_id;
            }
        }

        let t3 = Instant::now();
        report.wait_ms = (t1 - t0).as_secs_f64() * 1e3;
        report.shutdown_ms = (t2 - t1).as_secs_f64() * 1e3;
        report.join_ms = (t3 - t2).as_secs_f64() * 1e3;
        report.total_ms = (t3 - t0).as_secs_f64() * 1e3;

        // Release singleton so a subsequent instance can start in this process.
        {
            let mut live = SINGLETON.lock().unwrap_or_else(|e| e.into_inner());
            *live = false;
        }

        #[cfg(feature = "test-hooks")]
        {
            if let Some(ref dir) = state_dir {
                write_destroy_report(dir, &report);
            }
            let eng = Arc::clone(self);
            let _ = thread::Builder::new()
                .name("lbm-late-probe".into())
                .spawn(move || {
                    thread::sleep(Duration::from_millis(200));
                    let a = match eng.take(last_job) {
                        TakeResult::Found(_) => 1,
                        TakeResult::Gone => 0,
                        TakeResult::Closed => -1,
                    };
                    let b = match eng.take_event(last_copy) {
                        TakeEventResult::Found { .. } => 1,
                        TakeEventResult::Gone => 0,
                        TakeEventResult::Closed => -1,
                    };
                    if let Some(dir) = state_dir {
                        let path = dir.join("lcn-test-hooks.late");
                        let tmp = tmp_of(&path);
                        let line = format!("take={a} take_event={b}\n");
                        if std::fs::write(&tmp, line).is_ok() {
                            let _ = std::fs::rename(&tmp, &path);
                        }
                    }
                });
        }

        report
    }
}

#[cfg(feature = "test-hooks")]
fn capture_first_block(dir: &std::path::Path, data: &str) {
    let path = dir.join("lcn-test-hooks.first-block.json");
    let tmp = tmp_of(&path);
    if std::fs::write(&tmp, data).is_ok() {
        let _ = std::fs::rename(&tmp, &path);
    }
}

#[cfg(feature = "test-hooks")]
fn write_destroy_report(dir: &std::path::Path, r: &DestroyReport) {
    let c = &r.counters;
    let text = format!(
        "abandoned={} wait_ms={:.1} shutdown_ms={:.1} join_ms={:.1} total_ms={:.1} \
         shutdown_code={} jobs_made={} jobs_freed={} abandoned_freed={} \
         queued_cancelled={} done_freed_at_destroy={} queued_dropped={} \
         copies_made={} copies_freed={} copies_freed_at_destroy={} \
         copies_overflowed={} callbacks_after_close={} takes_after_close={} \
         long_refused={}\n",
        r.abandoned,
        r.wait_ms,
        r.shutdown_ms,
        r.join_ms,
        r.total_ms,
        r.shutdown_code,
        c.jobs_made,
        c.jobs_freed,
        c.abandoned_freed,
        c.queued_cancelled,
        c.done_freed_at_destroy,
        c.queued_dropped,
        c.copies_made,
        c.copies_freed,
        c.copies_freed_at_destroy,
        c.copies_overflowed,
        c.callbacks_after_close,
        c.takes_after_close,
        c.long_refused
    );
    let _ = std::fs::write(dir.join("lcn-test-hooks.report"), text);
}
