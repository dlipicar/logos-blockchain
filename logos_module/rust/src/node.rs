//! Pure-safe Rust integration over the workspace's internal `lb-*` crates.
//!
//! Zero `unsafe` code: calls `lb-node`, `overwatch`, `lb-api-service`,
//! `lb-wallet-service`, `lb-chain-service`, `lb-blend-service`, `lb-sdp-service`,
//! `lb-pow-service`, `lb-time-service`, `lb-tracing-service`, and `lb-version`
//! directly in-process without going through `logos-blockchain-c` or C-ABI/JSON
//! round-tripping. Never calls `show_config`.

use std::any::Any;
use std::panic::{self, AssertUnwindSafe};
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::time::{Duration, Instant};

use futures::StreamExt as _;
use lb_api_service::http::{
    blend::{self as api_blend, JoinError, blend_join_network},
    consensus::cryptarchia_info,
    libp2p::libp2p_info,
    mantle::{self as api_mantle, BlockWithChainState},
    mempool,
    pow as api_pow,
};
use lb_blend_service::message::NetworkInfo as BlendNetworkInfo;
use lb_chain_broadcast_service::BlockInfo as LibBlockInfo;
use lb_chain_leader_service::api::ChainLeaderSerivceApi;
use lb_chain_service::{
    BlendRewards as CoreBlendRewards, CryptarchiaInfo as CoreCryptarchiaInfo, Epoch,
    PhaseTag, State as CoreChainState, api::ApiError as ChainApiError,
    api::CryptarchiaServiceApi,
};
use lb_core::{
    block::Block as CoreBlock,
    era::{Era, ForkDigest},
    events::Events as CoreEvents,
    header::HeaderId as CoreHeaderId,
    mantle::{
        Note, NoteId as CoreNoteId, Op, OpProof, SignedOps,
        channel::ChannelState as CoreChannelState,
        gas::GasCost,
        ledger::{BoundedInputs, Inputs, Outputs, verification_mode::StandardMode},
        ops::{
            channel::{
                ChannelId,
                deposit::{DepositOp, Metadata},
            },
            transfer::TransferOp,
        },
        traits::Hashable,
        transactions::{
            MantleTxBuilder, OpProofs, Ops,
            states::{Preverified, Unverified},
        },
    },
    sdp::{
        DeclarationId, Locator, SNAPSHOT_FINALIZATION_DELAY, ServiceType, WITHDRAWAL_UNLOCK_DELAY,
    },
};
use lb_groth16::{fr_from_bytes, fr_to_bytes};
use lb_http_api_common::bodies::wallet::fund::{WalletFundRequestBody, WalletFundResponseBody};
use lb_key_management_system_keys::keys::{
    Ed25519Key, Key, UnsecuredEd25519Key, ZkKey, ZkPublicKey,
};
use lb_libp2p::protocol_name::ProtocolScope;
use lb_node::{
    PoWService, RuntimeServiceId, SignedOps as NodeSignedOps, TimeService, TracingService,
    UserConfig,
    cli::{
        EmbeddedInitArgs, InitArgs, ParticipateArgs, build_run_config_from_env,
        keys::{AddKeyArgs, GenerateKeyArgs, KeyType as NodeKeyType, run_add_key},
    },
    config::{
        RunConfig,
        deployment::{DeploymentSettings, era::ruleset::EraRuleset},
    },
    generic_services::{
        ChainNetworkService, CryptarchiaLeaderService, CryptarchiaService, SdpService,
        WalletService as NodeWalletService, blend::BlendService,
    },
    get_services_to_start, run_node_from_config,
};
#[cfg(feature = "test-hooks")]
use lb_node::api::serializers::blocks::ApiProcessedBlockEventOwned;
use lb_pow_service::AutoClaimTick;
use lb_sdp_service::{SdpMessage, SdpStatus, SdpSubmission, status as sdp_status};
use lb_time_service::{SlotTick, TimeServiceMessage};
use lb_tracing_service::{TracingMessage, TracingOpenMetricsError};
use lb_utils::yaml::{OnUnknownKeys, deserialize_value_at_path};
use lb_wallet_service::{TipResponse, api::WalletApi};
use multiaddr::PeerId;
use overwatch::{
    overwatch::{Overwatch, OverwatchHandle, ServicePanic},
    services::{
        AsServiceId,
        status::{ServiceStatus, WaitPolicy},
    },
};
use tokio::{
    runtime::{Handle, Runtime},
    sync::oneshot,
};

use crate::convert;
use crate::generated::blockchain_module_types::blockchain as bt;

pub mod public;

// Status codes preserved from the module's internal error conventions.
pub const STATUS_OK: i32 = 0x0;
pub const STATUS_NOT_FOUND: i32 = 0x1;
pub const STATUS_RELAY_ERROR: i32 = 0x3;
pub const STATUS_CHANNEL_SEND_ERROR: i32 = 0x4;
pub const STATUS_CHANNEL_RECV_ERROR: i32 = 0x5;
pub const STATUS_SERVICE_ERROR: i32 = 0x6;
pub const STATUS_RUNTIME_ERROR: i32 = 0x7;
pub const STATUS_DYN_ERROR: i32 = 0x8;
pub const STATUS_INIT_ERROR: i32 = 0x9;
pub const STATUS_SHUTDOWN_ERROR: i32 = 0xA;
pub const STATUS_CONFIG_ERROR: i32 = 0xB;
pub const STATUS_VALIDATION_ERROR: i32 = 0xC;
pub const STATUS_NODE_STOPPED: i32 = 0xD;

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

const READY_TIMEOUT: Duration = Duration::from_millis(100);
/// [IMPL] how often the block stream asks whether the node is online yet.
/// While it catches up, blocks come faster than that; afterwards, slower.
const ONLINE_ASK: Duration = Duration::from_secs(1);

type NodeWallet = NodeWalletService<CryptarchiaService<RuntimeServiceId>, RuntimeServiceId>;
type NodeChainApi = CryptarchiaServiceApi<CryptarchiaService<RuntimeServiceId>>;
type NodeSdpService = SdpService<RuntimeServiceId>;
type NodeLeaderService = CryptarchiaLeaderService<
    CryptarchiaService<RuntimeServiceId>,
    ChainNetworkService<RuntimeServiceId>,
    NodeWallet,
    RuntimeServiceId,
>;

/// Safe, thread-safe handle to a running Logos blockchain node.
///
/// `overwatch` is declared before `runtime` so Overwatch stops while the Tokio
/// runtime driving its services is still alive.
pub struct NodeHandle {
    overwatch: Mutex<Option<Overwatch<RuntimeServiceId>>>,
    overwatch_handle: OverwatchHandle<RuntimeServiceId>,
    runtime: Runtime,
    deployment: DeploymentSettings,
    open_blocks: Mutex<Option<public::OpenBlocks>>,
    /// The ledger's rules of every era, as the node's own services have them.
    ledger_rules: std::sync::Arc<lb_ledger::config::EraScheduledConfig>,
    desk: Mutex<crate::sending::Desk>,
    refusal_logged: Mutex<Option<Instant>>,
}

impl NodeHandle {
    fn overwatch_handle(&self) -> &OverwatchHandle<RuntimeServiceId> {
        &self.overwatch_handle
    }

    fn is_running(&self) -> bool {
        self.runtime
            .handle()
            .block_on(self.overwatch_handle.retrieve_service_ids())
            .is_ok()
    }

    fn runtime_handle(&self) -> LibResult<&Handle> {
        ensure_blocking_allowed()?;
        if !self.is_running() {
            return Err(LibError::new(
                STATUS_NODE_STOPPED,
                "The node is no longer running, most likely because one of its services panicked.",
            ));
        }
        Ok(self.runtime.handle())
    }

    async fn current_era(&self) -> LibResult<Era> {
        Ok(self.current_tick().await?.era)
    }

    async fn current_tick(&self) -> LibResult<SlotTick> {
        let relay = self
            .overwatch_handle
            .relay::<TimeService>()
            .await
            .map_err(|e| LibError::new(STATUS_RELAY_ERROR, format!("Failed to get relay to TimeService: {e}")))?;
        let (sender, receiver) = oneshot::channel();
        relay
            .send(TimeServiceMessage::CurrentSlot { sender })
            .await
            .map_err(|e| LibError::new(STATUS_CHANNEL_SEND_ERROR, format!("Failed to send current slot request: {e}")))?;
        receiver
            .await
            .map_err(|e| LibError::new(STATUS_CHANNEL_RECV_ERROR, format!("Failed to receive current slot response: {e}")))
    }

    async fn fork_digest_in_force(&self) -> LibResult<ForkDigest> {
        let era = self.current_era().await?;
        self.deployment
            .era_schedule()
            .get(era)
            .map(|entry| entry.parameters.fork_digest)
            .ok_or_else(|| {
                LibError::new(
                    STATUS_CONFIG_ERROR,
                    format!("The deployment has no era {}", era.into_inner()),
                )
            })
    }

    async fn tx_fork_digest_in_force(&self) -> LibResult<Option<ForkDigest>> {
        let era = self.current_era().await?;
        self.deployment
            .era_schedule()
            .get(era)
            .map(|entry| entry.parameters.tx_fork_digest())
            .ok_or_else(|| {
                LibError::new(
                    STATUS_CONFIG_ERROR,
                    format!("The deployment has no era {}", era.into_inner()),
                )
            })
    }

    fn shutdown(self) -> LibResult<()> {
        if let Err(error) = self
            .runtime
            .handle()
            .block_on(self.overwatch_handle.shutdown())
            && self.is_running()
        {
            return Err(LibError::new(
                STATUS_SHUTDOWN_ERROR,
                format!("Failed to shut down node: {error}"),
            ));
        }
        let Self {
            overwatch, runtime, ..
        } = self;
        let exit = if let Some(ow) = overwatch.into_inner().unwrap_or_else(|e| e.into_inner()) {
            ow.blocking_wait_finished()
        } else {
            Ok(())
        };
        drop(runtime);
        exit_status(&exit)
    }
}

fn exit_status(exit: &Result<(), ServicePanic<RuntimeServiceId>>) -> LibResult<()> {
    match exit {
        Ok(()) => Ok(()),
        Err(panic) => Err(LibError::new(
            STATUS_NODE_STOPPED,
            format!("The node had already stopped: {panic}."),
        )),
    }
}

fn ensure_blocking_allowed() -> LibResult<()> {
    if Handle::try_current().is_ok() {
        return Err(LibError::new(
            STATUS_RUNTIME_ERROR,
            "This function blocks and cannot be called from an async runtime thread.",
        ));
    }
    Ok(())
}

fn panic_to_error(payload: Box<dyn Any + Send>) -> LibError {
    let message = payload
        .downcast_ref::<&str>()
        .copied()
        .or_else(|| payload.downcast_ref::<String>().map(String::as_str))
        .unwrap_or("no message");
    LibError::new(STATUS_RUNTIME_ERROR, format!("Internal panic: {message}"))
}

fn catch_panic<T>(f: impl FnOnce() -> LibResult<T>) -> LibResult<T> {
    panic::catch_unwind(AssertUnwindSafe(f)).unwrap_or_else(|p| Err(panic_to_error(p)))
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

fn chain_err(error: ChainApiError) -> LibError {
    let code = match error {
        ChainApiError::CommsFailure(_) => STATUS_RELAY_ERROR,
        _ => STATUS_SERVICE_ERROR,
    };
    LibError::new(code, error.to_string())
}

async fn ensure_ready<Service>(
    overwatch_handle: &OverwatchHandle<RuntimeServiceId>,
) -> LibResult<()>
where
    RuntimeServiceId: AsServiceId<Service>,
{
    let name = <RuntimeServiceId as AsServiceId<Service>>::SERVICE_ID;
    let mut watcher = overwatch_handle
        .status_watcher::<Service>()
        .await
        .map_err(|e| {
            LibError::new(
                STATUS_SERVICE_ERROR,
                format!("Failed to request {name} service status watcher: {e}"),
            )
        })?;
    watcher
        .wait_with_policy(
            ServiceStatus::Ready,
            Some(READY_TIMEOUT),
            WaitPolicy::RestartFriendly,
        )
        .await
        .map(|_| ())
        .map_err(|e| LibError::new(STATUS_SERVICE_ERROR, format!("Service {name} is not ready: {e}")))
}

async fn make_sdp_request<Response>(
    overwatch_handle: &OverwatchHandle<RuntimeServiceId>,
    message_builder: impl FnOnce(oneshot::Sender<Response>) -> SdpMessage,
) -> LibResult<Response> {
    ensure_ready::<NodeSdpService>(overwatch_handle).await?;
    let relay = overwatch_handle
        .relay::<NodeSdpService>()
        .await
        .map_err(|e| LibError::new(STATUS_RELAY_ERROR, format!("Failed to get SDP relay: {e}")))?;
    let (sender, receiver) = oneshot::channel();
    relay
        .send(message_builder(sender))
        .await
        .map_err(|e| LibError::new(STATUS_CHANNEL_SEND_ERROR, format!("Failed to send to the SDP service: {e}")))?;
    receiver
        .await
        .map_err(|e| LibError::new(STATUS_CHANNEL_RECV_ERROR, format!("Failed to receive from the SDP service: {e}")))
}

async fn get_online_cryptarchia_info(api: &NodeChainApi) -> LibResult<CoreCryptarchiaInfo> {
    let info = api.info().await.map_err(chain_err)?.cryptarchia_info;
    if info.state != CoreChainState::Online {
        return Err(LibError::new(STATUS_SERVICE_ERROR, "The node is not online yet."));
    }
    Ok(info)
}

async fn get_online_epoch(overwatch_handle: &OverwatchHandle<RuntimeServiceId>) -> LibResult<Epoch> {
    ensure_ready::<CryptarchiaService<RuntimeServiceId>>(overwatch_handle).await?;
    let api = NodeChainApi::from_overwatch_handle(overwatch_handle).await;
    let tip_slot = get_online_cryptarchia_info(&api).await?.slot;
    let epoch_state = api
        .get_epoch_state(tip_slot)
        .await
        .map_err(chain_err)?
        .map_err(|e| {
            LibError::new(
                STATUS_SERVICE_ERROR,
                format!("Failed to get the epoch state at slot {tip_slot:?}: {e}"),
            )
        })?;
    Ok(epoch_state.epoch)
}

fn parse_zk_pk(bytes: &[u8; 32]) -> LibResult<ZkPublicKey> {
    fr_from_bytes(bytes)
        .map(ZkPublicKey::new)
        .map_err(|e| LibError::new(STATUS_DYN_ERROR, format!("Invalid public key: {e:?}")))
}

// --- Typed subscription stream events ------------------------------------------------

#[derive(Clone, Debug)]
pub enum StreamEvent {
    ProcessedBlock {
        progress: bt::ChainProgressEvent,
        new_block: bt::NewBlockEvent,
        /// The node follows the chain, as far as it was last asked
        /// ([`ONLINE_ASK`]).
        online: bool,
        #[cfg(feature = "test-hooks")]
        raw_json: Option<String>,
    },
    LibBlock {
        event: bt::LibEvent,
        #[cfg(feature = "test-hooks")]
        raw_json: Option<String>,
    },
    Ended,
    #[cfg(feature = "test-hooks")]
    Corrupt(String),
}

type StreamSink = Box<dyn Fn(usize, StreamEvent) + Send + Sync + 'static>;
static STREAM_SINK: Mutex<Option<StreamSink>> = Mutex::new(None);

pub fn install_stream_sink(sink: Option<StreamSink>) {
    let mut g = STREAM_SINK.lock().unwrap_or_else(|e| e.into_inner());
    *g = sink;
}

fn dispatch_stream(stream: usize, event: StreamEvent) {
    let g = STREAM_SINK.lock().unwrap_or_else(|e| e.into_inner());
    if let Some(sink) = g.as_ref() {
        sink(stream, event);
    }
}

// --- Owned Rust data types passed to `module.rs` -------------------------------------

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

// --- Direct workspace crate wrappers -------------------------------------------------

pub fn get_build_version_info() -> (String, String) {
    let info = lb_version::build_version_info();
    (info.version, info.commit.unwrap_or_default())
}

fn resolve_run_config(config_path: &str, deployment_path: Option<&str>) -> LibResult<RunConfig> {
    let user_config = UserConfig::load(Path::new(config_path)).map_err(|e| {
        LibError::new(STATUS_INIT_ERROR, format!("Could not parse config file: {e}"))
    })?;
    let mut run_config = build_run_config_from_env(user_config).map_err(|e| {
        LibError::new(
            STATUS_INIT_ERROR,
            format!("Could not apply environment overrides: {e}"),
        )
    })?;
    if let Some(p) = deployment_path.filter(|s| !s.is_empty()) {
        run_config.deployment =
            deserialize_value_at_path::<DeploymentSettings>(Path::new(p), OnUnknownKeys::Fail)
                .map_err(|e| {
                    LibError::new(
                        STATUS_INIT_ERROR,
                        format!("Could not parse deployment file: {e}"),
                    )
                })?;
    }
    Ok(run_config)
}

pub fn generate_user_config(output: &str, kms_file: &str) -> LibResult<()> {
    catch_panic(|| {
        let args = EmbeddedInitArgs {
            output: PathBuf::from(output),
            kms_file: Some(PathBuf::from(kms_file)),
            ..Default::default()
        };
        let init_args: InitArgs = args.into();
        let runtime = Runtime::new().map_err(|e| {
            LibError::new(STATUS_RUNTIME_ERROR, format!("Failed to create Tokio runtime: {e}"))
        })?;
        runtime
            .block_on(async move { lb_node::cli::config::init::run(init_args) })
            .map_err(|e| LibError::new(STATUS_CONFIG_ERROR, format!("Error generating config: {e:?}")))
    })
}

pub fn start_lb_node(config_path: &str, deployment_path: Option<&str>) -> LibResult<NodeHandle> {
    catch_panic(|| {
        let run_config = resolve_run_config(config_path, deployment_path)?;
        let deployment = run_config.deployment.clone();
        let ledger_rules = public::ledger_rules(&run_config);
        for era in ledger_rules.iter() {
            if !crate::public::largest_block_fits(u64::from(era.parameters.max_transactions_size)) {
                crate::module::log(&format!(
                    "{:?}: chain_effects may have no room for the largest block",
                    era.era
                ));
            }
        }
        let runtime = Runtime::new().map_err(|e| {
            LibError::new(STATUS_RUNTIME_ERROR, format!("Failed to create Tokio runtime: {e}"))
        })?;
        let app = run_node_from_config(run_config, Some(runtime.handle().clone())).map_err(|e| {
            LibError::new(STATUS_INIT_ERROR, format!("Could not initialize Overwatch: {e}"))
        })?;
        let app_handle = app.handle().clone();

        runtime.block_on(async {
            let mut services_to_start = get_services_to_start(&app).await.map_err(|e| {
                LibError::new(STATUS_INIT_ERROR, format!("Could not get services to start: {e}"))
            })?;
            // The library's HTTP API is left out: it has no authentication and
            // passes neither the Runtime nor the policy (the owner's O5; G474 as
            // amended 2026-12-02). No service relays to it.
            services_to_start.retain(|id| *id != RuntimeServiceId::Http);
            app_handle
                .start_service_sequence(services_to_start)
                .await
                .map_err(|e| {
                    LibError::new(STATUS_INIT_ERROR, format!("Could not start services: {e}"))
                })
        })?;

        Ok(NodeHandle {
            overwatch: Mutex::new(Some(app)),
            overwatch_handle: app_handle,
            runtime,
            deployment,
            open_blocks: Mutex::new(None),
            ledger_rules,
            desk: Mutex::default(),
            refusal_logged: Mutex::new(None),
        })
    })
}

pub fn shutdown_node(handle: NodeHandle) -> LibResult<()> {
    ensure_blocking_allowed()?;
    catch_panic(|| handle.shutdown())
}

pub fn get_peer_id(config_path: &str) -> LibResult<String> {
    catch_panic(|| {
        let peer_id = lb_node::cli::get_peer_id::peer_id_from_config(Path::new(config_path))
            .map_err(|e| LibError::new(STATUS_CONFIG_ERROR, format!("Error deriving peer id: {e:?}")))?;
        Ok(peer_id.to_string())
    })
}

pub fn get_chain_id(node: &NodeHandle) -> LibResult<String> {
    Ok(node.deployment.chain_id().into_inner())
}

pub fn get_cryptarchia_info(node: &NodeHandle) -> LibResult<CryptarchiaInfoData> {
    let rt = node.runtime_handle()?;
    let info = rt
        .block_on(cryptarchia_info(node.overwatch_handle()))
        .map_err(|_| LibError::new(STATUS_RELAY_ERROR, "Failed to get cryptarchia info."))?;
    let mode = if matches!(info.phase, PhaseTag::AwaitingGenesisTime) {
        2
    } else {
        match info.cryptarchia_info.state {
            CoreChainState::Bootstrapping => 0,
            CoreChainState::Online => 1,
        }
    };
    Ok(CryptarchiaInfoData {
        tip: info.cryptarchia_info.tip.into(),
        lib: info.cryptarchia_info.lib.into(),
        slot: u64::from(info.cryptarchia_info.slot),
        lib_slot: u64::from(info.cryptarchia_info.lib_slot),
        height: info.cryptarchia_info.height,
        mode,
    })
}

pub fn get_network_info(node: &NodeHandle) -> LibResult<NetworkInfoData> {
    let rt = node.runtime_handle()?;
    let info = rt
        .block_on(libp2p_info(node.overwatch_handle()))
        .map_err(|e| LibError::new(STATUS_RELAY_ERROR, format!("Failed to get network info: {e}")))?;
    Ok(NetworkInfoData {
        peers: info.n_peers as u64,
        connections: info.n_connections,
        pending_connections: info.n_pending_connections,
        discovered_peers: info.n_discovered_peers as u64,
    })
}

pub fn subscribe_to_processed_blocks(node: &NodeHandle) -> LibResult<()> {
    let rt = node.runtime_handle()?;
    let ow = node.overwatch_handle();
    rt.block_on(async move {
        let stream = api_mantle::get_new_blocks_stream::<
            NodeSignedOps<Preverified, StandardMode>,
            CryptarchiaService<RuntimeServiceId>,
            RuntimeServiceId,
        >(ow)
        .await
        .map_err(|e| {
            LibError::new(
                STATUS_SERVICE_ERROR,
                format!("Failed to subscribe to processed blocks: {e}"),
            )
        })?;
        let ow_task = ow.clone();
        rt.spawn(async move {
            let mut stream = Box::pin(stream);
            // Once is enough: the chain engine never leaves `Online`.
            let mut online = false;
            let mut asked: Option<Instant> = None;
            while let Some(event) = stream.next().await {
                if !online && asked.is_none_or(|t| t.elapsed() >= ONLINE_ASK) {
                    asked = Some(Instant::now());
                    online = cryptarchia_info(&ow_task)
                        .await
                        .is_ok_and(|i| i.cryptarchia_info.state == CoreChainState::Online);
                }
                let (progress, new_block) = convert::map_processed_block(&event);
                #[cfg(feature = "test-hooks")]
                let raw_json = serde_json::to_string(&ApiProcessedBlockEventOwned::from(event)).ok();
                dispatch_stream(
                    0,
                    StreamEvent::ProcessedBlock {
                        progress,
                        new_block,
                        online,
                        #[cfg(feature = "test-hooks")]
                        raw_json,
                    },
                );
            }
            dispatch_stream(0, StreamEvent::Ended);
        });
        Ok(())
    })
}

pub fn subscribe_to_lib_blocks(node: &NodeHandle) -> LibResult<()> {
    let rt = node.runtime_handle()?;
    let ow = node.overwatch_handle();
    rt.block_on(async move {
        let stream = api_mantle::lib_block_stream(ow).await.map_err(|e| {
            LibError::new(
                STATUS_SERVICE_ERROR,
                format!("Failed to subscribe to LIB blocks: {e}"),
            )
        })?;
        rt.spawn(async move {
            let mut stream = Box::pin(stream);
            while let Some(item) = stream.next().await {
                match item {
                    Ok(block_info) => {
                        let event = convert::map_lib_block(&block_info);
                        #[cfg(feature = "test-hooks")]
                        let raw_json = serde_json::to_string(&block_info).ok();
                        dispatch_stream(
                            1,
                            StreamEvent::LibBlock {
                                event,
                                #[cfg(feature = "test-hooks")]
                                raw_json,
                            },
                        );
                    }
                    Err(_) => break,
                }
            }
            dispatch_stream(1, StreamEvent::Ended);
        });
        Ok(())
    })
}

pub fn pow_start_mining(node: &NodeHandle) -> LibResult<()> {
    let rt = node.runtime_handle()?;
    rt.block_on(async {
        api_pow::start_mining::<PoWService, RuntimeServiceId>(node.overwatch_handle())
            .await
            .map_err(|e| LibError::new(STATUS_RELAY_ERROR, format!("Failed to start PoW mining: {e}")))
    })
}

pub fn pow_stop_mining(node: &NodeHandle) -> LibResult<()> {
    let rt = node.runtime_handle()?;
    rt.block_on(async {
        api_pow::stop_mining::<PoWService, RuntimeServiceId>(node.overwatch_handle())
            .await
            .map_err(|e| LibError::new(STATUS_RELAY_ERROR, format!("Failed to stop PoW mining: {e}")))
    })
}

pub fn get_fork_digest(node: &NodeHandle) -> LibResult<[u8; 32]> {
    let rt = node.runtime_handle()?;
    let fd = rt.block_on(node.fork_digest_in_force())?;
    Ok(<[u8; 32]>::from(fd))
}

pub fn get_time_info(node: &NodeHandle) -> LibResult<TimeInfoData> {
    let rt = node.runtime_handle()?;
    let ow = node.overwatch_handle();
    rt.block_on(async move {
        let relay = ow
            .relay::<TimeService>()
            .await
            .map_err(|e| LibError::new(STATUS_RELAY_ERROR, format!("Failed to get relay to TimeService: {e}")))?;
        let (sender, receiver) = oneshot::channel();
        relay
            .send(TimeServiceMessage::Info { sender })
            .await
            .map_err(|e| LibError::new(STATUS_CHANNEL_SEND_ERROR, format!("Failed to send time info request: {e}")))?;
        let info = receiver
            .await
            .map_err(|e| LibError::new(STATUS_CHANNEL_RECV_ERROR, format!("Failed to receive time info response: {e}")))?;
        let eras = info
            .era_schedules
            .iter()
            .map(|era| {
                let first_epoch = era.first_epoch.into_inner();
                let slot_duration_ms = u64::try_from(era.parameters.slot_duration.as_millis())
                    .map_err(|e| {
                        LibError::new(
                            STATUS_CONFIG_ERROR,
                            format!(
                                "The slot duration of the era starting at epoch {first_epoch} does not fit in u64 milliseconds: {e}"
                            ),
                        )
                    })?;
                Ok(EraTimingData {
                    first_epoch,
                    slot_duration_ms,
                    slots_per_epoch: era.parameters.epoch_length.get(),
                })
            })
            .collect::<LibResult<Vec<_>>>()?;
        Ok(TimeInfoData {
            genesis_time_unix: info.era_schedules.genesis().start_time.unix_timestamp(),
            current_slot: u64::from(info.current_slot),
            current_epoch: u32::from(info.current_epoch),
            eras,
        })
    })
}

pub fn get_deployment_info(
    config_path: &str,
    deployment_path: Option<&str>,
) -> LibResult<DeploymentInfoData> {
    catch_panic(|| {
        let run_config = resolve_run_config(config_path, deployment_path)?;
        let d = &run_config.deployment;
        let chain = d.chain_scope();
        let fork = ProtocolScope::Fork(d.fork_digest_in_force());
        Ok(DeploymentInfoData {
            chain_id: d.chain_id().into_inner(),
            genesis_time: d.genesis_time().unix_timestamp(),
            node_version: lb_version::build_version_info().version,
            blend: fork.to_string_with_name("blend"),
            cryptarchia: fork.to_string_with_name("cryptarchia"),
            kademlia: chain.to_string_with_name("kad"),
            identify: chain.to_string_with_name("identify"),
            chain_sync: fork.to_string_with_name("chainsync"),
            mempool: fork.to_string_with_name("mempool"),
        })
    })
}

pub fn get_open_metrics(node: &NodeHandle, max_big: usize) -> LibResult<String> {
    let rt = node.runtime_handle()?;
    let ow = node.overwatch_handle();
    let text = rt.block_on(async move {
        let relay = ow
            .relay::<TracingService>()
            .await
            .map_err(|e| LibError::new(STATUS_RELAY_ERROR, format!("Failed to get relay to TracingService: {e}")))?;
        let (reply_channel, receiver) = oneshot::channel();
        relay
            .send(TracingMessage::ReadOpenMetrics { reply_channel })
            .await
            .map_err(|e| LibError::new(STATUS_CHANNEL_SEND_ERROR, format!("Failed to send OpenMetrics request: {e}")))?;
        receiver
            .await
            .map_err(|e| LibError::new(STATUS_CHANNEL_RECV_ERROR, format!("Failed to receive OpenMetrics response: {e}")))?
            .map_err(|e| match e {
                TracingOpenMetricsError::NotEnabled => {
                    LibError::new(STATUS_NOT_FOUND, e.to_string())
                }
                TracingOpenMetricsError::Read(_) => {
                    LibError::new(STATUS_RUNTIME_ERROR, e.to_string())
                }
            })
    })?;
    let n = text.len();
    if (max_big > 0 && n > max_big) || n > MAX_BIG_LIMIT {
        return Err(LibError::new(
            LBG_TOO_LARGE,
            format!("the library's answer is {n} bytes"),
        ));
    }
    Ok(text)
}

pub fn participate(config_path: &str, output_dir: &str) -> LibResult<()> {
    catch_panic(|| {
        let args = ParticipateArgs {
            config: PathBuf::from(config_path),
            output: PathBuf::from(output_dir),
            external_address: None,
            external_port: None,
        };
        lb_node::cli::participate::run(&args).map_err(|e| {
            LibError::new(
                STATUS_CONFIG_ERROR,
                format!("Error generating participation data: {e:?}"),
            )
        })
    })
}

pub fn get_known_addresses(node: &NodeHandle) -> LibResult<Vec<[u8; 32]>> {
    let rt = node.runtime_handle()?;
    let addrs = rt.block_on(async {
        let api = WalletApi::<NodeWallet, RuntimeServiceId>::from_overwatch_handle(
            node.overwatch_handle(),
        )
        .await;
        api.get_known_addresses()
            .await
            .map_err(|e| LibError::new(STATUS_NOT_FOUND, format!("{e:?}")))
    })?;
    Ok(addrs.into_iter().map(|pk| fr_to_bytes(pk.as_fr())).collect())
}

fn resolve_tip(node: &NodeHandle, tip: Option<&[u8; 32]>) -> LibResult<CoreHeaderId> {
    match tip {
        Some(t) => Ok(CoreHeaderId::from(*t)),
        None => Ok(CoreHeaderId::from(get_cryptarchia_info(node)?.tip)),
    }
}

pub fn get_balance(node: &NodeHandle, address: &[u8; 32], tip: Option<&[u8; 32]>) -> LibResult<u64> {
    let tip_id = resolve_tip(node, tip)?;
    let pk = parse_zk_pk(address)?;
    let rt = node.runtime_handle()?;
    let opt = rt
        .block_on(async {
            let api = WalletApi::<NodeWallet, RuntimeServiceId>::from_overwatch_handle(
                node.overwatch_handle(),
            )
            .await;
            api.get_balance(Some(tip_id), pk)
                .await
                .map(|tr| tr.response.map(|b| b.balance))
        })
        .map_err(|e| LibError::new(STATUS_DYN_ERROR, format!("Failed to get balance: {e}")))?;
    opt.ok_or_else(|| LibError::new(STATUS_NOT_FOUND, "Unknown wallet address."))
}

pub fn get_wallet_notes(
    node: &NodeHandle,
    address: &[u8; 32],
    tip: Option<&[u8; 32]>,
) -> LibResult<WalletNotesData> {
    let tip_id = resolve_tip(node, tip)?;
    let pk = parse_zk_pk(address)?;
    let rt = node.runtime_handle()?;
    let opt = rt
        .block_on(async {
            let api = WalletApi::<NodeWallet, RuntimeServiceId>::from_overwatch_handle(
                node.overwatch_handle(),
            )
            .await;
            api.get_balance(Some(tip_id), pk).await.map(|tr| {
                let resolved_tip = tr.tip;
                tr.response.map(|b| {
                    let notes = b
                        .notes
                        .into_iter()
                        .map(|(id, value)| WalletNoteData {
                            id: fr_to_bytes(id.as_fr()),
                            value,
                        })
                        .collect();
                    WalletNotesData {
                        tip: resolved_tip.into(),
                        notes,
                    }
                })
            })
        })
        .map_err(|e| LibError::new(STATUS_DYN_ERROR, format!("Failed to get balance: {e}")))?;
    opt.ok_or_else(|| LibError::new(STATUS_NOT_FOUND, "Unknown wallet address."))
}

pub fn get_leader_aged_notes(
    node: &NodeHandle,
    tip: Option<&[u8; 32]>,
) -> LibResult<LeaderAgedNotesData> {
    let core_tip = tip.map(|t| CoreHeaderId::from(*t));
    let rt = node.runtime_handle()?;
    let TipResponse { tip, response } = rt.block_on(async {
        let api = WalletApi::<NodeWallet, RuntimeServiceId>::from_overwatch_handle(
            node.overwatch_handle(),
        )
        .await;
        api.get_leader_aged_notes_info(core_tip)
            .await
            .map_err(|e| LibError::new(STATUS_DYN_ERROR, format!("Failed to get leader aged notes: {e:?}")))
    })?;
    let notes = response
        .notes
        .into_iter()
        .map(|n| LeaderAgedNoteData {
            id: fr_to_bytes(n.note_id.as_fr()),
            value: n.value,
            public_key: fr_to_bytes(&n.public_key.into()),
        })
        .collect();
    Ok(LeaderAgedNotesData {
        tip: tip.into(),
        notes,
        total_value: response.total_value,
    })
}

pub fn get_claimable_vouchers(
    node: &NodeHandle,
    tip: Option<&[u8; 32]>,
) -> LibResult<ClaimableVouchersData> {
    let core_tip = tip.map(|t| CoreHeaderId::from(*t));
    let rt = node.runtime_handle()?;
    let TipResponse { tip, response } = rt.block_on(async {
        ensure_ready::<NodeWallet>(node.overwatch_handle()).await?;
        let api = WalletApi::<NodeWallet, RuntimeServiceId>::from_overwatch_handle(
            node.overwatch_handle(),
        )
        .await;
        api.get_claimable_vouchers(core_tip)
            .await
            .map_err(|e| LibError::new(STATUS_DYN_ERROR, format!("{e:?}")))
    })?;
    let vouchers = response
        .vouchers
        .into_iter()
        .map(|v| {
            let nullifier = v.nullifier.into();
            ClaimableVoucherData {
                commitment: v.commitment.to_bytes(),
                nullifier: fr_to_bytes(&nullifier),
            }
        })
        .collect();
    Ok(ClaimableVouchersData {
        tip: tip.into(),
        vouchers,
        reward_amount: response.reward_amount,
        total_claimable: response.total_claimable,
    })
}

pub fn pow_status(node: &NodeHandle) -> LibResult<PowStatusData> {
    let rt = node.runtime_handle()?;
    let st = rt.block_on(async {
        api_pow::status::<PoWService, RuntimeServiceId>(node.overwatch_handle())
            .await
            .map_err(|e| LibError::new(STATUS_RELAY_ERROR, format!("Failed to get PoW status: {e}")))
    })?;
    let (tick, tick_unit) = match st.auto_claim.tick {
        AutoClaimTick::Seconds(s) => (s.get(), 0),
        AutoClaimTick::Slots(s) => (s.get(), 1),
    };
    let targets = st
        .auto_claim
        .targets
        .into_iter()
        .map(|t| PowClaimTargetData {
            public_key: fr_to_bytes(t.public_key.as_fr()),
            threshold: t.threshold,
            balance: t.balance,
        })
        .collect();
    Ok(PowStatusData {
        is_mining: st.is_mining,
        are_rewards_enabled: st.are_rewards_enabled,
        is_armed: st.auto_claim.is_armed,
        tick,
        tick_unit,
        targets,
    })
}

pub fn pow_claimable_rewards(node: &NodeHandle) -> LibResult<PowRewardsData> {
    let rt = node.runtime_handle()?;
    let info = rt.block_on(async {
        api_pow::claimable_rewards::<PoWService, RuntimeServiceId>(node.overwatch_handle())
            .await
            .map_err(|e| {
                LibError::new(
                    STATUS_RELAY_ERROR,
                    format!("Failed to get claimable PoW rewards: {e}"),
                )
            })
    })?;
    Ok(PowRewardsData {
        claimable_tickets: info.claimable_tickets as u64,
        slots_until_expiry: info.slots_until_expiry.into_iter().map(u64::from).collect(),
    })
}

pub fn blend_requirements(node: &NodeHandle) -> LibResult<BlendRequirementsData> {
    let current_epoch = Epoch::new(get_time_info(node)?.current_epoch);
    let era: &EraRuleset = &node
        .deployment
        .era_schedule()
        .at_epoch(current_epoch)
        .parameters
        .ruleset;
    let inactivity_period = era
        .inactivity_period(ServiceType::BlendNetwork)
        .ok_or_else(|| {
            LibError::new(
                STATUS_CONFIG_ERROR,
                "The deployment has no Blend service parameters.",
            )
        })?;
    Ok(BlendRequirementsData {
        minimum_stake: era.min_stake().threshold,
        declaration_activation_delay_epochs: SNAPSHOT_FINALIZATION_DELAY.into(),
        withdrawal_unlock_delay_epochs: WITHDRAWAL_UNLOCK_DELAY.into(),
        inactivity_timeout_epochs: inactivity_period.into_inner().into(),
        minimum_network_size_for_rewards: era.blend_reward_params().minimum_network_size.get(),
    })
}

pub fn blend_rewards(node: &NodeHandle) -> LibResult<BlendRewardsData> {
    let ow = node.overwatch_handle();
    let rt = node.runtime_handle()?;
    let rewards: CoreBlendRewards = rt.block_on(async {
        ensure_ready::<CryptarchiaService<RuntimeServiceId>>(ow).await?;
        let chain_api = NodeChainApi::from_overwatch_handle(ow).await;
        get_online_cryptarchia_info(&chain_api).await?;
        let SdpStatus { participation, .. } = make_sdp_request(ow, |reply_channel| {
            SdpMessage::GetStatus { reply_channel }
        })
        .await?;
        let Some(participation) = participation else {
            return Err(LibError::new(
                STATUS_NOT_FOUND,
                "The node has no Blend declaration.",
            ));
        };
        chain_api
            .get_blend_rewards(participation.declaration_id())
            .await
            .map_err(chain_err)?
            .ok_or_else(|| {
                LibError::new(
                    STATUS_NOT_FOUND,
                    "The node has no Blend declaration in the ledger.",
                )
            })
    })?;
    let estimate = rewards.estimate.map(|e| BlendRewardEstimateData {
        activity_epoch: e.activity_epoch.into(),
        pool: e.pool,
        network_size: e.network.size,
        network_proofs: e.network.proofs,
        in_activity_epoch: e.in_activity_epoch,
        did_submit_proof: e.did_submit_proof,
        is_premium: e.is_premium,
        estimated_reward: e.estimated_reward,
    });
    Ok(BlendRewardsData {
        zk_id: fr_to_bytes(rewards.zk_id.as_fr()),
        estimate,
    })
}

pub fn blend_status(node: &NodeHandle) -> LibResult<BlendStatusData> {
    let ow = node.overwatch_handle();
    let rt = node.runtime_handle()?;
    let (sdp_st, core_st) = rt.block_on(async {
        ensure_ready::<BlendService<RuntimeServiceId>>(ow).await?;
        ensure_ready::<CryptarchiaService<RuntimeServiceId>>(ow).await?;
        let chain_api = NodeChainApi::from_overwatch_handle(ow).await;
        get_online_cryptarchia_info(&chain_api).await?;
        let sdp_st = make_sdp_request(ow, |reply_channel| SdpMessage::GetBlendStatus {
            reply_channel,
        })
        .await?
        .map_err(|e| {
            LibError::new(
                STATUS_SERVICE_ERROR,
                format!("Failed to get the Blend status: {e}"),
            )
        })?;
        let core_st = api_blend::blend_core_status::<
            BlendService<RuntimeServiceId>,
            RuntimeServiceId,
        >(ow)
        .await
        .map_err(|e| {
            LibError::new(
                STATUS_RELAY_ERROR,
                format!("Failed to query the Blend service: {e}"),
            )
        })?;
        Ok::<_, LibError>((sdp_st, core_st))
    })?;

    let declaration_state = match sdp_st.declaration_state {
        sdp_status::DeclarationState::NotDeclared => 0,
        sdp_status::DeclarationState::Pending => 1,
        sdp_status::DeclarationState::Activating => 2,
        sdp_status::DeclarationState::Active => 3,
        sdp_status::DeclarationState::Inactive => 4,
        sdp_status::DeclarationState::Withdrawn => 5,
    };
    let declaration = sdp_st.declaration.map(|d| BlendDeclarationData {
        id: d.id.0,
        provider_id: *d.declaration.provider_id.as_ref(),
        locked_note_id: fr_to_bytes(d.declaration.service_note_id.as_fr()),
        locators: d
            .declaration
            .locators
            .iter()
            .map(ToString::to_string)
            .collect(),
        zk_id: fr_to_bytes(d.declaration.zk_id.as_fr()),
        created_epoch: d.declaration.created.into(),
        withdraw_at: d.declaration.withdraw_at.map(Into::into),
        first_epoch_in_snapshot: d.first_epoch_in_snapshot.into(),
    });
    let activity = sdp_st.activity.map(|a| {
        let (proof_state, proof_reason) = match a.proof_state {
            sdp_status::ProofState::Pending => (0, None),
            sdp_status::ProofState::Accepted => (1, None),
            sdp_status::ProofState::Failed(r) => {
                let code = match r {
                    sdp_status::ProofFailureReason::NoProof => 0,
                    sdp_status::ProofFailureReason::DeclarationNotFound => 1,
                    sdp_status::ProofFailureReason::FundingFailed => 2,
                    sdp_status::ProofFailureReason::TransactionBuildFailed => 3,
                    sdp_status::ProofFailureReason::MempoolRejected => 4,
                };
                (2, Some(code))
            }
            sdp_status::ProofState::NotRequired(r) => {
                let code = match r {
                    sdp_status::ProofNotRequiredReason::FirstEpoch => 5,
                    sdp_status::ProofNotRequiredReason::NetworkBelowMinimum => 6,
                    sdp_status::ProofNotRequiredReason::NotInActivityEpoch => 7,
                };
                (3, Some(code))
            }
        };
        BlendActivityData {
            activity_epoch: a.activity_epoch.map(Into::into),
            proof_state,
            proof_reason,
            last_active_epoch: a.last_active_epoch.into(),
            last_fee: a.last_fee.map(GasCost::into_inner),
        }
    });
    let core = core_st.map(|c| BlendCoreData {
        epoch_peers_total: c.epoch_peers.total as u64,
        epoch_peers_healthy: c.epoch_peers.healthy as u64,
        tokens_collected_in_current_epoch: c.tokens_collected_in_current_epoch as u64,
    });
    Ok(BlendStatusData {
        declaration_state,
        current_epoch: sdp_st.current_epoch.into(),
        declaration,
        activity,
        core,
    })
}

pub fn get_block(
    node: &NodeHandle,
    header_id: &[u8; 32],
) -> LibResult<CoreBlock<NodeSignedOps<Unverified, StandardMode>>> {
    let rt = node.runtime_handle()?;
    let ow = node.overwatch_handle();
    rt.block_on(api_mantle::get_block::<
        NodeSignedOps<Unverified, StandardMode>,
        RuntimeServiceId,
    >(ow, CoreHeaderId::from(*header_id)))
    .map_err(|e| LibError::new(STATUS_RELAY_ERROR, format!("Failed to get block: {e}")))?
    .ok_or_else(|| {
        LibError::new(
            STATUS_NOT_FOUND,
            format!("No block found for header id {header_id:?}"),
        )
    })
}

pub fn get_transaction(
    node: &NodeHandle,
    tx_hash: &[u8; 32],
) -> LibResult<NodeSignedOps<Unverified, StandardMode>> {
    let rt = node.runtime_handle()?;
    let ow = node.overwatch_handle();
    let hash = lb_core::mantle::TxHash::from(*tx_hash);
    rt.block_on(api_mantle::get_transaction::<
        NodeSignedOps<Unverified, StandardMode>,
        RuntimeServiceId,
    >(ow, hash))
    .map_err(|e| LibError::new(STATUS_RUNTIME_ERROR, format!("Failed to get transaction: {e}")))?
    .ok_or_else(|| {
        LibError::new(
            STATUS_NOT_FOUND,
            format!("No transaction found for hash {hash:?}"),
        )
    })
}

pub fn get_blocks(
    node: &NodeHandle,
    from_slot: u64,
    to_slot: u64,
) -> LibResult<Vec<CoreBlock<NodeSignedOps<Unverified, StandardMode>>>> {
    let from = usize::try_from(from_slot)
        .map_err(|_| LibError::new(STATUS_VALIDATION_ERROR, "from_slot overflow."))?;
    let to = usize::try_from(to_slot)
        .map_err(|_| LibError::new(STATUS_VALIDATION_ERROR, "to_slot overflow."))?;
    let rt = node.runtime_handle()?;
    let ow = node.overwatch_handle();
    rt.block_on(api_mantle::get_immutable_blocks::<
        NodeSignedOps<Unverified, StandardMode>,
        RuntimeServiceId,
    >(ow, from, to))
    .map_err(|e| LibError::new(STATUS_RELAY_ERROR, format!("Failed to get blocks: {e}")))
}

pub fn get_block_events(node: &NodeHandle, header_id: &[u8; 32]) -> LibResult<CoreEvents> {
    let rt = node.runtime_handle()?;
    let ow = node.overwatch_handle();
    let events = rt.block_on(async move {
        let api = NodeChainApi::from_overwatch_handle(ow).await;
        api.get_block_events(CoreHeaderId::from(*header_id))
            .await
            .map_err(|e| LibError::new(STATUS_SERVICE_ERROR, format!("Failed to get block events: {e}")))
    })?;
    events.ok_or_else(|| {
        LibError::new(
            STATUS_NOT_FOUND,
            format!("No block found for header id {header_id:?}"),
        )
    })
}

pub fn get_channel_state(node: &NodeHandle, channel_id: &[u8; 32]) -> LibResult<CoreChannelState> {
    let rt = node.runtime_handle()?;
    let ow = node.overwatch_handle();
    let cid = ChannelId::from(*channel_id);
    rt.block_on(api_mantle::channel_state::<RuntimeServiceId>(ow, cid))
        .map_err(|e| LibError::new(STATUS_SERVICE_ERROR, format!("Failed to get channel state: {e}")))?
        .ok_or_else(|| {
            LibError::new(
                STATUS_NOT_FOUND,
                format!("No channel found for id {cid:?}"),
            )
        })
}

pub fn blend_info(node: &NodeHandle) -> LibResult<Option<BlendNetworkInfo<PeerId>>> {
    let rt = node.runtime_handle()?;
    let ow = node.overwatch_handle();
    rt.block_on(api_blend::blend_info::<
        BlendService<RuntimeServiceId>,
        RuntimeServiceId,
    >(ow))
    .map_err(|e| LibError::new(STATUS_RELAY_ERROR, format!("Failed to get blend info: {e}")))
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
    let tip_id = resolve_tip(node, tip)?;
    let change_pk = parse_zk_pk(change_public_key)?;
    let funding_pks = funding_public_keys
        .iter()
        .map(parse_zk_pk)
        .collect::<LibResult<Vec<_>>>()?;
    let recipient_pk = parse_zk_pk(recipient_public_key)?;
    let rt = node.runtime_handle()?;
    let ow = node.overwatch_handle();
    let signed_tx = rt.block_on(async {
        let api = WalletApi::<NodeWallet, RuntimeServiceId>::from_overwatch_handle(ow).await;
        let signed_tx = api
            .transfer_funds(Some(tip_id), change_pk, funding_pks, recipient_pk, amount)
            .await
            .map(|tr| tr.response)
            .map_err(|e| LibError::new(STATUS_DYN_ERROR, format!("Failed to transfer funds: {e}")))?;
        mempool::add_tx(ow, signed_tx.clone(), Hashable::hash)
            .await
            .map_err(|e| {
                LibError::new(
                    STATUS_DYN_ERROR,
                    format!("Failed to add transaction to mempool: {e}"),
                )
            })?;
        Ok::<_, LibError>(signed_tx)
    })?;
    Ok(signed_tx.hash().0)
}

fn select_notes_covering(
    mut notes: Vec<(CoreNoteId, u64)>,
    amount: u64,
) -> Option<(Vec<CoreNoteId>, u64)> {
    notes.sort_by_key(|(_, value)| std::cmp::Reverse(*value));
    let mut selected = Vec::new();
    let mut total: u64 = 0;
    for (id, value) in notes {
        if total >= amount {
            break;
        }
        selected.push(id);
        total = total.saturating_add(value);
    }
    (total >= amount).then_some((selected, total))
}

pub fn channel_deposit(
    node: &NodeHandle,
    tip: Option<&[u8; 32]>,
    channel_id: &[u8; 32],
    funding_public_key: &[u8; 32],
    amount: u64,
    metadata: &[u8],
) -> LibResult<[u8; 32]> {
    if amount == 0 {
        return Err(LibError::new(
            STATUS_RUNTIME_ERROR,
            "ChannelDeposit `amount` must be greater than zero.",
        ));
    }
    let tip_id = resolve_tip(node, tip)?;
    let cid = ChannelId::from(*channel_id);
    let funding_pk = parse_zk_pk(funding_public_key)?;
    let meta = Metadata::try_new(metadata.to_vec(), u32::MAX)
        .map_err(|e| LibError::new(STATUS_DYN_ERROR, format!("Invalid metadata: {e:?}")))?;
    let rt = node.runtime_handle()?;
    let ow = node.overwatch_handle();
    let signed_tx = rt.block_on(async {
        let api = WalletApi::<NodeWallet, RuntimeServiceId>::from_overwatch_handle(ow).await;
        let balance = api
            .get_balance(Some(tip_id), funding_pk)
            .await
            .map_err(|e| LibError::new(STATUS_DYN_ERROR, format!("Failed to get balance: {e}")))?;
        let notes: Vec<(CoreNoteId, u64)> = balance
            .response
            .map(|b| b.notes.into_iter().collect())
            .ok_or_else(|| LibError::new(STATUS_NOT_FOUND, "Unknown funding address."))?;
        let (selected_ids, selected_total) =
            select_notes_covering(notes, amount).ok_or_else(|| {
                LibError::new(
                    STATUS_DYN_ERROR,
                    "Insufficient funds to cover deposit amount.",
                )
            })?;
        let change = selected_total - amount;
        let mut outputs = vec![Note::new(amount, funding_pk)];
        if change > 0 {
            outputs.push(Note::new(change, funding_pk));
        }
        let transfer = TransferOp {
            inputs: Inputs::try_new(selected_ids).map_err(|e| {
                LibError::new(STATUS_DYN_ERROR, format!("Invalid transfer inputs: {e:?}"))
            })?,
            outputs: Outputs::try_new(outputs).map_err(|e| {
                LibError::new(STATUS_DYN_ERROR, format!("Invalid transfer outputs: {e:?}"))
            })?,
        };
        let deposit_note_id = transfer
            .outputs
            .utxo_by_index(0, &transfer)
            .ok_or_else(|| {
                LibError::new(
                    STATUS_RUNTIME_ERROR,
                    "Transfer did not produce a deposit note.",
                )
            })?
            .id();
        let deposit = DepositOp {
            channel_id: cid,
            inputs: BoundedInputs::from(deposit_note_id).into(),
            metadata: meta,
        };
        let tx = Ops::new(
            node.tx_fork_digest_in_force().await?,
            [Op::Transfer(transfer), Op::ChannelDeposit(deposit)],
        );
        let tx_hash = tx.hash();
        let user_sig = api
            .sign_tx_with_zk(tx_hash, vec![funding_pk])
            .await
            .map_err(|e| LibError::new(STATUS_DYN_ERROR, format!("Failed to sign deposit tx: {e}")))?;
        let op_proofs =
            OpProofs::from([OpProof::ZkSig(user_sig.clone()), OpProof::ZkSig(user_sig)]);
        let signed_tx = SignedOps::from_parts(tx, op_proofs)
            .map_err(|e| LibError::new(STATUS_DYN_ERROR, format!("Failed to assemble signed tx: {e:?}")))?
            .preverify()
            .map_err(|e| LibError::new(STATUS_DYN_ERROR, format!("Failed to assemble signed tx: {e:?}")))?;
        mempool::add_tx(ow, signed_tx.clone(), Hashable::hash)
            .await
            .map_err(|e| {
                LibError::new(
                    STATUS_DYN_ERROR,
                    format!("Failed to add transaction to mempool: {e}"),
                )
            })?;
        Ok::<_, LibError>(signed_tx)
    })?;
    Ok(signed_tx.hash().0)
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
    if input_note_ids.is_empty() {
        return Err(LibError::new(
            STATUS_RUNTIME_ERROR,
            "ChannelDeposit requires at least one input note.",
        ));
    }
    let tip_id = resolve_tip(node, tip)?;
    let cid = ChannelId::from(*channel_id);
    let note_ids = input_note_ids
        .iter()
        .map(|b| {
            fr_from_bytes(b)
                .map(CoreNoteId)
                .map_err(|e| LibError::new(STATUS_DYN_ERROR, format!("Invalid note ID: {e:?}")))
        })
        .collect::<LibResult<Vec<_>>>()?;
    let inputs = Inputs::try_new(note_ids)
        .map_err(|e| LibError::new(STATUS_DYN_ERROR, format!("Invalid deposit inputs: {e:?}")))?;
    let meta = Metadata::try_new(metadata.to_vec(), u32::MAX)
        .map_err(|e| LibError::new(STATUS_DYN_ERROR, format!("Invalid metadata: {e:?}")))?;
    let deposit = DepositOp {
        channel_id: cid,
        inputs,
        metadata: meta,
    };
    let change_pk = parse_zk_pk(change_public_key)?;
    let funding_pks = funding_public_keys
        .iter()
        .map(parse_zk_pk)
        .collect::<LibResult<Vec<_>>>()?;
    let max_fee = GasCost::new(max_tx_fee);
    let rt = node.runtime_handle()?;
    let ow = node.overwatch_handle();
    let signed_tx = rt.block_on(async {
        let api = WalletApi::<NodeWallet, RuntimeServiceId>::from_overwatch_handle(ow).await;
        let tx_builder = MantleTxBuilder::new()
            .push_op(Op::ChannelDeposit(deposit))
            .map_err(|e| LibError::new(STATUS_DYN_ERROR, format!("Failed to push deposit op: {e}")))?;
        let TipResponse {
            tip: funded_tip,
            response: funded_tx_builder,
        } = api
            .fund_tx(Some(tip_id), tx_builder, change_pk, funding_pks, 0)
            .await
            .map_err(|e| LibError::new(STATUS_DYN_ERROR, format!("Failed to fund tx: {e}")))?;
        let tx_fee = funded_tx_builder
            .tx_fee()
            .map_err(|e| LibError::new(STATUS_DYN_ERROR, format!("Failed to compute tx fee: {e}")))?;
        if tx_fee > max_fee {
            return Err(LibError::new(
                STATUS_DYN_ERROR,
                format!("tx_fee({tx_fee}) exceeds max_tx_fee({max_fee})"),
            ));
        }
        let signed_tx = api
            .sign_tx(Some(funded_tip), funded_tx_builder)
            .await
            .map_err(|e| LibError::new(STATUS_DYN_ERROR, format!("Failed to sign tx: {e}")))?
            .response;
        mempool::add_tx(ow, signed_tx.clone(), Hashable::hash)
            .await
            .map_err(|e| {
                LibError::new(
                    STATUS_DYN_ERROR,
                    format!("Failed to add transaction to mempool: {e}"),
                )
            })?;
        Ok::<_, LibError>(signed_tx)
    })?;
    Ok(signed_tx.hash().0)
}

pub fn wallet_fund_tx(
    node: &NodeHandle,
    request: WalletFundRequestBody,
) -> LibResult<WalletFundResponseBody> {
    let rt = node.runtime_handle()?;
    let ow = node.overwatch_handle();
    rt.block_on(async {
        let api = WalletApi::<NodeWallet, RuntimeServiceId>::from_overwatch_handle(ow).await;
        let TipResponse {
            tip,
            response: funded_tx_builder,
        } = api
            .fund_tx(
                request.tip,
                request.tx_builder,
                request.change_public_key,
                request.funding_public_keys,
                request.priority_fee_percent,
            )
            .await
            .map_err(|e| LibError::new(STATUS_DYN_ERROR, format!("Failed to fund tx: {e}")))?;
        let tx_fee = funded_tx_builder
            .tx_fee()
            .map_err(|e| LibError::new(STATUS_DYN_ERROR, format!("Failed to compute tx fee: {e}")))?;
        if tx_fee > request.max_tx_fee {
            return Err(LibError::new(
                STATUS_DYN_ERROR,
                format!("tx_fee({tx_fee}) exceeds max_tx_fee({})", request.max_tx_fee),
            ));
        }
        let funding_note_pks: Vec<ZkPublicKey> = funded_tx_builder
            .ledger_inputs()
            .iter()
            .map(|utxo| utxo.note.pk)
            .collect();
        let funded_tx = funded_tx_builder
            .build(node.tx_fork_digest_in_force().await?)
            .map_err(|e| LibError::new(STATUS_DYN_ERROR, format!("Failed to build funded tx: {e}")))?;
        let transfer_proof = if funding_note_pks.is_empty() {
            None
        } else {
            let tx_hash = funded_tx.hash();
            let sig = api
                .sign_tx_with_zk(tx_hash, funding_note_pks)
                .await
                .map_err(|e| {
                    LibError::new(STATUS_DYN_ERROR, format!("Failed to sign fee transfer: {e}"))
                })?;
            Some(OpProof::ZkSig(sig))
        };
        Ok(WalletFundResponseBody {
            tip,
            funded_tx,
            transfer_proof,
        })
    })
}

pub fn submit_signed_transaction(
    node: &NodeHandle,
    signed_tx: NodeSignedOps<Unverified, StandardMode>,
) -> LibResult<[u8; 32]> {
    let preverified = signed_tx.preverify().map_err(|e| {
        LibError::new(
            STATUS_VALIDATION_ERROR,
            format!("Failed to preverify signed transaction: {e}"),
        )
    })?;
    let tx_hash = preverified.hash().0;
    let rt = node.runtime_handle()?;
    let ow = node.overwatch_handle();
    rt.block_on(async {
        mempool::add_tx(ow, preverified, Hashable::hash)
            .await
            .map_err(|e| {
                LibError::new(
                    STATUS_DYN_ERROR,
                    format!("Failed to add transaction to mempool: {e}"),
                )
            })
    })?;
    Ok(tx_hash)
}

pub fn leader_claim(node: &NodeHandle) -> LibResult<[u8; 32]> {
    let rt = node.runtime_handle()?;
    let ow = node.overwatch_handle();
    let tx_hash = rt.block_on(async {
        let relay = ow
            .relay::<NodeLeaderService>()
            .await
            .map_err(|e| LibError::new(STATUS_RELAY_ERROR, format!("Failed to get ChainLeader relay: {e}")))?;
        ChainLeaderSerivceApi::<NodeLeaderService, RuntimeServiceId>::new(relay)
            .claim()
            .await
            .map_err(|e| LibError::new(STATUS_SERVICE_ERROR, format!("Failed to claim leader rewards: {e}")))
    })?;
    Ok(tx_hash.0)
}

pub fn pow_claim(node: &NodeHandle, claim_address: Option<&[u8; 32]>) -> LibResult<[u8; 32]> {
    let addr = match claim_address {
        Some(a) => Some(parse_zk_pk(a)?),
        None => None,
    };
    let rt = node.runtime_handle()?;
    let ow = node.overwatch_handle();
    let res = rt.block_on(async {
        api_pow::claim::<PoWService, RuntimeServiceId>(ow, addr)
            .await
            .map_err(|e| LibError::new(STATUS_SERVICE_ERROR, format!("Failed to claim PoW rewards: {e}")))
    })?;
    let tx_hash = res.tx_hash.ok_or_else(|| {
        LibError::new(STATUS_NOT_FOUND, "No PoW rewards available to claim.")
    })?;
    Ok(tx_hash.0)
}

pub fn blend_join_as_core_node(
    node: &NodeHandle,
    locator_str: &str,
    service_note_id: Option<&[u8; 32]>,
) -> LibResult<[u8; 32]> {
    let locator = locator_str
        .parse::<Locator>()
        .map_err(|_| LibError::new(STATUS_VALIDATION_ERROR, "`locator` is not a valid locator."))?;
    let note_id = match service_note_id {
        Some(b) => Some(
            fr_from_bytes(b)
                .map(CoreNoteId)
                .map_err(|_| LibError::new(STATUS_VALIDATION_ERROR, "Invalid `service_note_id` bytes."))?,
        ),
        None => None,
    };
    let rt = node.runtime_handle()?;
    let ow = node.overwatch_handle();
    let submission: SdpSubmission = rt.block_on(async {
        blend_join_network::<BlendService<RuntimeServiceId>, NodeWallet, RuntimeServiceId>(
            ow, locator, note_id,
        )
        .await
        .map_err(|e| {
            let code = match e {
                JoinError::Internal(_) => STATUS_RELAY_ERROR,
                JoinError::KeyNotInWallet(_) | JoinError::NoServiceNote { .. } => STATUS_NOT_FOUND,
            };
            LibError::new(code, format!("Failed to join blend network: {e}"))
        })
    })?;
    let decl_id: DeclarationId = submission.declaration_id;
    Ok(decl_id.0)
}

pub fn blend_withdraw(node: &NodeHandle) -> LibResult<([u8; 32], u32)> {
    let ow = node.overwatch_handle();
    let rt = node.runtime_handle()?;
    rt.block_on(async {
        let current_epoch = get_online_epoch(ow).await?;
        let SdpStatus { participation, .. } = make_sdp_request(ow, |reply_channel| {
            SdpMessage::GetStatus { reply_channel }
        })
        .await?;
        let live_id = participation
            .and_then(|p| p.live())
            .ok_or_else(|| {
                LibError::new(
                    STATUS_NOT_FOUND,
                    "The node has no live Blend declaration to withdraw.",
                )
            })?;
        let SdpSubmission { tx_id, .. } = make_sdp_request(ow, |reply_channel| {
            SdpMessage::PostWithdrawal {
                declaration_id: live_id,
                reply_channel,
            }
        })
        .await?
        .map_err(|e| LibError::new(STATUS_SERVICE_ERROR, format!("Failed to withdraw: {e}")))?;
        let tx_hash = tx_id.ok_or_else(|| {
            LibError::new(STATUS_SERVICE_ERROR, "The withdrawal was not submitted.")
        })?;
        let unlocks_at_epoch: u32 = current_epoch.strict_add(WITHDRAWAL_UNLOCK_DELAY).into();
        Ok((tx_hash.0, unlocks_at_epoch))
    })
}

// --- Keys (no node needed; library error text is discarded so keystore is never quoted) ---

pub fn generate_key_in_file(keystore_tmp: &str, key_type: u32, title: &str) -> Result<String, i32> {
    let kt = match key_type {
        0 => NodeKeyType::Ed25519,
        1 => NodeKeyType::Zk,
        _ => return Err(STATUS_VALIDATION_ERROR),
    };
    let args = GenerateKeyArgs::new(
        PathBuf::from(keystore_tmp),
        kt,
        Some(title.to_owned()),
        true,
    );
    match panic::catch_unwind(AssertUnwindSafe(|| lb_node::cli::keys::generate_key(args))) {
        Ok(Ok(id)) => Ok(id),
        Ok(Err(_)) => Err(STATUS_CONFIG_ERROR),
        Err(_) => Err(STATUS_RUNTIME_ERROR),
    }
}

pub fn add_key_in_file(
    keystore_tmp: &str,
    key_type: u32,
    hex_secret: &str,
    title: &str,
) -> Result<(), i32> {
    let key: Key = match key_type {
        0 => {
            let sk = lb_node::config::parse_hex_ed25519_key(hex_secret)
                .map_err(|_| STATUS_VALIDATION_ERROR)?;
            let bytes: [u8; 32] = sk.as_ref().try_into().map_err(|_| STATUS_VALIDATION_ERROR)?;
            Ed25519Key::from(UnsecuredEd25519Key::from_bytes(&bytes)).into()
        }
        1 => {
            let zk = lb_node::config::parse_hex_zk_key(hex_secret)
                .map_err(|_| STATUS_VALIDATION_ERROR)?;
            ZkKey::from(zk).into()
        }
        _ => return Err(STATUS_VALIDATION_ERROR),
    };
    let args = AddKeyArgs::new(
        PathBuf::from(keystore_tmp),
        Some(title.to_owned()),
        &key,
        true,
    );
    match panic::catch_unwind(AssertUnwindSafe(|| run_add_key(args))) {
        Ok(Ok(())) => Ok(()),
        Ok(Err(_)) => Err(STATUS_CONFIG_ERROR),
        Err(_) => Err(STATUS_RUNTIME_ERROR),
    }
}

// Re-export core types needed by `engine.rs` / `convert.rs` / `tests.rs`.
pub type CoreBlockUnverified = CoreBlock<NodeSignedOps<Unverified, StandardMode>>;
pub type CoreSignedTxUnverified = NodeSignedOps<Unverified, StandardMode>;
pub type CoreProcessedBlock = BlockWithChainState<NodeSignedOps<Preverified, StandardMode>>;
pub type CoreLibBlock = LibBlockInfo;
pub type CoreBlockEvents = CoreEvents;
pub type CoreChannel = CoreChannelState;
pub type CoreBlendInfo = BlendNetworkInfo<PeerId>;
pub type CoreFundRequest = WalletFundRequestBody;
pub type CoreFundResponse = WalletFundResponseBody;
