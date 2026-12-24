//! The node's side of the two public interfaces: what `crate::public` needs,
//! asked of the node's own services.
//!
//! Nothing here touches the wallet, the keys or the settings of the node.

use std::collections::HashSet;
use std::num::NonZeroUsize;
use std::sync::Arc;
use std::time::{Duration, Instant};

use futures::StreamExt as _;
use lb_binary_codec::canonical::BinaryEncode as _;
use lb_chain_service::{CryptarchiaInfo as CoreCryptarchiaInfo, PhaseTag, State};
use lb_core::{
    events::Events as CoreEvents,
    header::HeaderId,
    mantle::{
        SignedOps, TxHash,
        channel::ChannelState as CoreChannelState,
        ledger::verification_mode::{GenesisMode, StandardMode},
        ops::channel::ChannelId,
        traits::{Hashable as _, MantleTx as _},
        transactions::{genesis_tx::GenesisTx, states::Unverified},
    },
};
use lb_cryptarchia_engine::Slot;
use lb_ledger::{LedgerState, config::EraScheduledConfig};
use lb_node::{
    RuntimeServiceId,
    config::{RunConfig, cryptarchia::ServiceConfig as ChainConfig},
    generic_services::TxMempoolService,
};
use lb_services_utils::overwatch::RecoveryData;
use lb_storage_service::api::StorageApi;
use lb_tx_service::{
    MempoolMsg,
    backend::{MempoolError, Status},
};
use tokio::sync::oneshot;

use super::{
    LibError, LibResult, NodeChainApi, NodeHandle, STATUS_CHANNEL_RECV_ERROR,
    STATUS_CHANNEL_SEND_ERROR, STATUS_CONFIG_ERROR, STATUS_NOT_FOUND, STATUS_RELAY_ERROR,
    STATUS_SERVICE_ERROR,
};
use crate::generated::blockchain_module_types::blockchain_public_read as r;
use crate::public::{self, EFFECTS_BLOCKS, EffectsData, EffectsPage, RawTransaction, TermsData};
use crate::sending::{
    CheckedTx, NoJudgement, Refusal, SendAnswer, SendLimits, Verdict, fork_pending,
};

/// A transaction as the node stores it, read without checking it again.
type StoredTx = SignedOps<Unverified, StandardMode>;
type Store = StorageApi<StoredTx>;

/// Why one attempt gave no answer.
enum Halt {
    /// The chain moved between two questions, or the node lacks a block it
    /// should have. Asking again may help, once.
    Moved(String),
    Failed(LibError),
}

impl From<LibError> for Halt {
    fn from(e: LibError) -> Self {
        Self::Failed(e)
    }
}

fn service_error(what: &str, error: impl std::fmt::Display) -> LibError {
    LibError::new(STATUS_SERVICE_ERROR, format!("{what}: {error}"))
}

fn moved(what: impl Into<String>) -> Halt {
    Halt::Moved(what.into())
}

/// The node's blocks above the last final one, the tip last. Kept for the tip
/// it was made at: a walk of them is work for the node's chain service, and
/// callers the operator does not know can ask for it.
pub(super) struct OpenBlocks {
    tip: HeaderId,
    lib: HeaderId,
    ids: Arc<Vec<HeaderId>>,
}

async fn open_blocks(
    node: &NodeHandle,
    chain: &NodeChainApi,
    info: &CoreCryptarchiaInfo,
) -> Result<Arc<Vec<HeaderId>>, Halt> {
    {
        let kept = node.open_blocks.lock().unwrap_or_else(|e| e.into_inner());
        if let Some(k) = kept
            .as_ref()
            .filter(|k| k.tip == info.tip && k.lib == info.lib)
        {
            return Ok(Arc::clone(&k.ids));
        }
    }
    let mut stream = chain
        .get_headers(Some(info.tip), Some(info.lib))
        .await
        .map_err(|e| service_error("Failed to list the node's blocks", e))?;
    let mut ids = Vec::new();
    while let Some(id) = stream.next().await {
        ids.push(id.map_err(|e| moved(format!("the path to the last final block broke: {e}")))?);
    }
    if ids.pop() != Some(info.lib) {
        return Err(moved("the path does not end at the last final block"));
    }
    ids.reverse();
    let ids = Arc::new(ids);
    *node.open_blocks.lock().unwrap_or_else(|e| e.into_inner()) = Some(OpenBlocks {
        tip: info.tip,
        lib: info.lib,
        ids: Arc::clone(&ids),
    });
    Ok(ids)
}

async fn ledger_at(chain: &NodeChainApi, id: HeaderId) -> Result<LedgerState, Halt> {
    chain
        .get_ledger_state(id)
        .await
        .map_err(|e| service_error("Failed to read the ledger", e))?
        .ok_or_else(|| moved("the node no longer has the ledger of a block"))
}

async fn node_info(chain: &NodeChainApi) -> LibResult<(CoreCryptarchiaInfo, i32)> {
    let info = chain.info().await.map_err(|e| {
        LibError::new(
            STATUS_RELAY_ERROR,
            format!("Failed to read the node's state: {e}"),
        )
    })?;
    let mode = if matches!(info.phase, PhaseTag::AwaitingGenesisTime) {
        2
    } else {
        match info.cryptarchia_info.state {
            State::Bootstrapping => 0,
            State::Online => 1,
        }
    };
    Ok((info.cryptarchia_info, mode))
}

/// Tries twice: the tip may change while an answer is put together.
macro_rules! twice {
    ($attempt:expr) => {
        match $attempt.await {
            Err(Halt::Moved(first)) => match $attempt.await {
                Err(Halt::Moved(again)) => Err(LibError::new(
                    STATUS_SERVICE_ERROR,
                    format!("the chain could not be read in one piece: {first}; then: {again}"),
                )),
                Err(Halt::Failed(e)) => Err(e),
                Ok(v) => Ok(v),
            },
            Err(Halt::Failed(e)) => Err(e),
            Ok(v) => Ok(v),
        }
    };
}

// --- chain_effects -------------------------------------------------------------------

pub fn chain_effects(
    node: &NodeHandle,
    from_slot: u64,
    tip: Option<[u8; 32]>,
    budget: usize,
) -> LibResult<EffectsData> {
    let rt = node.runtime_handle()?;
    let tip = tip.map(HeaderId::from);
    rt.block_on(async { twice!(effects_once(node, from_slot, tip, budget)) })
}

/// The branch an answer is of: the asked tip and the blocks above the last
/// final one that lead to it.
struct Branch {
    tip: HeaderId,
    /// The last slot of the branch's final part.
    final_to: Slot,
    open: Vec<HeaderId>,
}

async fn branch_of(
    node: &NodeHandle,
    chain: &NodeChainApi,
    store: &Store,
    info: &CoreCryptarchiaInfo,
    asked: Option<HeaderId>,
) -> Result<Branch, Halt> {
    let open = open_blocks(node, chain, info).await?;
    let tip = asked.unwrap_or(info.tip);
    if tip == info.tip {
        return Ok(Branch {
            tip,
            final_to: info.lib_slot,
            open: open.to_vec(),
        });
    }
    if let Some(at) = open.iter().position(|id| *id == tip) {
        return Ok(Branch {
            tip,
            final_to: info.lib_slot,
            open: open[..=at].to_vec(),
        });
    }
    // Not above the last final block: then it is final itself, or on no branch
    // of the node's.
    let not_found = || {
        Halt::Failed(LibError::new(
            STATUS_NOT_FOUND,
            "The tip asked for is not on the node's branch.",
        ))
    };
    let slot = if tip == node.genesis_id() {
        Slot::genesis()
    } else {
        store
            .try_get_block(&tip)
            .await
            .map_err(|e| service_error("Failed to read a block", e))?
            .ok_or_else(not_found)?
            .header()
            .slot()
    };
    if slot > info.lib_slot {
        return Err(not_found());
    }
    if slot != Slot::genesis() {
        let there = store
            .get_immutable_block_id(slot)
            .await
            .map_err(|e| service_error("Failed to read the final blocks", e))?;
        if there != Some(tip) {
            return Err(not_found());
        }
    }
    Ok(Branch {
        tip,
        final_to: slot,
        open: Vec::new(),
    })
}

async fn final_ids(
    store: &Store,
    from: Slot,
    to: Slot,
    limit: usize,
    descending: bool,
) -> LibResult<Vec<HeaderId>> {
    let Some(limit) = NonZeroUsize::new(limit) else {
        return Ok(Vec::new());
    };
    if from > to {
        return Ok(Vec::new());
    }
    store
        .scan_immutable_block_ids(from..=to, limit, descending)
        .await
        .map_err(|e| service_error("Failed to read the final blocks", e))
}

/// The first of `open` at or after `from`. Slots only grow along a branch.
async fn first_at(chain: &NodeChainApi, open: &[HeaderId], from: Slot) -> Result<usize, Halt> {
    let (mut lo, mut hi) = (0, open.len());
    while lo < hi {
        let mid = lo + (hi - lo) / 2;
        if ledger_at(chain, open[mid]).await?.slot() < from {
            lo = mid + 1;
        } else {
            hi = mid;
        }
    }
    Ok(lo)
}

async fn effects_once(
    node: &NodeHandle,
    from_slot: u64,
    asked: Option<HeaderId>,
    budget: usize,
) -> Result<EffectsData, Halt> {
    let ow = node.overwatch_handle();
    let chain = NodeChainApi::from_overwatch_handle(ow).await;
    let store = Store::from_overwatch_handle(ow).await.map_err(|e| {
        LibError::new(
            STATUS_RELAY_ERROR,
            format!("Failed to reach the store: {e}"),
        )
    })?;
    let (info, _) = node_info(&chain).await?;
    let branch = branch_of(node, &chain, &store, &info, asked).await?;
    let genesis = node.genesis_id();
    let first_slot = Slot::from(1);
    let most = EFFECTS_BLOCKS + 1; // one more than an answer takes shows that there is more

    // `ids`: the blocks to give, in slot order. `before`: the block that must
    // come right before the first of them. With it, and with every block
    // naming its parent, a block that is missing cannot go unnoticed.
    let from = Slot::from(from_slot);
    let mut ids = Vec::new();
    let mut before = None;
    let open_at = if from <= branch.final_to {
        if from_slot == 0 {
            ids.push(genesis);
        } else {
            let below = final_ids(&store, first_slot, Slot::from(from_slot - 1), 1, true).await?;
            before = Some(below.first().copied().unwrap_or(genesis));
        }
        let start = from.max(first_slot);
        ids.extend(final_ids(&store, start, branch.final_to, most - ids.len(), false).await?);
        0
    } else {
        let at = first_at(&chain, &branch.open, from).await?;
        before = Some(match at.checked_sub(1) {
            // Or the search went too far, and blocks would be left out.
            Some(i) if ledger_at(&chain, branch.open[i]).await?.slot() >= from => {
                return Err(moved("the block before the range lies in it"));
            }
            Some(i) => branch.open[i],
            None if branch.open.is_empty() => branch.tip,
            None => info.lib,
        });
        at
    };
    let room = most - ids.len();
    ids.extend(branch.open[open_at..].iter().take(room));

    let mut page = EffectsPage::new(budget);
    for (n, id) in ids.iter().enumerate() {
        if n == EFFECTS_BLOCKS {
            page.next_slot = page.blocks.last().map(|b| b.slot + 1);
            break;
        }
        let block = if *id == genesis {
            genesis_effects(node)?
        } else {
            stored_effects(&store, *id).await?
        };
        if before.is_some_and(|b| <[u8; 32]>::from(b) != block.parent_id.0) {
            return Err(moved(format!(
                "the block at slot {} does not follow",
                block.slot
            )));
        }
        if block.slot < from_slot {
            return Err(moved("a block lies before the range"));
        }
        if !page.push(block) {
            break;
        }
        before = Some(*id);
    }
    if page.next_slot.is_none() && before != Some(branch.tip) {
        return Err(moved("the blocks end before the tip"));
    }
    Ok(EffectsData {
        tip: branch.tip.into(),
        lib: info.lib.into(),
        lib_slot: u64::from(info.lib_slot),
        blocks: page.blocks,
        next_slot: page.next_slot,
    })
}

async fn stored_effects(store: &Store, id: HeaderId) -> Result<r::BlockEffects, Halt> {
    let block = store
        .try_get_block(&id)
        .await
        .map_err(|e| service_error("Failed to read a block", e))?
        .ok_or_else(|| moved("the node lacks a block of its branch"))?;
    let events = store
        .get_block_events(&id)
        .await
        .ok_or_else(|| moved("the node lacks the events of a block"))?;
    let header = block.header();
    public::block_effects(
        id.into(),
        header.parent().into(),
        u64::from(header.slot()),
        block.transactions_iter().map(|tx| (tx.hash().0, tx)),
        &events,
    )
    .map_err(|e| Halt::Failed(service_error("A block's effects", e)))
}

/// The chain's first block. The node has it from its deployment, not in its
/// store, and it left no events.
fn genesis_effects(node: &NodeHandle) -> LibResult<r::BlockEffects> {
    let genesis = node.deployment.genesis_block();
    let header = genesis.as_ref().header();
    let tx = genesis.genesis_tx();
    public::block_effects(
        header.id().into(),
        header.parent().into(),
        u64::from(header.slot()),
        std::iter::once((tx.hash().0, tx)),
        &CoreEvents::new(),
    )
    .map_err(|e| service_error("The first block's effects", e))
}

// --- transaction_terms ---------------------------------------------------------------

pub fn transaction_terms(node: &NodeHandle) -> LibResult<TermsData> {
    let rt = node.runtime_handle()?;
    rt.block_on(async { twice!(terms_once(node)) })
}

async fn terms_once(node: &NodeHandle) -> Result<TermsData, Halt> {
    let chain = NodeChainApi::from_overwatch_handle(node.overwatch_handle()).await;
    let (info, mode) = node_info(&chain).await?;
    let state = ledger_at(&chain, info.tip).await?;
    let prices = state.get_gas_prices();
    // What a transaction made now must carry is the rule of the slot it is now.
    let now = node.current_tick().await?;
    let config = chain
        .get_ledger_config(now.slot)
        .await
        .map_err(|e| service_error("Failed to read the ledger's rules", e))?;
    let fork_digest = node.tx_fork_digest_of(now.era)?;
    Ok(TermsData {
        chain_id: node.deployment.chain_id().into_inner(),
        mode,
        tip: info.tip.into(),
        tip_slot: u64::from(state.slot()),
        lib: info.lib.into(),
        lib_slot: u64::from(info.lib_slot),
        fork_digest: fork_digest.map(Into::into),
        execution_gas_price: prices.execution_base_gas_price.into_inner(),
        storage_gas_price: prices.storage_gas_price.into_inner(),
        gas_profile: config.gas_profile,
        max_operation_data: config.max_op_data_size,
    })
}

// --- channel_view --------------------------------------------------------------------

pub fn channel_view(
    node: &NodeHandle,
    channel_id: &[u8; 32],
) -> LibResult<([u8; 32], CoreChannelState)> {
    let rt = node.runtime_handle()?;
    let id = ChannelId::from(*channel_id);
    rt.block_on(async { twice!(channel_once(node, &id)) })
}

async fn channel_once(
    node: &NodeHandle,
    id: &ChannelId,
) -> Result<([u8; 32], CoreChannelState), Halt> {
    let chain = NodeChainApi::from_overwatch_handle(node.overwatch_handle()).await;
    let (info, _) = node_info(&chain).await?;
    let state = ledger_at(&chain, info.tip).await?;
    let channel = state
        .mantle_ledger()
        .channels()
        .channel_state(id)
        .cloned()
        .ok_or_else(|| LibError::new(STATUS_NOT_FOUND, "The channel does not exist at the tip."))?;
    Ok((info.tip.into(), channel))
}

// --- raw_transaction -----------------------------------------------------------------

pub fn raw_transaction(
    node: &NodeHandle,
    tx_hash: &[u8; 32],
    header_id: Option<&[u8; 32]>,
) -> LibResult<RawTransaction> {
    let rt = node.runtime_handle()?;
    let hash = TxHash::from(*tx_hash);
    rt.block_on(async {
        match header_id {
            Some(id) => raw_in_block(node, hash, HeaderId::from(*id)).await,
            None => raw_waiting(node, hash).await,
        }
    })
}

fn no_transaction() -> LibError {
    LibError::new(STATUS_NOT_FOUND, "No such transaction was found.")
}

fn raw_of(tx: &StoredTx) -> RawTransaction {
    RawTransaction {
        fork_digest: tx.fork_digest().map(Into::into),
        bytes: tx.encode_to_vec(),
    }
}

async fn raw_in_block(node: &NodeHandle, hash: TxHash, id: HeaderId) -> LibResult<RawTransaction> {
    if id == node.genesis_id() {
        return raw_genesis(node, hash);
    }
    let store = Store::from_overwatch_handle(node.overwatch_handle())
        .await
        .map_err(|e| {
            LibError::new(
                STATUS_RELAY_ERROR,
                format!("Failed to reach the store: {e}"),
            )
        })?;
    let block = store
        .try_get_block(&id)
        .await
        .map_err(|e| service_error("Failed to read a block", e))?
        .ok_or_else(no_transaction)?;
    block
        .transactions_iter()
        .find(|tx| tx.hash() == hash)
        .map(raw_of)
        .ok_or_else(no_transaction)
}

/// The first block's transaction has a type of its own, which does not encode
/// itself. Its serial form is that of the signed operations it holds.
fn raw_genesis(node: &NodeHandle, hash: TxHash) -> LibResult<RawTransaction> {
    let tx = node.deployment.genesis_block().genesis_tx();
    if tx.hash() != hash {
        return Err(no_transaction());
    }
    Ok(RawTransaction {
        fork_digest: tx.fork_digest().map(Into::into),
        bytes: genesis_bytes(tx).map_err(|e| service_error("The first block's transaction", e))?,
    })
}

pub fn genesis_bytes(tx: &GenesisTx) -> Result<Vec<u8>, serde_json::Error> {
    let signed: SignedOps<Unverified, GenesisMode> =
        serde_json::from_value(serde_json::to_value(tx)?)?;
    Ok(signed.encode_to_vec())
}

/// The transactions that wait, and those the node still holds because their
/// block is not final. The store also has transactions that never entered a
/// block, so the node's waiting list decides.
async fn raw_waiting(node: &NodeHandle, hash: TxHash) -> LibResult<RawTransaction> {
    if !matches!(
        pool_status(node, vec![hash]).await?.as_slice(),
        [Status::Pending | Status::Retained]
    ) {
        return Err(no_transaction());
    }
    let ow = node.overwatch_handle();
    lb_api_service::http::mantle::get_transaction::<StoredTx, RuntimeServiceId>(ow, hash)
        .await
        .map_err(|e| service_error("Failed to read a transaction", e))?
        .as_ref()
        .map(raw_of)
        .ok_or_else(no_transaction)
}

/// Whether the node's waiting list holds each of `hashes`.
pub(super) async fn pool_status(node: &NodeHandle, hashes: Vec<TxHash>) -> LibResult<Vec<Status>> {
    let relay = node
        .overwatch_handle()
        .relay::<TxMempoolService<RuntimeServiceId>>()
        .await
        .map_err(|e| {
            LibError::new(
                STATUS_RELAY_ERROR,
                format!("Failed to reach the waiting list: {e}"),
            )
        })?;
    let (reply_channel, receiver) = oneshot::channel();
    relay
        .send(MempoolMsg::Status {
            items: hashes,
            reply_channel,
        })
        .await
        .map_err(|e| {
            LibError::new(
                STATUS_CHANNEL_SEND_ERROR,
                format!("Failed to ask the waiting list: {e}"),
            )
        })?;
    receiver.await.map_err(|e| {
        LibError::new(
            STATUS_CHANNEL_RECV_ERROR,
            format!("The waiting list did not answer: {e}"),
        )
    })
}

// --- send_transaction ----------------------------------------------------------------

/// The ledger's rules of every era, put together as the node does it when it
/// starts its own services.
pub(super) fn ledger_rules(run_config: &RunConfig) -> Arc<EraScheduledConfig> {
    let (_, leader) = ChainConfig {
        user: run_config.user.cryptarchia.clone(),
    }
    .into_cryptarchia_services_settings(
        run_config.deployment.era_schedule(),
        run_config.deployment.genesis_block(),
        &RecoveryData::default(),
    );
    leader.era_schedule
}

/// Checks a stranger's transaction and hands it to the node, which sends it
/// on. One worker calls this, so the checks see one transaction after another.
pub fn send_transaction(
    node: &NodeHandle,
    limits: &SendLimits,
    bytes: &[u8],
) -> LibResult<SendAnswer> {
    let rt = node.runtime_handle()?;
    let mut desk = node.desk.lock().unwrap_or_else(|e| e.into_inner());
    rt.block_on(async {
        let chain = NodeChainApi::from_overwatch_handle(node.overwatch_handle()).await;
        let (info, mode) = node_info(&chain).await?;
        if mode != 1 {
            return Ok(SendAnswer::Unavailable(NoJudgement::NotOnline));
        }
        let eras = node.ledger_rules.as_ref();
        // `transaction_terms` gives the rules of now in that time.
        let now = node.current_tick().await?;
        if fork_pending(eras, info.slot, now.slot) {
            return Ok(SendAnswer::Unavailable(NoJudgement::ForkPending));
        }
        if !desk.is_at(info.tip) {
            let Some(ledger) = chain
                .get_ledger_state(info.tip)
                .await
                .map_err(|e| service_error("Failed to read the ledger", e))?
            else {
                return Err(service_error("The ledger", "the node lacks it for its tip"));
            };
            let held = desk.waiting();
            let waiting: HashSet<TxHash> = if held.is_empty() {
                HashSet::new()
            } else {
                let statuses = pool_status(node, held.clone()).await?;
                held.into_iter()
                    .zip(statuses)
                    .filter(|(_, status)| matches!(status, Status::Pending))
                    .map(|(hash, _)| hash)
                    .collect()
            };
            desk.move_to(info.tip, ledger, eras, |hash| waiting.contains(hash));
        }
        // Strangers cause these lines, so at most one a second.
        let log = |why: &str| {
            let mut last = node
                .refusal_logged
                .lock()
                .unwrap_or_else(|e| e.into_inner());
            if last.is_none_or(|t| t.elapsed() >= Duration::from_secs(1)) {
                *last = Some(Instant::now());
                let why = crate::module::clip(why, 512);
                crate::module::log(&format!("send_transaction: refused by {why}"));
            }
        };
        match desk.check(limits, eras, bytes, Instant::now(), log) {
            Verdict::Answer(answer) => Ok(answer),
            Verdict::Again(held) => {
                let (hash, tx) = *held;
                Ok(match hand_on(node, hash, tx).await? {
                    Some(refusal) => {
                        desk.let_go(&hash);
                        SendAnswer::Refused(refusal)
                    }
                    None => {
                        desk.handed_again(&hash, Instant::now());
                        SendAnswer::Submitted(hash.0)
                    }
                })
            }
            Verdict::Pass(passed) => {
                Ok(match hand_on(node, passed.hash, passed.tx.clone()).await? {
                    Some(refusal) => SendAnswer::Refused(refusal),
                    None => {
                        let hash = passed.hash.0;
                        desk.keep(*passed, Instant::now());
                        SendAnswer::Submitted(hash)
                    }
                })
            }
        }
    })
}

/// Puts a checked transaction on the node's waiting list, which also sends it
/// to the network. The list's own rules are narrower than a block's.
async fn hand_on(node: &NodeHandle, key: TxHash, tx: CheckedTx) -> LibResult<Option<Refusal>> {
    let relay = node
        .overwatch_handle()
        .relay::<TxMempoolService<RuntimeServiceId>>()
        .await
        .map_err(|e| {
            LibError::new(
                STATUS_RELAY_ERROR,
                format!("Failed to reach the waiting list: {e}"),
            )
        })?;
    let (reply_channel, receiver) = oneshot::channel();
    relay
        .send(MempoolMsg::Add {
            payload: tx,
            key,
            reply_channel,
        })
        .await
        .map_err(|e| {
            LibError::new(
                STATUS_CHANNEL_SEND_ERROR,
                format!("Failed to ask the waiting list: {e}"),
            )
        })?;
    let answer = receiver.await.map_err(|e| {
        LibError::new(
            STATUS_CHANNEL_RECV_ERROR,
            format!("The waiting list did not answer: {e}"),
        )
    })?;
    match answer {
        // For a key the list has, the service tries to send the bytes again
        // and answers ok; the error is named for completeness.
        Ok(()) | Err(MempoolError::ExistingItem) => Ok(None),
        Err(MempoolError::UnacceptedForkDigest(_)) => Ok(Some(Refusal::WrongFork)),
        Err(
            MempoolError::ItemTooLarge { .. }
            | MempoolError::InscriptionTooLarge { .. }
            | MempoolError::MetadataTooLarge { .. }
            | MempoolError::Expired,
        ) => Ok(Some(Refusal::NotValid)),
        Err(e @ (MempoolError::StorageError(_) | MempoolError::DynamicPoolError(_))) => {
            Err(service_error("The waiting list", e))
        }
    }
}

impl NodeHandle {
    fn genesis_id(&self) -> HeaderId {
        self.deployment.genesis_block().as_ref().header().id()
    }

    fn tx_fork_digest_of(
        &self,
        era: lb_core::era::Era,
    ) -> LibResult<Option<lb_core::era::ForkDigest>> {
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
}
