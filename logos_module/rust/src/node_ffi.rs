//! Safe Rust wrappers over `logos-blockchain-c`'s stock C-ABI entries
//! (exempt from `logos-rust-lint` via `--allow-file node_ffi.rs`).
//!
//! Calls `logos_blockchain::api::*` directly in-process (one Rust runtime, zero C glue),
//! copies every library-allocated value into owned Rust types, and frees the library's
//! allocations with the library's own free functions.
//! Never calls `show_config`.

#![allow(unsafe_code)]

use std::ffi::{CStr, CString, c_char};
use std::ptr;
use std::sync::Mutex;

use logos_blockchain::api;
use logos_blockchain::{
    LogosBlockchainNode, OperationStatus, OperationStatusCode, free_operation_status,
};

pub const STATUS_OK: i32 = OperationStatusCode::Ok as i32;
pub const STATUS_NOT_FOUND: i32 = OperationStatusCode::NotFound as i32;
pub const STATUS_NODE_STOPPED: i32 = OperationStatusCode::NodeStopped as i32;

pub const LBG_NO_NODE: i32 = -2;
pub const LBG_TRUNCATED: i32 = -3;
pub const LBG_TOO_LARGE: i32 = -5;
pub const LBG_IO_ERROR: i32 = -7;
pub const LBG_KEY_TITLE_EXISTS: i32 = -8;
pub const LBG_KEY_MISSING: i32 = -9;
pub const LBG_KEY_UNSAFE: i32 = -10;
pub const LBG_KEY_MALFORMED: i32 = -11;
pub const LBG_KEY_NOT_SYNCED: i32 = -12;

/// [IMPL] no `big` copy above 256 MiB.
pub const MAX_BIG_LIMIT: usize = 256 << 20;

/// Thread-safe handle to a running `LogosBlockchainNode`.
///
/// The library guarantees that `LogosBlockchainNode` may be accessed concurrently
/// from multiple non-tokio threads until `shutdown_node` is called once after all
/// calls have returned.
pub struct NodeHandle(*mut LogosBlockchainNode);

unsafe impl Send for NodeHandle {}
unsafe impl Sync for NodeHandle {}

impl NodeHandle {
    fn as_ptr(&self) -> *const LogosBlockchainNode {
        self.0 as *const LogosBlockchainNode
    }
}

#[derive(Clone, Debug)]
pub struct LibError {
    pub code: i32,
    pub message: String,
}

impl LibError {
    pub fn new(code: i32, message: impl Into<String>) -> Self {
        Self {
            code,
            message: message.into(),
        }
    }
}

pub type LibResult<T> = Result<T, LibError>;

fn take_status(st: OperationStatus) -> LibResult<()> {
    let code = st.code as i32;
    if st.code == OperationStatusCode::Ok {
        return Ok(());
    }
    let msg = if st.message.is_null() {
        String::new()
    } else {
        let s = unsafe { CStr::from_ptr(st.message) }
            .to_string_lossy()
            .into_owned();
        s
    };
    unsafe { free_operation_status(st) };
    Err(LibError::new(code, msg))
}

fn drop_status(st: OperationStatus) {
    if st.code != OperationStatusCode::Ok {
        unsafe { free_operation_status(st) };
    }
}

fn free_text(ptr: *mut c_char) {
    if !ptr.is_null() {
        drop_status(unsafe { api::free_cstring(ptr) });
    }
}

fn take_cstring_bounded(ptr: *mut c_char, max_len: Option<usize>) -> LibResult<String> {
    if ptr.is_null() {
        return Err(LibError::new(
            LBG_TRUNCATED,
            "the library answered no text",
        ));
    }
    let bytes = unsafe { CStr::from_ptr(ptr) }.to_bytes();
    let n = bytes.len();
    let too_big = max_len.is_some_and(|m| m > 0 && n > m) || n > MAX_BIG_LIMIT;
    let res = if too_big {
        Err(LibError::new(
            LBG_TOO_LARGE,
            format!("the library's answer is {n} bytes"),
        ))
    } else {
        match std::str::from_utf8(bytes) {
            Ok(s) => Ok(s.to_owned()),
            Err(_) => Err(LibError::new(
                LBG_TRUNCATED,
                "the library's answer is not UTF-8",
            )),
        }
    };
    free_text(ptr);
    res
}

fn to_cstring(s: &str) -> LibResult<CString> {
    CString::new(s).map_err(|_| LibError::new(LBG_TRUNCATED, "argument contains NUL"))
}

// --- Subscription callback routing ---------------------------------------------------

type StreamSink = Box<dyn Fn(usize, Option<String>) + Send + Sync + 'static>;
static STREAM_SINK: Mutex<Option<StreamSink>> = Mutex::new(None);

pub fn install_stream_sink(sink: Option<StreamSink>) {
    let mut g = STREAM_SINK.lock().unwrap_or_else(|e| e.into_inner());
    *g = sink;
}

extern "C" fn on_block_cb(data: *const c_char) {
    dispatch_stream(0, data);
}

extern "C" fn on_lib_cb(data: *const c_char) {
    dispatch_stream(1, data);
}

fn dispatch_stream(stream: usize, data: *const c_char) {
    let payload = if data.is_null() {
        None
    } else {
        Some(
            unsafe { CStr::from_ptr(data) }
                .to_string_lossy()
                .into_owned(),
        )
    };
    let g = STREAM_SINK.lock().unwrap_or_else(|e| e.into_inner());
    if let Some(sink) = g.as_ref() {
        sink(stream, payload);
    }
}

// --- Owned Rust copies of library structs --------------------------------------------

#[derive(Clone, Debug)]
pub struct CryptarchiaInfoData {
    pub tip: [u8; 32],
    pub lib: [u8; 32],
    pub slot: u64,
    pub lib_slot: u64,
    pub height: u64,
    pub mode: i32,
}

#[derive(Clone, Debug)]
pub struct NetworkInfoData {
    pub peers: u64,
    pub connections: u32,
    pub pending_connections: u32,
    pub discovered_peers: u64,
}

#[derive(Clone, Debug)]
pub struct EraTimingData {
    pub first_epoch: u32,
    pub slot_duration_ms: u64,
    pub slots_per_epoch: u64,
}

#[derive(Clone, Debug)]
pub struct TimeInfoData {
    pub genesis_time_unix: i64,
    pub current_slot: u64,
    pub current_epoch: u32,
    pub eras: Vec<EraTimingData>,
}

#[derive(Clone, Debug)]
pub struct DeploymentInfoData {
    pub chain_id: String,
    pub genesis_time: u32,
    pub node_version: String,
    pub blend: String,
    pub cryptarchia: String,
    pub kademlia: String,
    pub identify: String,
    pub chain_sync: String,
    pub mempool: String,
}

#[derive(Clone, Debug)]
pub struct WalletNoteData {
    pub id: [u8; 32],
    pub value: u64,
}

#[derive(Clone, Debug)]
pub struct WalletNotesData {
    pub tip: [u8; 32],
    pub notes: Vec<WalletNoteData>,
}

#[derive(Clone, Debug)]
pub struct LeaderAgedNoteData {
    pub id: [u8; 32],
    pub value: u64,
    pub public_key: [u8; 32],
}

#[derive(Clone, Debug)]
pub struct LeaderAgedNotesData {
    pub tip: [u8; 32],
    pub notes: Vec<LeaderAgedNoteData>,
    pub total_value: u64,
}

#[derive(Clone, Debug)]
pub struct ClaimableVoucherData {
    pub commitment: [u8; 32],
    pub nullifier: [u8; 32],
}

#[derive(Clone, Debug)]
pub struct ClaimableVouchersData {
    pub tip: [u8; 32],
    pub vouchers: Vec<ClaimableVoucherData>,
    pub reward_amount: u64,
    pub total_claimable: u64,
}

#[derive(Clone, Debug)]
pub struct PowClaimTargetData {
    pub public_key: [u8; 32],
    pub threshold: u64,
    pub balance: Option<u64>,
}

#[derive(Clone, Debug)]
pub struct PowStatusData {
    pub is_mining: bool,
    pub are_rewards_enabled: bool,
    pub is_armed: bool,
    pub tick: u64,
    pub tick_unit: i32,
    pub targets: Vec<PowClaimTargetData>,
}

#[derive(Clone, Debug)]
pub struct PowRewardsData {
    pub claimable_tickets: u64,
    pub slots_until_expiry: Vec<u64>,
}

#[derive(Clone, Debug)]
pub struct BlendRequirementsData {
    pub minimum_stake: u64,
    pub declaration_activation_delay_epochs: u32,
    pub withdrawal_unlock_delay_epochs: u32,
    pub inactivity_timeout_epochs: u32,
    pub minimum_network_size_for_rewards: u64,
}

#[derive(Clone, Debug)]
pub struct BlendRewardEstimateData {
    pub activity_epoch: u32,
    pub pool: u64,
    pub network_size: u64,
    pub network_proofs: u64,
    pub in_activity_epoch: bool,
    pub did_submit_proof: bool,
    pub is_premium: bool,
    pub estimated_reward: u64,
}

#[derive(Clone, Debug)]
pub struct BlendRewardsData {
    pub zk_id: [u8; 32],
    pub estimate: Option<BlendRewardEstimateData>,
}

#[derive(Clone, Debug)]
pub struct BlendDeclarationData {
    pub id: [u8; 32],
    pub provider_id: [u8; 32],
    pub locked_note_id: [u8; 32],
    pub locators: Vec<String>,
    pub zk_id: [u8; 32],
    pub created_epoch: u32,
    pub withdraw_at: Option<u32>,
    pub first_epoch_in_snapshot: u32,
}

#[derive(Clone, Debug)]
pub struct BlendActivityData {
    pub activity_epoch: Option<u32>,
    pub proof_state: i32,
    pub proof_reason: Option<i32>,
    pub last_active_epoch: u32,
    pub last_fee: Option<u64>,
}

#[derive(Clone, Debug)]
pub struct BlendCoreData {
    pub epoch_peers_total: u64,
    pub epoch_peers_healthy: u64,
    pub tokens_collected_in_current_epoch: u64,
}

#[derive(Clone, Debug)]
pub struct BlendStatusData {
    pub declaration_state: i32,
    pub current_epoch: u32,
    pub declaration: Option<BlendDeclarationData>,
    pub activity: Option<BlendActivityData>,
    pub core: Option<BlendCoreData>,
}

// --- Stock library wrappers ----------------------------------------------------------

pub fn get_build_version_info() -> LibResult<String> {
    let r = api::version::get_build_version_info();
    take_status(r.error)?;
    take_cstring_bounded(r.value, Some(4096))
}

pub fn generate_user_config(output: &str, kms_file: &str) -> LibResult<()> {
    let c_out = to_cstring(output)?;
    let c_kms = to_cstring(kms_file)?;
    let args = api::config::GenerateConfigArgs {
        initial_peers: ptr::null(),
        initial_peers_count: ptr::null(),
        output: c_out.as_ptr(),
        net_port: ptr::null(),
        blend_port: ptr::null(),
        http_addr: ptr::null(),
        external_address: ptr::null(),
        state_path: ptr::null(),
        storage_path: ptr::null(),
        logs_path: ptr::null(),
        skip_ibd: ptr::null(),
        log_filter: ptr::null(),
        kms_file: c_kms.as_ptr(),
    };
    let st = unsafe { api::config::generate_user_config(args) };
    take_status(st)
}

pub fn start_lb_node(config_path: &str, deployment_path: Option<&str>) -> LibResult<NodeHandle> {
    let c_cfg = to_cstring(config_path)?;
    let c_dep = match deployment_path {
        Some(p) if !p.is_empty() => Some(to_cstring(p)?),
        _ => None,
    };
    let dep_ptr = c_dep.as_ref().map_or(ptr::null(), |c| c.as_ptr());
    let r = unsafe { api::lifecycle::start_lb_node(c_cfg.as_ptr(), dep_ptr) };
    take_status(r.error)?;
    if r.value.is_null() {
        return Err(LibError::new(LBG_NO_NODE, "start_lb_node returned null"));
    }
    Ok(NodeHandle(r.value))
}

pub fn shutdown_node(handle: NodeHandle) -> LibResult<()> {
    let st = unsafe { api::lifecycle::shutdown_node(handle.0) };
    take_status(st)
}

pub fn get_peer_id(config_path: &str) -> LibResult<String> {
    let c_cfg = to_cstring(config_path)?;
    let r = unsafe { api::peer::get_peer_id(c_cfg.as_ptr()) };
    take_status(r.error)?;
    let s = take_cstring_bounded(r.value, Some(128))?;
    Ok(s)
}

pub fn get_chain_id(node: &NodeHandle) -> LibResult<String> {
    let r = unsafe { api::chain::get_chain_id(node.as_ptr()) };
    take_status(r.error)?;
    take_cstring_bounded(r.value, Some(256))
}

pub fn get_cryptarchia_info(node: &NodeHandle) -> LibResult<CryptarchiaInfoData> {
    let r = unsafe { api::cryptarchia::get_cryptarchia_info(node.as_ptr()) };
    take_status(r.error)?;
    if r.value.is_null() {
        return Err(LibError::new(
            LBG_TRUNCATED,
            "get_cryptarchia_info returned null",
        ));
    }
    let v = unsafe { &*r.value };
    let out = CryptarchiaInfoData {
        tip: v.tip,
        lib: v.lib,
        slot: v.slot,
        lib_slot: v.lib_slot,
        height: v.height,
        mode: unsafe { *ptr::from_ref(&v.mode).cast::<i32>() },
    };
    drop_status(unsafe { api::cryptarchia::free_cryptarchia_info(r.value) });
    Ok(out)
}

pub fn get_network_info(node: &NodeHandle) -> LibResult<NetworkInfoData> {
    let r = unsafe { api::network::get_network_info(node.as_ptr()) };
    take_status(r.error)?;
    Ok(NetworkInfoData {
        peers: r.value.n_peers as u64,
        connections: r.value.n_connections,
        pending_connections: r.value.n_pending_connections,
        discovered_peers: r.value.n_discovered_peers as u64,
    })
}

pub fn subscribe_to_processed_blocks(node: &NodeHandle) -> LibResult<()> {
    let st = unsafe { api::subscriptions::subscribe_to_processed_blocks(node.as_ptr(), Some(on_block_cb)) };
    take_status(st)
}

pub fn subscribe_to_lib_blocks(node: &NodeHandle) -> LibResult<()> {
    let st = unsafe { api::subscriptions::subscribe_to_lib_blocks(node.as_ptr(), Some(on_lib_cb)) };
    take_status(st)
}

pub fn pow_start_mining(node: &NodeHandle) -> LibResult<()> {
    let st = unsafe { api::pow::pow_start_mining(node.as_ptr()) };
    take_status(st)
}

pub fn get_fork_digest(node: &NodeHandle, max_big: usize) -> LibResult<String> {
    let r = unsafe { api::chain::get_fork_digest(node.as_ptr()) };
    take_status(r.error)?;
    take_cstring_bounded(r.value, Some(max_big))
}

pub fn get_time_info(node: &NodeHandle) -> LibResult<TimeInfoData> {
    let r = unsafe { api::time::get_time_info(node.as_ptr()) };
    take_status(r.error)?;
    if r.value.is_null() {
        return Err(LibError::new(LBG_TRUNCATED, "get_time_info returned null"));
    }
    let v = unsafe { &*r.value };
    let mut eras = Vec::with_capacity(v.era_timings_len);
    if v.era_timings_len > 0 && !v.era_timings.is_null() {
        let slice = unsafe { std::slice::from_raw_parts(v.era_timings, v.era_timings_len) };
        for e in slice {
            eras.push(EraTimingData {
                first_epoch: e.first_epoch,
                slot_duration_ms: e.slot_duration_ms,
                slots_per_epoch: e.slots_per_epoch,
            });
        }
    }
    let out = TimeInfoData {
        genesis_time_unix: v.genesis_time_unix,
        current_slot: v.current_slot,
        current_epoch: v.current_epoch,
        eras,
    };
    drop_status(unsafe { api::time::free_time_info(r.value) });
    Ok(out)
}

pub fn get_deployment_info(
    config_path: &str,
    deployment_path: Option<&str>,
) -> LibResult<DeploymentInfoData> {
    let c_cfg = to_cstring(config_path)?;
    let c_dep = match deployment_path {
        Some(p) if !p.is_empty() => Some(to_cstring(p)?),
        _ => None,
    };
    let dep_ptr = c_dep.as_ref().map_or(ptr::null(), |c| c.as_ptr());
    let r = unsafe { api::deployment::get_deployment_info(c_cfg.as_ptr(), dep_ptr) };
    take_status(r.error)?;
    if r.value.is_null() {
        return Err(LibError::new(
            LBG_TRUNCATED,
            "get_deployment_info returned null",
        ));
    }
    let d = unsafe { &*r.value };
    let read_str = |p: *mut c_char| -> LibResult<String> {
        if p.is_null() {
            return Err(LibError::new(
                LBG_TRUNCATED,
                "the library answered no text",
            ));
        }
        std::str::from_utf8(unsafe { CStr::from_ptr(p) }.to_bytes())
            .map(str::to_owned)
            .map_err(|_| LibError::new(LBG_TRUNCATED, "deployment text is not UTF-8"))
    };
    let out = (|| -> LibResult<DeploymentInfoData> {
        Ok(DeploymentInfoData {
            chain_id: read_str(d.chain_id)?,
            genesis_time: d.genesis_time,
            node_version: read_str(d.node_version)?,
            blend: read_str(d.protocol_names.blend)?,
            cryptarchia: read_str(d.protocol_names.cryptarchia)?,
            kademlia: read_str(d.protocol_names.kademlia)?,
            identify: read_str(d.protocol_names.identify)?,
            chain_sync: read_str(d.protocol_names.chain_sync)?,
            mempool: read_str(d.protocol_names.mempool)?,
        })
    })();
    drop_status(unsafe { api::deployment::free_deployment_info(r.value) });
    out
}

pub fn get_open_metrics(node: &NodeHandle, max_big: usize) -> LibResult<String> {
    let r = unsafe { api::metrics::get_open_metrics(node.as_ptr()) };
    take_status(r.error)?;
    take_cstring_bounded(r.value, Some(max_big))
}

pub fn participate(config_path: &str, output_dir: &str) -> LibResult<()> {
    let c_cfg = to_cstring(config_path)?;
    let c_dir = to_cstring(output_dir)?;
    let st = unsafe {
        api::config::participate(c_cfg.as_ptr(), c_dir.as_ptr(), ptr::null(), ptr::null())
    };
    take_status(st)
}

pub fn get_known_addresses(node: &NodeHandle) -> LibResult<Vec<[u8; 32]>> {
    let r = unsafe { api::wallet::get_known_addresses(node.as_ptr()) };
    take_status(r.error)?;
    let mut out = Vec::with_capacity(r.value.len);
    if r.value.len > 0 && !r.value.addresses.is_null() {
        let ptrs = unsafe { std::slice::from_raw_parts(r.value.addresses, r.value.len) };
        for &p in ptrs {
            if p.is_null() {
                drop_status(unsafe { api::wallet::free_known_addresses(r.value) });
                return Err(LibError::new(LBG_TRUNCATED, "null address pointer"));
            }
            let mut k = [0u8; 32];
            unsafe { ptr::copy_nonoverlapping(p, k.as_mut_ptr(), 32) };
            out.push(k);
        }
    }
    drop_status(unsafe { api::wallet::free_known_addresses(r.value) });
    Ok(out)
}

pub fn get_balance(node: &NodeHandle, address: &[u8; 32], tip: Option<&[u8; 32]>) -> LibResult<u64> {
    let tip_ptr = tip.map_or(ptr::null(), |t| t as *const [u8; 32]);
    let r = unsafe { api::wallet::get_balance(node.as_ptr(), address.as_ptr(), tip_ptr) };
    take_status(r.error)?;
    Ok(r.value)
}

pub fn get_wallet_notes(
    node: &NodeHandle,
    address: &[u8; 32],
    tip: Option<&[u8; 32]>,
) -> LibResult<WalletNotesData> {
    let tip_ptr = tip.map_or(ptr::null(), |t| t as *const [u8; 32]);
    let r = unsafe { api::wallet::get_wallet_notes(node.as_ptr(), address.as_ptr(), tip_ptr) };
    take_status(r.error)?;
    let mut notes = Vec::with_capacity(r.value.len);
    if r.value.len > 0 && !r.value.notes.is_null() {
        let slice = unsafe { std::slice::from_raw_parts(r.value.notes, r.value.len) };
        for n in slice {
            notes.push(WalletNoteData {
                id: n.id,
                value: n.value,
            });
        }
    }
    let out = WalletNotesData {
        tip: r.value.tip,
        notes,
    };
    drop_status(unsafe { api::wallet::free_wallet_notes(r.value) });
    Ok(out)
}

pub fn get_leader_aged_notes(
    node: &NodeHandle,
    tip: Option<&[u8; 32]>,
) -> LibResult<LeaderAgedNotesData> {
    let tip_ptr = tip.map_or(ptr::null(), |t| t as *const [u8; 32]);
    let r = unsafe { api::wallet::get_leader_aged_notes(node.as_ptr(), tip_ptr) };
    take_status(r.error)?;
    let mut notes = Vec::with_capacity(r.value.len);
    if r.value.len > 0 && !r.value.notes.is_null() {
        let slice = unsafe { std::slice::from_raw_parts(r.value.notes, r.value.len) };
        for n in slice {
            notes.push(LeaderAgedNoteData {
                id: n.id,
                value: n.value,
                public_key: n.public_key,
            });
        }
    }
    let out = LeaderAgedNotesData {
        tip: r.value.tip,
        notes,
        total_value: r.value.total_value,
    };
    drop_status(unsafe { api::wallet::free_leader_aged_notes(r.value) });
    Ok(out)
}

pub fn get_claimable_vouchers(
    node: &NodeHandle,
    tip: Option<&[u8; 32]>,
) -> LibResult<ClaimableVouchersData> {
    let tip_ptr = tip.map_or(ptr::null(), |t| t as *const [u8; 32]);
    let r = unsafe { api::wallet::get_claimable_vouchers(node.as_ptr(), tip_ptr) };
    take_status(r.error)?;
    let mut vouchers = Vec::with_capacity(r.value.len);
    if r.value.len > 0 && !r.value.vouchers.is_null() {
        let slice = unsafe { std::slice::from_raw_parts(r.value.vouchers, r.value.len) };
        for v in slice {
            vouchers.push(ClaimableVoucherData {
                commitment: v.commitment,
                nullifier: v.nullifier,
            });
        }
    }
    let out = ClaimableVouchersData {
        tip: r.value.tip,
        vouchers,
        reward_amount: r.value.reward_amount,
        total_claimable: r.value.total_claimable,
    };
    drop_status(unsafe { api::wallet::free_claimable_vouchers(r.value) });
    Ok(out)
}

pub fn pow_status(node: &NodeHandle) -> LibResult<PowStatusData> {
    let r = unsafe { api::pow::pow_status(node.as_ptr()) };
    take_status(r.error)?;
    let mut targets = Vec::with_capacity(r.value.auto_claim.targets_len);
    if r.value.auto_claim.targets_len > 0 && !r.value.auto_claim.targets.is_null() {
        let slice = unsafe {
            std::slice::from_raw_parts(r.value.auto_claim.targets, r.value.auto_claim.targets_len)
        };
        for t in slice {
            targets.push(PowClaimTargetData {
                public_key: t.public_key,
                threshold: t.threshold,
                balance: if t.balance.is_some {
                    Some(t.balance.value)
                } else {
                    None
                },
            });
        }
    }
    let out = PowStatusData {
        is_mining: r.value.is_mining,
        are_rewards_enabled: r.value.are_rewards_enabled,
        is_armed: r.value.auto_claim.is_armed,
        tick: r.value.auto_claim.tick,
        tick_unit: unsafe { *ptr::from_ref(&r.value.auto_claim.tick_unit).cast::<i32>() },
        targets,
    };
    drop_status(unsafe { api::pow::free_pow_status(r.value) });
    Ok(out)
}

pub fn pow_claimable_rewards(node: &NodeHandle) -> LibResult<PowRewardsData> {
    let r = unsafe { api::pow::pow_claimable_rewards(node.as_ptr()) };
    take_status(r.error)?;
    let mut slots = Vec::with_capacity(r.value.len);
    if r.value.len > 0 && !r.value.slots_until_expiry.is_null() {
        let slice =
            unsafe { std::slice::from_raw_parts(r.value.slots_until_expiry, r.value.len) };
        slots.extend_from_slice(slice);
    }
    let out = PowRewardsData {
        claimable_tickets: r.value.claimable_tickets as u64,
        slots_until_expiry: slots,
    };
    drop_status(unsafe { api::pow::free_pow_claimable_rewards(r.value) });
    Ok(out)
}

pub fn blend_requirements(node: &NodeHandle) -> LibResult<BlendRequirementsData> {
    let r = unsafe { api::blend::blend_requirements(node.as_ptr()) };
    take_status(r.error)?;
    Ok(BlendRequirementsData {
        minimum_stake: r.value.minimum_stake,
        declaration_activation_delay_epochs: r.value.declaration_activation_delay_epochs,
        withdrawal_unlock_delay_epochs: r.value.withdrawal_unlock_delay_epochs,
        inactivity_timeout_epochs: r.value.inactivity_timeout_epochs,
        minimum_network_size_for_rewards: r.value.minimum_network_size_for_rewards,
    })
}

pub fn blend_rewards(node: &NodeHandle) -> LibResult<BlendRewardsData> {
    let r = unsafe { api::blend::blend_rewards(node.as_ptr()) };
    take_status(r.error)?;
    let estimate = if r.value.estimate.is_some {
        let e = &r.value.estimate.value;
        Some(BlendRewardEstimateData {
            activity_epoch: e.activity_epoch,
            pool: e.pool,
            network_size: e.network.size,
            network_proofs: e.network.proofs,
            in_activity_epoch: e.in_activity_epoch,
            did_submit_proof: e.did_submit_proof,
            is_premium: e.is_premium,
            estimated_reward: e.estimated_reward,
        })
    } else {
        None
    };
    Ok(BlendRewardsData {
        zk_id: r.value.zk_id,
        estimate,
    })
}

pub fn blend_status(node: &NodeHandle) -> LibResult<BlendStatusData> {
    let r = unsafe { api::blend::blend_status(node.as_ptr()) };
    take_status(r.error)?;
    let declaration = if r.value.sdp.declaration.is_some {
        let d = &r.value.sdp.declaration.value;
        let mut locators = Vec::with_capacity(d.declaration.locators.len);
        if d.declaration.locators.len > 0 && !d.declaration.locators.locators.is_null() {
            let ptrs = unsafe {
                std::slice::from_raw_parts(
                    d.declaration.locators.locators,
                    d.declaration.locators.len,
                )
            };
            for &p in ptrs {
                if p.is_null() {
                    locators.push(String::new());
                } else {
                    match std::str::from_utf8(unsafe { CStr::from_ptr(p) }.to_bytes()) {
                        Ok(s) => locators.push(s.to_owned()),
                        Err(_) => {
                            drop_status(unsafe { api::blend::free_blend_status(r.value) });
                            return Err(LibError::new(LBG_TRUNCATED, "locator is not UTF-8"));
                        }
                    }
                }
            }
        }
        Some(BlendDeclarationData {
            id: d.id.0,
            provider_id: d.declaration.provider_id,
            locked_note_id: d.declaration.locked_note_id,
            locators,
            zk_id: d.declaration.zk_id,
            created_epoch: d.declaration.created_epoch,
            withdraw_at: if d.declaration.withdraw_at.is_some {
                Some(d.declaration.withdraw_at.value)
            } else {
                None
            },
            first_epoch_in_snapshot: d.first_epoch_in_snapshot,
        })
    } else {
        None
    };
    let activity = if r.value.sdp.activity.is_some {
        let a = &r.value.sdp.activity.value;
        Some(BlendActivityData {
            activity_epoch: if a.activity_epoch.is_some {
                Some(a.activity_epoch.value)
            } else {
                None
            },
            proof_state: unsafe { *ptr::from_ref(&a.proof_state.kind).cast::<i32>() },
            proof_reason: if a.proof_state.reason.is_some {
                Some(unsafe { *ptr::from_ref(&a.proof_state.reason.value).cast::<i32>() })
            } else {
                None
            },
            last_active_epoch: a.last_active_epoch,
            last_fee: if a.last_fee.is_some {
                Some(a.last_fee.value)
            } else {
                None
            },
        })
    } else {
        None
    };
    let core = if r.value.core.is_some {
        let c = &r.value.core.value;
        Some(BlendCoreData {
            epoch_peers_total: c.epoch_peers.total as u64,
            epoch_peers_healthy: c.epoch_peers.healthy as u64,
            tokens_collected_in_current_epoch: c.tokens_collected_in_current_epoch as u64,
        })
    } else {
        None
    };
    let out = BlendStatusData {
        declaration_state: unsafe { *ptr::from_ref(&r.value.sdp.declaration_state).cast::<i32>() },
        current_epoch: r.value.sdp.current_epoch,
        declaration,
        activity,
        core,
    };
    drop_status(unsafe { api::blend::free_blend_status(r.value) });
    Ok(out)
}

pub fn get_block(node: &NodeHandle, header_id: &[u8; 32], max_big: usize) -> LibResult<String> {
    let r = unsafe { api::storage::get_block(node.as_ptr(), header_id as *const [u8; 32]) };
    take_status(r.error)?;
    take_cstring_bounded(r.value, Some(max_big))
}

pub fn get_transaction(node: &NodeHandle, tx_hash: &[u8; 32], max_big: usize) -> LibResult<String> {
    let r = unsafe { api::storage::get_transaction(node.as_ptr(), tx_hash as *const [u8; 32]) };
    take_status(r.error)?;
    take_cstring_bounded(r.value, Some(max_big))
}

pub fn get_blocks(
    node: &NodeHandle,
    from_slot: u64,
    to_slot: u64,
    max_big: usize,
) -> LibResult<String> {
    let r = unsafe { api::storage::get_blocks(node.as_ptr(), from_slot, to_slot) };
    take_status(r.error)?;
    take_cstring_bounded(r.value, Some(max_big))
}

pub fn get_block_events(
    node: &NodeHandle,
    header_id: &[u8; 32],
    max_big: usize,
) -> LibResult<String> {
    let r = unsafe { api::cryptarchia::get_block_events(node.as_ptr(), header_id as *const [u8; 32]) };
    take_status(r.error)?;
    take_cstring_bounded(r.value, Some(max_big))
}

pub fn get_channel_state(
    node: &NodeHandle,
    channel_id: &[u8; 32],
    max_big: usize,
) -> LibResult<String> {
    let r = unsafe { api::channel::get_channel_state(node.as_ptr(), channel_id.as_ptr()) };
    take_status(r.error)?;
    take_cstring_bounded(r.value, Some(max_big))
}

pub fn blend_info(node: &NodeHandle, max_big: usize) -> LibResult<String> {
    let r = unsafe { api::blend::blend_info(node.as_ptr()) };
    take_status(r.error)?;
    take_cstring_bounded(r.value, Some(max_big))
}

// --- Spends --------------------------------------------------------------------------

pub fn transfer_funds(
    node: &NodeHandle,
    tip: Option<&[u8; 32]>,
    change_public_key: &[u8; 32],
    funding_public_keys: &[[u8; 32]],
    recipient_public_key: &[u8; 32],
    amount: u64,
) -> LibResult<[u8; 32]> {
    let key_ptrs: Vec<*const u8> = funding_public_keys.iter().map(|k| k.as_ptr()).collect();
    let args = api::wallet::TransferFundsArguments {
        optional_tip: tip.map_or(ptr::null(), |t| t as *const [u8; 32]),
        change_public_key: change_public_key.as_ptr(),
        funding_public_keys: key_ptrs.as_ptr(),
        funding_public_keys_len: key_ptrs.len(),
        recipient_public_key: recipient_public_key.as_ptr(),
        amount,
    };
    let r = unsafe { api::wallet::transfer_funds(node.as_ptr(), &args) };
    take_status(r.error)?;
    Ok(r.value)
}

pub fn channel_deposit(
    node: &NodeHandle,
    tip: Option<&[u8; 32]>,
    channel_id: &[u8; 32],
    funding_public_key: &[u8; 32],
    amount: u64,
    metadata: &[u8],
) -> LibResult<[u8; 32]> {
    let args = api::wallet::ChannelDepositArguments {
        optional_tip: tip.map_or(ptr::null(), |t| t as *const [u8; 32]),
        channel_id: channel_id.as_ptr(),
        funding_public_key: funding_public_key.as_ptr(),
        amount,
        metadata: if metadata.is_empty() {
            ptr::null()
        } else {
            metadata.as_ptr()
        },
        metadata_len: metadata.len(),
    };
    let r = unsafe { api::wallet::channel_deposit(node.as_ptr(), &args) };
    take_status(r.error)?;
    Ok(r.value)
}

#[allow(clippy::too_many_arguments)]
pub fn channel_deposit_with_notes(
    node: &NodeHandle,
    tip: Option<&[u8; 32]>,
    channel_id: &[u8; 32],
    input_note_ids: &[[u8; 32]],
    metadata: &[u8],
    change_public_key: &[u8; 32],
    funding_public_keys: &[[u8; 32]],
    max_tx_fee: u64,
) -> LibResult<[u8; 32]> {
    let key_ptrs: Vec<*const u8> = funding_public_keys.iter().map(|k| k.as_ptr()).collect();
    let args = api::wallet::ChannelDepositWithNotesArguments {
        optional_tip: tip.map_or(ptr::null(), |t| t as *const [u8; 32]),
        channel_id: channel_id.as_ptr(),
        input_note_ids: input_note_ids.as_ptr(),
        input_note_ids_len: input_note_ids.len(),
        metadata: if metadata.is_empty() {
            ptr::null()
        } else {
            metadata.as_ptr()
        },
        metadata_len: metadata.len(),
        change_public_key: change_public_key.as_ptr(),
        funding_public_keys: key_ptrs.as_ptr(),
        funding_public_keys_len: key_ptrs.len(),
        max_tx_fee,
    };
    let r = unsafe { api::wallet::channel_deposit_with_notes(node.as_ptr(), &args) };
    take_status(r.error)?;
    Ok(r.value)
}

pub fn wallet_fund_tx(node: &NodeHandle, request_json: &str, max_big: usize) -> LibResult<String> {
    let c_req = to_cstring(request_json)?;
    let r = unsafe { api::wallet::wallet_fund_tx(node.as_ptr(), c_req.as_ptr()) };
    take_status(r.error)?;
    take_cstring_bounded(r.value, Some(max_big))
}

pub fn submit_signed_transaction(node: &NodeHandle, tx_json: &str) -> LibResult<[u8; 32]> {
    let c_tx = to_cstring(tx_json)?;
    let r = unsafe { api::wallet::submit_signed_transaction(node.as_ptr(), c_tx.as_ptr()) };
    take_status(r.error)?;
    Ok(r.value)
}

pub fn leader_claim(node: &NodeHandle) -> LibResult<[u8; 32]> {
    let r = unsafe { api::leader::leader_claim(node.as_ptr()) };
    take_status(r.error)?;
    Ok(r.value)
}

pub fn pow_claim(node: &NodeHandle, claim_address: Option<&[u8; 32]>) -> LibResult<[u8; 32]> {
    let ptr = claim_address.map_or(ptr::null(), |a| a.as_ptr());
    let r = unsafe { api::pow::pow_claim(node.as_ptr(), ptr) };
    take_status(r.error)?;
    Ok(r.value)
}

pub fn blend_join_as_core_node(
    node: &NodeHandle,
    locator: &str,
    service_note_id: Option<&[u8; 32]>,
) -> LibResult<[u8; 32]> {
    let c_loc = to_cstring(locator)?;
    let note_ptr = service_note_id.map_or(ptr::null(), |n| n.as_ptr());
    let r = unsafe { api::blend::blend_join_as_core_node(node.as_ptr(), c_loc.as_ptr(), note_ptr) };
    take_status(r.error)?;
    Ok(r.value.0)
}

pub fn blend_withdraw(node: &NodeHandle) -> LibResult<([u8; 32], u32)> {
    let r = unsafe { api::blend::blend_withdraw(node.as_ptr()) };
    take_status(r.error)?;
    Ok((r.value.tx_hash, r.value.unlocks_at_epoch))
}

// --- Keys (no node needed; library error text is discarded so keystore is never quoted) ---

pub fn generate_key_in_file(keystore_tmp: &str, key_type: u32, title: &str) -> Result<String, i32> {
    let c_ks = CString::new(keystore_tmp).map_err(|_| LBG_IO_ERROR)?;
    let c_title = CString::new(title).map_err(|_| LBG_IO_ERROR)?;
    let r = unsafe { api::keys::generate_key(c_ks.as_ptr(), key_type, c_title.as_ptr()) };
    if r.error.code != OperationStatusCode::Ok {
        let code = r.error.code as i32;
        unsafe { free_operation_status(r.error) };
        return Err(code);
    }
    match take_cstring_bounded(r.value, Some(256)) {
        Ok(s) => Ok(s),
        Err(e) => Err(e.code),
    }
}

pub fn add_key_in_file(
    keystore_tmp: &str,
    key_type: u32,
    hex_secret: &str,
    title: &str,
) -> Result<(), i32> {
    let c_ks = CString::new(keystore_tmp).map_err(|_| LBG_IO_ERROR)?;
    let c_hex = CString::new(hex_secret).map_err(|_| LBG_IO_ERROR)?;
    let c_title = CString::new(title).map_err(|_| LBG_IO_ERROR)?;
    let st = unsafe {
        api::keys::add_key(c_ks.as_ptr(), key_type, c_hex.as_ptr(), c_title.as_ptr())
    };
    if st.code != OperationStatusCode::Ok {
        let code = st.code as i32;
        unsafe { free_operation_status(st) };
        return Err(code);
    }
    Ok(())
}
