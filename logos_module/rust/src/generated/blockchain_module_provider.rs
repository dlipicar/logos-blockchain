// blockchain_module_provider.rs: the shared-mode provider trait, C converters and runtime
// bridge of module blockchain_module, rendered by logos-sdk-gen from description format version 1.
// A sibling of blockchain_module_types. Do not edit.
#![allow(dead_code, missing_docs, missing_debug_implementations, missing_copy_implementations, non_camel_case_types, non_snake_case, non_upper_case_globals, unreachable_pub, unused_braces, unused_imports, unused_mut, unused_parens, unused_unsafe, unused_qualifications, unused_results, unused_variables, trivial_casts, trivial_numeric_casts, clippy::all, clippy::pedantic, clippy::nursery, clippy::restriction)]

use super::blockchain_module_types as t__;
use ::logos_sdk as sdk__;

/// The shared-mode provider trait for this module (INTERFACE §2.6, §2.8).
#[rustfmt::skip]
pub trait Provider: Send + Sync + 'static {
    /// Initializes a module instance with its checked configuration.
    fn init(init: sdk__::provider::ModuleInit, config: t__::configuration::blockchain_config::Root) -> ::core::result::Result<Self, sdk__::failure::Failure> where Self: Sized;
    /// Optional teardown hook run during `_MODULE_destroy`.
    fn destroy(self) where Self: Sized {}
    /// Handles `add_placed_key` (`blockchain.add_placed_key`).
    fn add_placed_key(&self, request: t__::blockchain::AddPlacedKeyRequest) -> ::core::result::Result<t__::blockchain::AddPlacedKeyResponse, sdk__::failure::Failure>;
    /// Handles `balance` (`blockchain.balance`).
    fn balance(&self, request: t__::blockchain::BalanceRequest) -> ::core::result::Result<t__::blockchain::BalanceResponse, sdk__::failure::Failure>;
    /// Handles `blend_info` (`blockchain.blend_info`).
    fn blend_info(&self, request: t__::blockchain::BlendInfoRequest) -> ::core::result::Result<t__::blockchain::BlendInfoResponse, sdk__::failure::Failure>;
    /// Handles `blend_join_as_core_node` (`blockchain.blend_join_as_core_node`).
    fn blend_join_as_core_node(&self, request: t__::blockchain::BlendJoinAsCoreNodeRequest) -> ::core::result::Result<t__::blockchain::BlendJoinAsCoreNodeResponse, sdk__::failure::Failure>;
    /// Handles `blend_requirements` (`blockchain.blend_requirements`).
    fn blend_requirements(&self, request: t__::blockchain::BlendRequirementsRequest) -> ::core::result::Result<t__::blockchain::BlendRequirementsResponse, sdk__::failure::Failure>;
    /// Handles `blend_rewards` (`blockchain.blend_rewards`).
    fn blend_rewards(&self, request: t__::blockchain::BlendRewardsRequest) -> ::core::result::Result<t__::blockchain::BlendRewardsResponse, sdk__::failure::Failure>;
    /// Handles `blend_status` (`blockchain.blend_status`).
    fn blend_status(&self, request: t__::blockchain::BlendStatusRequest) -> ::core::result::Result<t__::blockchain::BlendStatusResponse, sdk__::failure::Failure>;
    /// Handles `blend_withdraw` (`blockchain.blend_withdraw`).
    fn blend_withdraw(&self, request: t__::blockchain::BlendWithdrawRequest) -> ::core::result::Result<t__::blockchain::BlendWithdrawResponse, sdk__::failure::Failure>;
    /// Handles `block` (`blockchain.block`).
    fn block(&self, request: t__::blockchain::BlockRequest) -> ::core::result::Result<t__::blockchain::BlockResponse, sdk__::failure::Failure>;
    /// Handles `block_events` (`blockchain.block_events`).
    fn block_events(&self, request: t__::blockchain::BlockEventsRequest) -> ::core::result::Result<t__::blockchain::BlockEventsResponse, sdk__::failure::Failure>;
    /// Handles `blocks` (`blockchain.blocks`).
    fn blocks(&self, request: t__::blockchain::BlocksRequest) -> ::core::result::Result<t__::blockchain::BlocksResponse, sdk__::failure::Failure>;
    /// Handles `channel_deposit` (`blockchain.channel_deposit`).
    fn channel_deposit(&self, request: t__::blockchain::ChannelDepositRequest) -> ::core::result::Result<t__::blockchain::ChannelDepositResponse, sdk__::failure::Failure>;
    /// Handles `channel_deposit_with_notes` (`blockchain.channel_deposit_with_notes`).
    fn channel_deposit_with_notes(&self, request: t__::blockchain::ChannelDepositWithNotesRequest) -> ::core::result::Result<t__::blockchain::ChannelDepositWithNotesResponse, sdk__::failure::Failure>;
    /// Handles `channel_state` (`blockchain.channel_state`).
    fn channel_state(&self, request: t__::blockchain::ChannelStateRequest) -> ::core::result::Result<t__::blockchain::ChannelStateResponse, sdk__::failure::Failure>;
    /// Handles `claimable_vouchers` (`blockchain.claimable_vouchers`).
    fn claimable_vouchers(&self, request: t__::blockchain::ClaimableVouchersRequest) -> ::core::result::Result<t__::blockchain::ClaimableVouchersResponse, sdk__::failure::Failure>;
    /// Handles `collect_metrics` (`lcn.metrics_source.collect_metrics`).
    fn collect_metrics(&self, request: t__::lcn::metrics_source::CollectMetricsRequest) -> ::core::result::Result<t__::lcn::metrics_source::CollectMetricsResponse, sdk__::failure::Failure>;
    /// Handles `collect_open_metrics_text` (`lcn.metrics_source.collect_open_metrics_text`).
    fn collect_open_metrics_text(&self, request: t__::lcn::metrics_source::CollectOpenMetricsTextRequest) -> ::core::result::Result<t__::lcn::metrics_source::CollectOpenMetricsTextResponse, sdk__::failure::Failure>;
    /// Handles `cryptarchia_info` (`blockchain.cryptarchia_info`).
    fn cryptarchia_info(&self, request: t__::blockchain::CryptarchiaInfoRequest) -> ::core::result::Result<t__::blockchain::CryptarchiaInfoResponse, sdk__::failure::Failure>;
    /// Handles `deployment_info` (`blockchain.deployment_info`).
    fn deployment_info(&self, request: t__::blockchain::DeploymentInfoRequest) -> ::core::result::Result<t__::blockchain::DeploymentInfoResponse, sdk__::failure::Failure>;
    /// Handles `fork_digest` (`blockchain.fork_digest`).
    fn fork_digest(&self, request: t__::blockchain::ForkDigestRequest) -> ::core::result::Result<t__::blockchain::ForkDigestResponse, sdk__::failure::Failure>;
    /// Handles `generate_key` (`blockchain.generate_key`).
    fn generate_key(&self, request: t__::blockchain::GenerateKeyRequest) -> ::core::result::Result<t__::blockchain::GenerateKeyResponse, sdk__::failure::Failure>;
    /// Handles `known_addresses` (`blockchain.known_addresses`).
    fn known_addresses(&self, request: t__::blockchain::KnownAddressesRequest) -> ::core::result::Result<t__::blockchain::KnownAddressesResponse, sdk__::failure::Failure>;
    /// Handles `leader_aged_notes` (`blockchain.leader_aged_notes`).
    fn leader_aged_notes(&self, request: t__::blockchain::LeaderAgedNotesRequest) -> ::core::result::Result<t__::blockchain::LeaderAgedNotesResponse, sdk__::failure::Failure>;
    /// Handles `leader_claim` (`blockchain.leader_claim`).
    fn leader_claim(&self, request: t__::blockchain::LeaderClaimRequest) -> ::core::result::Result<t__::blockchain::LeaderClaimResponse, sdk__::failure::Failure>;
    /// Handles `network_info` (`blockchain.network_info`).
    fn network_info(&self, request: t__::blockchain::NetworkInfoRequest) -> ::core::result::Result<t__::blockchain::NetworkInfoResponse, sdk__::failure::Failure>;
    /// Handles `node_info` (`blockchain.node_info`).
    fn node_info(&self, request: t__::blockchain::NodeInfoRequest) -> ::core::result::Result<t__::blockchain::NodeInfoResponse, sdk__::failure::Failure>;
    /// Handles `open_metrics` (`blockchain.open_metrics`).
    fn open_metrics(&self, request: t__::blockchain::OpenMetricsRequest) -> ::core::result::Result<t__::blockchain::OpenMetricsResponse, sdk__::failure::Failure>;
    /// Handles `participation_data` (`blockchain.participation_data`).
    fn participation_data(&self, request: t__::blockchain::ParticipationDataRequest) -> ::core::result::Result<t__::blockchain::ParticipationDataResponse, sdk__::failure::Failure>;
    /// Handles `pow_claim` (`blockchain.pow_claim`).
    fn pow_claim(&self, request: t__::blockchain::PowClaimRequest) -> ::core::result::Result<t__::blockchain::PowClaimResponse, sdk__::failure::Failure>;
    /// Handles `pow_claimable_rewards` (`blockchain.pow_claimable_rewards`).
    fn pow_claimable_rewards(&self, request: t__::blockchain::PowClaimableRewardsRequest) -> ::core::result::Result<t__::blockchain::PowClaimableRewardsResponse, sdk__::failure::Failure>;
    /// Handles `pow_start_mining` (`blockchain.pow_start_mining`).
    fn pow_start_mining(&self, request: t__::blockchain::PowStartMiningRequest) -> ::core::result::Result<t__::blockchain::PowStartMiningResponse, sdk__::failure::Failure>;
    /// Handles `pow_status` (`blockchain.pow_status`).
    fn pow_status(&self, request: t__::blockchain::PowStatusRequest) -> ::core::result::Result<t__::blockchain::PowStatusResponse, sdk__::failure::Failure>;
    /// Handles `pow_stop_mining` (`blockchain.pow_stop_mining`).
    fn pow_stop_mining(&self, request: t__::blockchain::PowStopMiningRequest) -> ::core::result::Result<t__::blockchain::PowStopMiningResponse, sdk__::failure::Failure>;
    /// Handles `spend_status` (`blockchain.spend_status`).
    fn spend_status(&self, request: t__::blockchain::SpendStatusRequest) -> ::core::result::Result<t__::blockchain::SpendStatusResponse, sdk__::failure::Failure>;
    /// Handles `submit_signed_transaction` (`blockchain.submit_signed_transaction`).
    fn submit_signed_transaction(&self, request: t__::blockchain::SubmitSignedTransactionRequest) -> ::core::result::Result<t__::blockchain::SubmitSignedTransactionResponse, sdk__::failure::Failure>;
    /// Handles `time_info` (`blockchain.time_info`).
    fn time_info(&self, request: t__::blockchain::TimeInfoRequest) -> ::core::result::Result<t__::blockchain::TimeInfoResponse, sdk__::failure::Failure>;
    /// Handles `transaction` (`blockchain.transaction`).
    fn transaction(&self, request: t__::blockchain::TransactionRequest) -> ::core::result::Result<t__::blockchain::TransactionResponse, sdk__::failure::Failure>;
    /// Handles `transfer_funds` (`blockchain.transfer_funds`).
    fn transfer_funds(&self, request: t__::blockchain::TransferFundsRequest) -> ::core::result::Result<t__::blockchain::TransferFundsResponse, sdk__::failure::Failure>;
    /// Handles `wallet_fund_tx` (`blockchain.wallet_fund_tx`).
    fn wallet_fund_tx(&self, request: t__::blockchain::WalletFundTxRequest) -> ::core::result::Result<t__::blockchain::WalletFundTxResponse, sdk__::failure::Failure>;
    /// Handles `wallet_notes` (`blockchain.wallet_notes`).
    fn wallet_notes(&self, request: t__::blockchain::WalletNotesRequest) -> ::core::result::Result<t__::blockchain::WalletNotesResponse, sdk__::failure::Failure>;
}

/// The confined-mode provider trait for this module (G335, INTERFACE §2.9.2).
/// The module type need not be `Send` or `Sync`: it is created, invoked, destroyed,
/// and dropped exclusively on its confined module thread.
#[rustfmt::skip]
pub trait ConfinedProvider: ::core::marker::Sized + 'static {
    /// Initializes a confined module instance on its module thread with its checked configuration.
    fn init(init: sdk__::async_provider::ConfinedModuleInit, config: t__::configuration::blockchain_config::Root) -> ::core::result::Result<Self, sdk__::failure::Failure>;
    /// Optional teardown hook run on the module thread during destroy step 2 (Fable S6).
    fn destroy(&self) {}
    /// Handles `add_placed_key` (`blockchain.add_placed_key`) asynchronously on the confined module thread.
    fn add_placed_key(self: ::std::rc::Rc<Self>, inv: sdk__::async_provider::Invocation, request: t__::blockchain::AddPlacedKeyRequest) -> ::std::pin::Pin<::std::boxed::Box<dyn ::core::future::Future<Output = ::core::result::Result<t__::blockchain::AddPlacedKeyResponse, sdk__::failure::Failure>> + 'static>>;
    /// Handles `balance` (`blockchain.balance`) asynchronously on the confined module thread.
    fn balance(self: ::std::rc::Rc<Self>, inv: sdk__::async_provider::Invocation, request: t__::blockchain::BalanceRequest) -> ::std::pin::Pin<::std::boxed::Box<dyn ::core::future::Future<Output = ::core::result::Result<t__::blockchain::BalanceResponse, sdk__::failure::Failure>> + 'static>>;
    /// Handles `blend_info` (`blockchain.blend_info`) asynchronously on the confined module thread.
    fn blend_info(self: ::std::rc::Rc<Self>, inv: sdk__::async_provider::Invocation, request: t__::blockchain::BlendInfoRequest) -> ::std::pin::Pin<::std::boxed::Box<dyn ::core::future::Future<Output = ::core::result::Result<t__::blockchain::BlendInfoResponse, sdk__::failure::Failure>> + 'static>>;
    /// Handles `blend_join_as_core_node` (`blockchain.blend_join_as_core_node`) asynchronously on the confined module thread.
    fn blend_join_as_core_node(self: ::std::rc::Rc<Self>, inv: sdk__::async_provider::Invocation, request: t__::blockchain::BlendJoinAsCoreNodeRequest) -> ::std::pin::Pin<::std::boxed::Box<dyn ::core::future::Future<Output = ::core::result::Result<t__::blockchain::BlendJoinAsCoreNodeResponse, sdk__::failure::Failure>> + 'static>>;
    /// Handles `blend_requirements` (`blockchain.blend_requirements`) asynchronously on the confined module thread.
    fn blend_requirements(self: ::std::rc::Rc<Self>, inv: sdk__::async_provider::Invocation, request: t__::blockchain::BlendRequirementsRequest) -> ::std::pin::Pin<::std::boxed::Box<dyn ::core::future::Future<Output = ::core::result::Result<t__::blockchain::BlendRequirementsResponse, sdk__::failure::Failure>> + 'static>>;
    /// Handles `blend_rewards` (`blockchain.blend_rewards`) asynchronously on the confined module thread.
    fn blend_rewards(self: ::std::rc::Rc<Self>, inv: sdk__::async_provider::Invocation, request: t__::blockchain::BlendRewardsRequest) -> ::std::pin::Pin<::std::boxed::Box<dyn ::core::future::Future<Output = ::core::result::Result<t__::blockchain::BlendRewardsResponse, sdk__::failure::Failure>> + 'static>>;
    /// Handles `blend_status` (`blockchain.blend_status`) asynchronously on the confined module thread.
    fn blend_status(self: ::std::rc::Rc<Self>, inv: sdk__::async_provider::Invocation, request: t__::blockchain::BlendStatusRequest) -> ::std::pin::Pin<::std::boxed::Box<dyn ::core::future::Future<Output = ::core::result::Result<t__::blockchain::BlendStatusResponse, sdk__::failure::Failure>> + 'static>>;
    /// Handles `blend_withdraw` (`blockchain.blend_withdraw`) asynchronously on the confined module thread.
    fn blend_withdraw(self: ::std::rc::Rc<Self>, inv: sdk__::async_provider::Invocation, request: t__::blockchain::BlendWithdrawRequest) -> ::std::pin::Pin<::std::boxed::Box<dyn ::core::future::Future<Output = ::core::result::Result<t__::blockchain::BlendWithdrawResponse, sdk__::failure::Failure>> + 'static>>;
    /// Handles `block` (`blockchain.block`) asynchronously on the confined module thread.
    fn block(self: ::std::rc::Rc<Self>, inv: sdk__::async_provider::Invocation, request: t__::blockchain::BlockRequest) -> ::std::pin::Pin<::std::boxed::Box<dyn ::core::future::Future<Output = ::core::result::Result<t__::blockchain::BlockResponse, sdk__::failure::Failure>> + 'static>>;
    /// Handles `block_events` (`blockchain.block_events`) asynchronously on the confined module thread.
    fn block_events(self: ::std::rc::Rc<Self>, inv: sdk__::async_provider::Invocation, request: t__::blockchain::BlockEventsRequest) -> ::std::pin::Pin<::std::boxed::Box<dyn ::core::future::Future<Output = ::core::result::Result<t__::blockchain::BlockEventsResponse, sdk__::failure::Failure>> + 'static>>;
    /// Handles `blocks` (`blockchain.blocks`) asynchronously on the confined module thread.
    fn blocks(self: ::std::rc::Rc<Self>, inv: sdk__::async_provider::Invocation, request: t__::blockchain::BlocksRequest) -> ::std::pin::Pin<::std::boxed::Box<dyn ::core::future::Future<Output = ::core::result::Result<t__::blockchain::BlocksResponse, sdk__::failure::Failure>> + 'static>>;
    /// Handles `channel_deposit` (`blockchain.channel_deposit`) asynchronously on the confined module thread.
    fn channel_deposit(self: ::std::rc::Rc<Self>, inv: sdk__::async_provider::Invocation, request: t__::blockchain::ChannelDepositRequest) -> ::std::pin::Pin<::std::boxed::Box<dyn ::core::future::Future<Output = ::core::result::Result<t__::blockchain::ChannelDepositResponse, sdk__::failure::Failure>> + 'static>>;
    /// Handles `channel_deposit_with_notes` (`blockchain.channel_deposit_with_notes`) asynchronously on the confined module thread.
    fn channel_deposit_with_notes(self: ::std::rc::Rc<Self>, inv: sdk__::async_provider::Invocation, request: t__::blockchain::ChannelDepositWithNotesRequest) -> ::std::pin::Pin<::std::boxed::Box<dyn ::core::future::Future<Output = ::core::result::Result<t__::blockchain::ChannelDepositWithNotesResponse, sdk__::failure::Failure>> + 'static>>;
    /// Handles `channel_state` (`blockchain.channel_state`) asynchronously on the confined module thread.
    fn channel_state(self: ::std::rc::Rc<Self>, inv: sdk__::async_provider::Invocation, request: t__::blockchain::ChannelStateRequest) -> ::std::pin::Pin<::std::boxed::Box<dyn ::core::future::Future<Output = ::core::result::Result<t__::blockchain::ChannelStateResponse, sdk__::failure::Failure>> + 'static>>;
    /// Handles `claimable_vouchers` (`blockchain.claimable_vouchers`) asynchronously on the confined module thread.
    fn claimable_vouchers(self: ::std::rc::Rc<Self>, inv: sdk__::async_provider::Invocation, request: t__::blockchain::ClaimableVouchersRequest) -> ::std::pin::Pin<::std::boxed::Box<dyn ::core::future::Future<Output = ::core::result::Result<t__::blockchain::ClaimableVouchersResponse, sdk__::failure::Failure>> + 'static>>;
    /// Handles `collect_metrics` (`lcn.metrics_source.collect_metrics`) asynchronously on the confined module thread.
    fn collect_metrics(self: ::std::rc::Rc<Self>, inv: sdk__::async_provider::Invocation, request: t__::lcn::metrics_source::CollectMetricsRequest) -> ::std::pin::Pin<::std::boxed::Box<dyn ::core::future::Future<Output = ::core::result::Result<t__::lcn::metrics_source::CollectMetricsResponse, sdk__::failure::Failure>> + 'static>>;
    /// Handles `collect_open_metrics_text` (`lcn.metrics_source.collect_open_metrics_text`) asynchronously on the confined module thread.
    fn collect_open_metrics_text(self: ::std::rc::Rc<Self>, inv: sdk__::async_provider::Invocation, request: t__::lcn::metrics_source::CollectOpenMetricsTextRequest) -> ::std::pin::Pin<::std::boxed::Box<dyn ::core::future::Future<Output = ::core::result::Result<t__::lcn::metrics_source::CollectOpenMetricsTextResponse, sdk__::failure::Failure>> + 'static>>;
    /// Handles `cryptarchia_info` (`blockchain.cryptarchia_info`) asynchronously on the confined module thread.
    fn cryptarchia_info(self: ::std::rc::Rc<Self>, inv: sdk__::async_provider::Invocation, request: t__::blockchain::CryptarchiaInfoRequest) -> ::std::pin::Pin<::std::boxed::Box<dyn ::core::future::Future<Output = ::core::result::Result<t__::blockchain::CryptarchiaInfoResponse, sdk__::failure::Failure>> + 'static>>;
    /// Handles `deployment_info` (`blockchain.deployment_info`) asynchronously on the confined module thread.
    fn deployment_info(self: ::std::rc::Rc<Self>, inv: sdk__::async_provider::Invocation, request: t__::blockchain::DeploymentInfoRequest) -> ::std::pin::Pin<::std::boxed::Box<dyn ::core::future::Future<Output = ::core::result::Result<t__::blockchain::DeploymentInfoResponse, sdk__::failure::Failure>> + 'static>>;
    /// Handles `fork_digest` (`blockchain.fork_digest`) asynchronously on the confined module thread.
    fn fork_digest(self: ::std::rc::Rc<Self>, inv: sdk__::async_provider::Invocation, request: t__::blockchain::ForkDigestRequest) -> ::std::pin::Pin<::std::boxed::Box<dyn ::core::future::Future<Output = ::core::result::Result<t__::blockchain::ForkDigestResponse, sdk__::failure::Failure>> + 'static>>;
    /// Handles `generate_key` (`blockchain.generate_key`) asynchronously on the confined module thread.
    fn generate_key(self: ::std::rc::Rc<Self>, inv: sdk__::async_provider::Invocation, request: t__::blockchain::GenerateKeyRequest) -> ::std::pin::Pin<::std::boxed::Box<dyn ::core::future::Future<Output = ::core::result::Result<t__::blockchain::GenerateKeyResponse, sdk__::failure::Failure>> + 'static>>;
    /// Handles `known_addresses` (`blockchain.known_addresses`) asynchronously on the confined module thread.
    fn known_addresses(self: ::std::rc::Rc<Self>, inv: sdk__::async_provider::Invocation, request: t__::blockchain::KnownAddressesRequest) -> ::std::pin::Pin<::std::boxed::Box<dyn ::core::future::Future<Output = ::core::result::Result<t__::blockchain::KnownAddressesResponse, sdk__::failure::Failure>> + 'static>>;
    /// Handles `leader_aged_notes` (`blockchain.leader_aged_notes`) asynchronously on the confined module thread.
    fn leader_aged_notes(self: ::std::rc::Rc<Self>, inv: sdk__::async_provider::Invocation, request: t__::blockchain::LeaderAgedNotesRequest) -> ::std::pin::Pin<::std::boxed::Box<dyn ::core::future::Future<Output = ::core::result::Result<t__::blockchain::LeaderAgedNotesResponse, sdk__::failure::Failure>> + 'static>>;
    /// Handles `leader_claim` (`blockchain.leader_claim`) asynchronously on the confined module thread.
    fn leader_claim(self: ::std::rc::Rc<Self>, inv: sdk__::async_provider::Invocation, request: t__::blockchain::LeaderClaimRequest) -> ::std::pin::Pin<::std::boxed::Box<dyn ::core::future::Future<Output = ::core::result::Result<t__::blockchain::LeaderClaimResponse, sdk__::failure::Failure>> + 'static>>;
    /// Handles `network_info` (`blockchain.network_info`) asynchronously on the confined module thread.
    fn network_info(self: ::std::rc::Rc<Self>, inv: sdk__::async_provider::Invocation, request: t__::blockchain::NetworkInfoRequest) -> ::std::pin::Pin<::std::boxed::Box<dyn ::core::future::Future<Output = ::core::result::Result<t__::blockchain::NetworkInfoResponse, sdk__::failure::Failure>> + 'static>>;
    /// Handles `node_info` (`blockchain.node_info`) asynchronously on the confined module thread.
    fn node_info(self: ::std::rc::Rc<Self>, inv: sdk__::async_provider::Invocation, request: t__::blockchain::NodeInfoRequest) -> ::std::pin::Pin<::std::boxed::Box<dyn ::core::future::Future<Output = ::core::result::Result<t__::blockchain::NodeInfoResponse, sdk__::failure::Failure>> + 'static>>;
    /// Handles `open_metrics` (`blockchain.open_metrics`) asynchronously on the confined module thread.
    fn open_metrics(self: ::std::rc::Rc<Self>, inv: sdk__::async_provider::Invocation, request: t__::blockchain::OpenMetricsRequest) -> ::std::pin::Pin<::std::boxed::Box<dyn ::core::future::Future<Output = ::core::result::Result<t__::blockchain::OpenMetricsResponse, sdk__::failure::Failure>> + 'static>>;
    /// Handles `participation_data` (`blockchain.participation_data`) asynchronously on the confined module thread.
    fn participation_data(self: ::std::rc::Rc<Self>, inv: sdk__::async_provider::Invocation, request: t__::blockchain::ParticipationDataRequest) -> ::std::pin::Pin<::std::boxed::Box<dyn ::core::future::Future<Output = ::core::result::Result<t__::blockchain::ParticipationDataResponse, sdk__::failure::Failure>> + 'static>>;
    /// Handles `pow_claim` (`blockchain.pow_claim`) asynchronously on the confined module thread.
    fn pow_claim(self: ::std::rc::Rc<Self>, inv: sdk__::async_provider::Invocation, request: t__::blockchain::PowClaimRequest) -> ::std::pin::Pin<::std::boxed::Box<dyn ::core::future::Future<Output = ::core::result::Result<t__::blockchain::PowClaimResponse, sdk__::failure::Failure>> + 'static>>;
    /// Handles `pow_claimable_rewards` (`blockchain.pow_claimable_rewards`) asynchronously on the confined module thread.
    fn pow_claimable_rewards(self: ::std::rc::Rc<Self>, inv: sdk__::async_provider::Invocation, request: t__::blockchain::PowClaimableRewardsRequest) -> ::std::pin::Pin<::std::boxed::Box<dyn ::core::future::Future<Output = ::core::result::Result<t__::blockchain::PowClaimableRewardsResponse, sdk__::failure::Failure>> + 'static>>;
    /// Handles `pow_start_mining` (`blockchain.pow_start_mining`) asynchronously on the confined module thread.
    fn pow_start_mining(self: ::std::rc::Rc<Self>, inv: sdk__::async_provider::Invocation, request: t__::blockchain::PowStartMiningRequest) -> ::std::pin::Pin<::std::boxed::Box<dyn ::core::future::Future<Output = ::core::result::Result<t__::blockchain::PowStartMiningResponse, sdk__::failure::Failure>> + 'static>>;
    /// Handles `pow_status` (`blockchain.pow_status`) asynchronously on the confined module thread.
    fn pow_status(self: ::std::rc::Rc<Self>, inv: sdk__::async_provider::Invocation, request: t__::blockchain::PowStatusRequest) -> ::std::pin::Pin<::std::boxed::Box<dyn ::core::future::Future<Output = ::core::result::Result<t__::blockchain::PowStatusResponse, sdk__::failure::Failure>> + 'static>>;
    /// Handles `pow_stop_mining` (`blockchain.pow_stop_mining`) asynchronously on the confined module thread.
    fn pow_stop_mining(self: ::std::rc::Rc<Self>, inv: sdk__::async_provider::Invocation, request: t__::blockchain::PowStopMiningRequest) -> ::std::pin::Pin<::std::boxed::Box<dyn ::core::future::Future<Output = ::core::result::Result<t__::blockchain::PowStopMiningResponse, sdk__::failure::Failure>> + 'static>>;
    /// Handles `spend_status` (`blockchain.spend_status`) asynchronously on the confined module thread.
    fn spend_status(self: ::std::rc::Rc<Self>, inv: sdk__::async_provider::Invocation, request: t__::blockchain::SpendStatusRequest) -> ::std::pin::Pin<::std::boxed::Box<dyn ::core::future::Future<Output = ::core::result::Result<t__::blockchain::SpendStatusResponse, sdk__::failure::Failure>> + 'static>>;
    /// Handles `submit_signed_transaction` (`blockchain.submit_signed_transaction`) asynchronously on the confined module thread.
    fn submit_signed_transaction(self: ::std::rc::Rc<Self>, inv: sdk__::async_provider::Invocation, request: t__::blockchain::SubmitSignedTransactionRequest) -> ::std::pin::Pin<::std::boxed::Box<dyn ::core::future::Future<Output = ::core::result::Result<t__::blockchain::SubmitSignedTransactionResponse, sdk__::failure::Failure>> + 'static>>;
    /// Handles `time_info` (`blockchain.time_info`) asynchronously on the confined module thread.
    fn time_info(self: ::std::rc::Rc<Self>, inv: sdk__::async_provider::Invocation, request: t__::blockchain::TimeInfoRequest) -> ::std::pin::Pin<::std::boxed::Box<dyn ::core::future::Future<Output = ::core::result::Result<t__::blockchain::TimeInfoResponse, sdk__::failure::Failure>> + 'static>>;
    /// Handles `transaction` (`blockchain.transaction`) asynchronously on the confined module thread.
    fn transaction(self: ::std::rc::Rc<Self>, inv: sdk__::async_provider::Invocation, request: t__::blockchain::TransactionRequest) -> ::std::pin::Pin<::std::boxed::Box<dyn ::core::future::Future<Output = ::core::result::Result<t__::blockchain::TransactionResponse, sdk__::failure::Failure>> + 'static>>;
    /// Handles `transfer_funds` (`blockchain.transfer_funds`) asynchronously on the confined module thread.
    fn transfer_funds(self: ::std::rc::Rc<Self>, inv: sdk__::async_provider::Invocation, request: t__::blockchain::TransferFundsRequest) -> ::std::pin::Pin<::std::boxed::Box<dyn ::core::future::Future<Output = ::core::result::Result<t__::blockchain::TransferFundsResponse, sdk__::failure::Failure>> + 'static>>;
    /// Handles `wallet_fund_tx` (`blockchain.wallet_fund_tx`) asynchronously on the confined module thread.
    fn wallet_fund_tx(self: ::std::rc::Rc<Self>, inv: sdk__::async_provider::Invocation, request: t__::blockchain::WalletFundTxRequest) -> ::std::pin::Pin<::std::boxed::Box<dyn ::core::future::Future<Output = ::core::result::Result<t__::blockchain::WalletFundTxResponse, sdk__::failure::Failure>> + 'static>>;
    /// Handles `wallet_notes` (`blockchain.wallet_notes`) asynchronously on the confined module thread.
    fn wallet_notes(self: ::std::rc::Rc<Self>, inv: sdk__::async_provider::Invocation, request: t__::blockchain::WalletNotesRequest) -> ::std::pin::Pin<::std::boxed::Box<dyn ::core::future::Future<Output = ::core::result::Result<t__::blockchain::WalletNotesResponse, sdk__::failure::Failure>> + 'static>>;
}

#[rustfmt::skip]
unsafe fn c_in_logos_blockchain_Balance_response_AR_Not_found_t(f__: &mut sdk__::convert::InFrame, mut inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_blockchain_Balance_response_AR_Not_found_t>() };
    loop { match f__.pc {
        0 => { f__.entries.push((sdk__::cbor::Value::text("status"), unsafe { sdk__::arena::in_text(s__.status)? })); f__.pc = 1; }
        _ => return ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::Map(::core::mem::take(&mut f__.entries)))),
    } }
}

#[rustfmt::skip]
unsafe fn c_out_logos_blockchain_Balance_response_AR_Not_found_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_blockchain_Balance_response_AR_Not_found_t>() };
    loop { match f__.pc {
        0 => { let fv__ = f__.v.get("status").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.status = sdk__::convert::out_text(a__, fv__)?; f__.pc = 1; }
        _ => return ::core::result::Result::Ok(::core::option::Option::None),
    } }
}

#[rustfmt::skip]
unsafe fn c_in_logos_blockchain_Blend_core_t(f__: &mut sdk__::convert::InFrame, mut inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_blockchain_Blend_core_t>() };
    loop { match f__.pc {
        0 => { f__.entries.push((sdk__::cbor::Value::text("epoch_peers_healthy"), sdk__::cbor::Value::Uint(s__.epoch_peers_healthy))); f__.pc = 1; }
        1 => { f__.entries.push((sdk__::cbor::Value::text("epoch_peers_total"), sdk__::cbor::Value::Uint(s__.epoch_peers_total))); f__.pc = 2; }
        2 => { f__.entries.push((sdk__::cbor::Value::text("tokens_collected_in_current_epoch"), sdk__::cbor::Value::Uint(s__.tokens_collected_in_current_epoch))); f__.pc = 3; }
        _ => return ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::Map(::core::mem::take(&mut f__.entries)))),
    } }
}

#[rustfmt::skip]
unsafe fn c_out_logos_blockchain_Blend_core_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_blockchain_Blend_core_t>() };
    loop { match f__.pc {
        0 => { let fv__ = f__.v.get("epoch_peers_healthy").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.epoch_peers_healthy = sdk__::convert::out_u64(fv__)?; f__.pc = 1; }
        1 => { let fv__ = f__.v.get("epoch_peers_total").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.epoch_peers_total = sdk__::convert::out_u64(fv__)?; f__.pc = 2; }
        2 => { let fv__ = f__.v.get("tokens_collected_in_current_epoch").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.tokens_collected_in_current_epoch = sdk__::convert::out_u64(fv__)?; f__.pc = 3; }
        _ => return ::core::result::Result::Ok(::core::option::Option::None),
    } }
}

#[rustfmt::skip]
unsafe fn c_in_logos_blockchain_Blend_requirements_response_AR_Ok_t(f__: &mut sdk__::convert::InFrame, mut inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_blockchain_Blend_requirements_response_AR_Ok_t>() };
    loop { match f__.pc {
        0 => { f__.entries.push((sdk__::cbor::Value::text("declaration_activation_delay_epochs"), sdk__::cbor::Value::Uint(u64::from(s__.declaration_activation_delay_epochs)))); f__.pc = 1; }
        1 => { f__.entries.push((sdk__::cbor::Value::text("inactivity_timeout_epochs"), sdk__::cbor::Value::Uint(u64::from(s__.inactivity_timeout_epochs)))); f__.pc = 2; }
        2 => { f__.entries.push((sdk__::cbor::Value::text("minimum_network_size_for_rewards"), sdk__::cbor::Value::Uint(s__.minimum_network_size_for_rewards))); f__.pc = 3; }
        3 => { f__.entries.push((sdk__::cbor::Value::text("minimum_stake"), sdk__::cbor::Value::Uint(s__.minimum_stake))); f__.pc = 4; }
        4 => { f__.entries.push((sdk__::cbor::Value::text("status"), unsafe { sdk__::arena::in_text(s__.status)? })); f__.pc = 5; }
        5 => { f__.entries.push((sdk__::cbor::Value::text("withdrawal_unlock_delay_epochs"), sdk__::cbor::Value::Uint(u64::from(s__.withdrawal_unlock_delay_epochs)))); f__.pc = 6; }
        _ => return ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::Map(::core::mem::take(&mut f__.entries)))),
    } }
}

#[rustfmt::skip]
unsafe fn c_out_logos_blockchain_Blend_requirements_response_AR_Ok_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_blockchain_Blend_requirements_response_AR_Ok_t>() };
    loop { match f__.pc {
        0 => { let fv__ = f__.v.get("declaration_activation_delay_epochs").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.declaration_activation_delay_epochs = sdk__::convert::out_u32(fv__)?; f__.pc = 1; }
        1 => { let fv__ = f__.v.get("inactivity_timeout_epochs").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.inactivity_timeout_epochs = sdk__::convert::out_u32(fv__)?; f__.pc = 2; }
        2 => { let fv__ = f__.v.get("minimum_network_size_for_rewards").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.minimum_network_size_for_rewards = sdk__::convert::out_u64(fv__)?; f__.pc = 3; }
        3 => { let fv__ = f__.v.get("minimum_stake").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.minimum_stake = sdk__::convert::out_u64(fv__)?; f__.pc = 4; }
        4 => { let fv__ = f__.v.get("status").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.status = sdk__::convert::out_text(a__, fv__)?; f__.pc = 5; }
        5 => { let fv__ = f__.v.get("withdrawal_unlock_delay_epochs").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.withdrawal_unlock_delay_epochs = sdk__::convert::out_u32(fv__)?; f__.pc = 6; }
        _ => return ::core::result::Result::Ok(::core::option::Option::None),
    } }
}

#[rustfmt::skip]
unsafe fn c_in_logos_blockchain_Blend_reward_estimate_t(f__: &mut sdk__::convert::InFrame, mut inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_blockchain_Blend_reward_estimate_t>() };
    loop { match f__.pc {
        0 => { f__.entries.push((sdk__::cbor::Value::text("activity_epoch"), sdk__::cbor::Value::Uint(u64::from(s__.activity_epoch)))); f__.pc = 1; }
        1 => { f__.entries.push((sdk__::cbor::Value::text("did_submit_proof"), sdk__::cbor::Value::Bool(s__.did_submit_proof))); f__.pc = 2; }
        2 => { f__.entries.push((sdk__::cbor::Value::text("estimated_reward"), sdk__::cbor::Value::Uint(s__.estimated_reward))); f__.pc = 3; }
        3 => { f__.entries.push((sdk__::cbor::Value::text("in_activity_epoch"), sdk__::cbor::Value::Bool(s__.in_activity_epoch))); f__.pc = 4; }
        4 => { f__.entries.push((sdk__::cbor::Value::text("is_premium"), sdk__::cbor::Value::Bool(s__.is_premium))); f__.pc = 5; }
        5 => { f__.entries.push((sdk__::cbor::Value::text("network_proofs"), sdk__::cbor::Value::Uint(s__.network_proofs))); f__.pc = 6; }
        6 => { f__.entries.push((sdk__::cbor::Value::text("network_size"), sdk__::cbor::Value::Uint(s__.network_size))); f__.pc = 7; }
        7 => { f__.entries.push((sdk__::cbor::Value::text("pool"), sdk__::cbor::Value::Uint(s__.pool))); f__.pc = 8; }
        _ => return ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::Map(::core::mem::take(&mut f__.entries)))),
    } }
}

#[rustfmt::skip]
unsafe fn c_out_logos_blockchain_Blend_reward_estimate_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_blockchain_Blend_reward_estimate_t>() };
    loop { match f__.pc {
        0 => { let fv__ = f__.v.get("activity_epoch").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.activity_epoch = sdk__::convert::out_u32(fv__)?; f__.pc = 1; }
        1 => { let fv__ = f__.v.get("did_submit_proof").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.did_submit_proof = sdk__::convert::out_bool(fv__)?; f__.pc = 2; }
        2 => { let fv__ = f__.v.get("estimated_reward").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.estimated_reward = sdk__::convert::out_u64(fv__)?; f__.pc = 3; }
        3 => { let fv__ = f__.v.get("in_activity_epoch").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.in_activity_epoch = sdk__::convert::out_bool(fv__)?; f__.pc = 4; }
        4 => { let fv__ = f__.v.get("is_premium").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.is_premium = sdk__::convert::out_bool(fv__)?; f__.pc = 5; }
        5 => { let fv__ = f__.v.get("network_proofs").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.network_proofs = sdk__::convert::out_u64(fv__)?; f__.pc = 6; }
        6 => { let fv__ = f__.v.get("network_size").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.network_size = sdk__::convert::out_u64(fv__)?; f__.pc = 7; }
        7 => { let fv__ = f__.v.get("pool").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.pool = sdk__::convert::out_u64(fv__)?; f__.pc = 8; }
        _ => return ::core::result::Result::Ok(::core::option::Option::None),
    } }
}

#[rustfmt::skip]
unsafe fn c_in_logos_blockchain_Block_events_response_AR_Not_found_t(f__: &mut sdk__::convert::InFrame, mut inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_blockchain_Block_events_response_AR_Not_found_t>() };
    loop { match f__.pc {
        0 => { f__.entries.push((sdk__::cbor::Value::text("status"), unsafe { sdk__::arena::in_text(s__.status)? })); f__.pc = 1; }
        _ => return ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::Map(::core::mem::take(&mut f__.entries)))),
    } }
}

#[rustfmt::skip]
unsafe fn c_out_logos_blockchain_Block_events_response_AR_Not_found_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_blockchain_Block_events_response_AR_Not_found_t>() };
    loop { match f__.pc {
        0 => { let fv__ = f__.v.get("status").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.status = sdk__::convert::out_text(a__, fv__)?; f__.pc = 1; }
        _ => return ::core::result::Result::Ok(::core::option::Option::None),
    } }
}

#[rustfmt::skip]
unsafe fn c_in_logos_blockchain_Block_response_AR_Not_found_t(f__: &mut sdk__::convert::InFrame, mut inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_blockchain_Block_response_AR_Not_found_t>() };
    loop { match f__.pc {
        0 => { f__.entries.push((sdk__::cbor::Value::text("status"), unsafe { sdk__::arena::in_text(s__.status)? })); f__.pc = 1; }
        _ => return ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::Map(::core::mem::take(&mut f__.entries)))),
    } }
}

#[rustfmt::skip]
unsafe fn c_out_logos_blockchain_Block_response_AR_Not_found_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_blockchain_Block_response_AR_Not_found_t>() };
    loop { match f__.pc {
        0 => { let fv__ = f__.v.get("status").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.status = sdk__::convert::out_text(a__, fv__)?; f__.pc = 1; }
        _ => return ::core::result::Result::Ok(::core::option::Option::None),
    } }
}

#[rustfmt::skip]
unsafe fn c_in_logos_blockchain_Blocks_entry_AR_Unmapped_t(f__: &mut sdk__::convert::InFrame, mut inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_blockchain_Blocks_entry_AR_Unmapped_t>() };
    loop { match f__.pc {
        0 => { f__.entries.push((sdk__::cbor::Value::text("kind"), unsafe { sdk__::arena::in_text(s__.kind)? })); f__.pc = 1; }
        1 => { f__.entries.push((sdk__::cbor::Value::text("slot"), sdk__::cbor::Value::Uint(s__.slot))); f__.pc = 2; }
        _ => return ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::Map(::core::mem::take(&mut f__.entries)))),
    } }
}

#[rustfmt::skip]
unsafe fn c_out_logos_blockchain_Blocks_entry_AR_Unmapped_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_blockchain_Blocks_entry_AR_Unmapped_t>() };
    loop { match f__.pc {
        0 => { let fv__ = f__.v.get("kind").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.kind = sdk__::convert::out_text(a__, fv__)?; f__.pc = 1; }
        1 => { let fv__ = f__.v.get("slot").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.slot = sdk__::convert::out_u64(fv__)?; f__.pc = 2; }
        _ => return ::core::result::Result::Ok(::core::option::Option::None),
    } }
}

#[rustfmt::skip]
unsafe fn c_in_logos_blockchain_Channel_state_response_AR_Not_found_t(f__: &mut sdk__::convert::InFrame, mut inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_blockchain_Channel_state_response_AR_Not_found_t>() };
    loop { match f__.pc {
        0 => { f__.entries.push((sdk__::cbor::Value::text("status"), unsafe { sdk__::arena::in_text(s__.status)? })); f__.pc = 1; }
        _ => return ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::Map(::core::mem::take(&mut f__.entries)))),
    } }
}

#[rustfmt::skip]
unsafe fn c_out_logos_blockchain_Channel_state_response_AR_Not_found_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_blockchain_Channel_state_response_AR_Not_found_t>() };
    loop { match f__.pc {
        0 => { let fv__ = f__.v.get("status").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.status = sdk__::convert::out_text(a__, fv__)?; f__.pc = 1; }
        _ => return ::core::result::Result::Ok(::core::option::Option::None),
    } }
}

#[rustfmt::skip]
unsafe fn c_in_logos_blockchain_Cryptarchia_info_response_AR_Ok_Mode_t(f__: &mut sdk__::convert::InFrame, inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    if f__.pc == 1 { return ::core::result::Result::Ok(sdk__::convert::InAction::Done(inc__.unwrap())); }
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_blockchain_Cryptarchia_info_response_AR_Ok_Mode_t>() };
    match s__.kind {
        0 => ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::text("bootstrapping"))),
        1 => ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::text("online"))),
        2 => ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::text("other"))),
        k__ => ::core::result::Result::Err(::std::format!("invalid discriminant {k__} for logos_blockchain_Cryptarchia_info_response_AR_Ok_Mode_t")),
    }
}

#[rustfmt::skip]
unsafe fn c_out_logos_blockchain_Cryptarchia_info_response_AR_Ok_Mode_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    if f__.pc == 1 { return ::core::result::Result::Ok(::core::option::Option::None); }
    f__.pc = 1;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_blockchain_Cryptarchia_info_response_AR_Ok_Mode_t>() };
    let arm__ = sdk__::schema::select_arm(<t__::blockchain::CryptarchiaInfoResponse_Ok_Mode as sdk__::typed::Typed>::schema(), f__.v).ok_or_else(|| ::std::string::String::from("no matching choice arm"))?;
    match arm__ {
        2 => { d__.kind = 0; ::core::result::Result::Ok(::core::option::Option::None) }
        1 => { d__.kind = 1; ::core::result::Result::Ok(::core::option::Option::None) }
        0 => { d__.kind = 2; ::core::result::Result::Ok(::core::option::Option::None) }
        _ => ::core::result::Result::Err(::std::string::String::from("unexpected choice arm")),
    }
}

#[rustfmt::skip]
unsafe fn c_in_logos_blockchain_Declaration_state_t(f__: &mut sdk__::convert::InFrame, inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    if f__.pc == 1 { return ::core::result::Result::Ok(sdk__::convert::InAction::Done(inc__.unwrap())); }
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_blockchain_Declaration_state_t>() };
    match s__.kind {
        0 => ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::text("activating"))),
        1 => ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::text("active"))),
        2 => ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::text("inactive"))),
        3 => ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::text("not-declared"))),
        4 => ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::text("pending"))),
        5 => ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::text("withdrawn"))),
        k__ => ::core::result::Result::Err(::std::format!("invalid discriminant {k__} for logos_blockchain_Declaration_state_t")),
    }
}

#[rustfmt::skip]
unsafe fn c_out_logos_blockchain_Declaration_state_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    if f__.pc == 1 { return ::core::result::Result::Ok(::core::option::Option::None); }
    f__.pc = 1;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_blockchain_Declaration_state_t>() };
    let arm__ = sdk__::schema::select_arm(<t__::blockchain::DeclarationState as sdk__::typed::Typed>::schema(), f__.v).ok_or_else(|| ::std::string::String::from("no matching choice arm"))?;
    match arm__ {
        4 => { d__.kind = 0; ::core::result::Result::Ok(::core::option::Option::None) }
        0 => { d__.kind = 1; ::core::result::Result::Ok(::core::option::Option::None) }
        2 => { d__.kind = 2; ::core::result::Result::Ok(::core::option::Option::None) }
        5 => { d__.kind = 3; ::core::result::Result::Ok(::core::option::Option::None) }
        1 => { d__.kind = 4; ::core::result::Result::Ok(::core::option::Option::None) }
        3 => { d__.kind = 5; ::core::result::Result::Ok(::core::option::Option::None) }
        _ => ::core::result::Result::Err(::std::string::String::from("unexpected choice arm")),
    }
}

#[rustfmt::skip]
unsafe fn c_in_logos_blockchain_Era_timing_t(f__: &mut sdk__::convert::InFrame, mut inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_blockchain_Era_timing_t>() };
    loop { match f__.pc {
        0 => { f__.entries.push((sdk__::cbor::Value::text("first_epoch"), sdk__::cbor::Value::Uint(u64::from(s__.first_epoch)))); f__.pc = 1; }
        1 => { f__.entries.push((sdk__::cbor::Value::text("slot_duration_ms"), sdk__::cbor::Value::Uint(s__.slot_duration_ms))); f__.pc = 2; }
        2 => { f__.entries.push((sdk__::cbor::Value::text("slots_per_epoch"), sdk__::cbor::Value::Uint(s__.slots_per_epoch))); f__.pc = 3; }
        _ => return ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::Map(::core::mem::take(&mut f__.entries)))),
    } }
}

#[rustfmt::skip]
unsafe fn c_out_logos_blockchain_Era_timing_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_blockchain_Era_timing_t>() };
    loop { match f__.pc {
        0 => { let fv__ = f__.v.get("first_epoch").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.first_epoch = sdk__::convert::out_u32(fv__)?; f__.pc = 1; }
        1 => { let fv__ = f__.v.get("slot_duration_ms").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.slot_duration_ms = sdk__::convert::out_u64(fv__)?; f__.pc = 2; }
        2 => { let fv__ = f__.v.get("slots_per_epoch").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.slots_per_epoch = sdk__::convert::out_u64(fv__)?; f__.pc = 3; }
        _ => return ::core::result::Result::Ok(::core::option::Option::None),
    } }
}

#[rustfmt::skip]
unsafe fn c_in_logos_blockchain_Fork_digest_response_AR_Ok_t(f__: &mut sdk__::convert::InFrame, mut inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_blockchain_Fork_digest_response_AR_Ok_t>() };
    loop { match f__.pc {
        0 => { f__.entries.push((sdk__::cbor::Value::text("fork_digest"), sdk__::cbor::Value::Bytes(s__.fork_digest[..32].to_vec()))); f__.pc = 1; }
        1 => { f__.entries.push((sdk__::cbor::Value::text("status"), unsafe { sdk__::arena::in_text(s__.status)? })); f__.pc = 2; }
        _ => return ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::Map(::core::mem::take(&mut f__.entries)))),
    } }
}

#[rustfmt::skip]
unsafe fn c_out_logos_blockchain_Fork_digest_response_AR_Ok_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_blockchain_Fork_digest_response_AR_Ok_t>() };
    loop { match f__.pc {
        0 => { let fv__ = f__.v.get("fork_digest").ok_or_else(|| ::std::string::String::from("missing field"))?; sdk__::convert::out_exact_bytes(fv__, &mut d__.fork_digest)?; f__.pc = 1; }
        1 => { let fv__ = f__.v.get("status").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.status = sdk__::convert::out_text(a__, fv__)?; f__.pc = 2; }
        _ => return ::core::result::Result::Ok(::core::option::Option::None),
    } }
}

#[rustfmt::skip]
unsafe fn c_in_logos_blockchain_Groth16_proof_t(f__: &mut sdk__::convert::InFrame, mut inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_blockchain_Groth16_proof_t>() };
    loop { match f__.pc {
        0 => { f__.entries.push((sdk__::cbor::Value::text("pi_a"), sdk__::cbor::Value::Bytes(s__.pi_a[..32].to_vec()))); f__.pc = 1; }
        1 => { f__.entries.push((sdk__::cbor::Value::text("pi_b"), sdk__::cbor::Value::Bytes(s__.pi_b[..64].to_vec()))); f__.pc = 2; }
        2 => { f__.entries.push((sdk__::cbor::Value::text("pi_c"), sdk__::cbor::Value::Bytes(s__.pi_c[..32].to_vec()))); f__.pc = 3; }
        _ => return ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::Map(::core::mem::take(&mut f__.entries)))),
    } }
}

#[rustfmt::skip]
unsafe fn c_out_logos_blockchain_Groth16_proof_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_blockchain_Groth16_proof_t>() };
    loop { match f__.pc {
        0 => { let fv__ = f__.v.get("pi_a").ok_or_else(|| ::std::string::String::from("missing field"))?; sdk__::convert::out_exact_bytes(fv__, &mut d__.pi_a)?; f__.pc = 1; }
        1 => { let fv__ = f__.v.get("pi_b").ok_or_else(|| ::std::string::String::from("missing field"))?; sdk__::convert::out_exact_bytes(fv__, &mut d__.pi_b)?; f__.pc = 2; }
        2 => { let fv__ = f__.v.get("pi_c").ok_or_else(|| ::std::string::String::from("missing field"))?; sdk__::convert::out_exact_bytes(fv__, &mut d__.pi_c)?; f__.pc = 3; }
        _ => return ::core::result::Result::Ok(::core::option::Option::None),
    } }
}

#[rustfmt::skip]
unsafe fn c_in_logos_blockchain_Hash_t(f__: &mut sdk__::convert::InFrame, _inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_blockchain_Hash_t>() };
    ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::Bytes(s__.data.to_vec())))
}
#[rustfmt::skip]
unsafe fn c_out_logos_blockchain_Hash_t<'v>(_a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_blockchain_Hash_t>() };
    sdk__::convert::out_exact_bytes(f__.v, &mut d__.data)?;
    ::core::result::Result::Ok(::core::option::Option::None)
}

#[rustfmt::skip]
unsafe fn c_in_logos_blockchain_Header_id_t(f__: &mut sdk__::convert::InFrame, _inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_blockchain_Header_id_t>() };
    ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::Bytes(s__.data.to_vec())))
}
#[rustfmt::skip]
unsafe fn c_out_logos_blockchain_Header_id_t<'v>(_a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_blockchain_Header_id_t>() };
    sdk__::convert::out_exact_bytes(f__.v, &mut d__.data)?;
    ::core::result::Result::Ok(::core::option::Option::None)
}

#[rustfmt::skip]
unsafe fn c_in_logos_blockchain_Key_t(f__: &mut sdk__::convert::InFrame, _inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_blockchain_Key_t>() };
    ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::Bytes(s__.data.to_vec())))
}
#[rustfmt::skip]
unsafe fn c_out_logos_blockchain_Key_t<'v>(_a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_blockchain_Key_t>() };
    sdk__::convert::out_exact_bytes(f__.v, &mut d__.data)?;
    ::core::result::Result::Ok(::core::option::Option::None)
}

#[rustfmt::skip]
unsafe fn c_in_logos_blockchain_Key_type_t(f__: &mut sdk__::convert::InFrame, inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    if f__.pc == 1 { return ::core::result::Result::Ok(sdk__::convert::InAction::Done(inc__.unwrap())); }
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_blockchain_Key_type_t>() };
    match s__.kind {
        0 => ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::text("ed25519"))),
        1 => ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::text("zk"))),
        k__ => ::core::result::Result::Err(::std::format!("invalid discriminant {k__} for logos_blockchain_Key_type_t")),
    }
}

#[rustfmt::skip]
unsafe fn c_out_logos_blockchain_Key_type_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    if f__.pc == 1 { return ::core::result::Result::Ok(::core::option::Option::None); }
    f__.pc = 1;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_blockchain_Key_type_t>() };
    let arm__ = sdk__::schema::select_arm(<t__::blockchain::KeyType as sdk__::typed::Typed>::schema(), f__.v).ok_or_else(|| ::std::string::String::from("no matching choice arm"))?;
    match arm__ {
        1 => { d__.kind = 0; ::core::result::Result::Ok(::core::option::Option::None) }
        0 => { d__.kind = 1; ::core::result::Result::Ok(::core::option::Option::None) }
        _ => ::core::result::Result::Err(::std::string::String::from("unexpected choice arm")),
    }
}

#[rustfmt::skip]
unsafe fn c_in_logos_blockchain_Leader_claim_proof_t(f__: &mut sdk__::convert::InFrame, mut inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_blockchain_Leader_claim_proof_t>() };
    loop { match f__.pc {
        0 => { f__.entries.push((sdk__::cbor::Value::text("kind"), unsafe { sdk__::arena::in_text(s__.kind)? })); f__.pc = 1; }
        1 => { f__.entries.push((sdk__::cbor::Value::text("proof"), sdk__::cbor::Value::Bytes(s__.proof[..128].to_vec()))); f__.pc = 2; }
        _ => return ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::Map(::core::mem::take(&mut f__.entries)))),
    } }
}

#[rustfmt::skip]
unsafe fn c_out_logos_blockchain_Leader_claim_proof_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_blockchain_Leader_claim_proof_t>() };
    loop { match f__.pc {
        0 => { let fv__ = f__.v.get("kind").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.kind = sdk__::convert::out_text(a__, fv__)?; f__.pc = 1; }
        1 => { let fv__ = f__.v.get("proof").ok_or_else(|| ::std::string::String::from("missing field"))?; sdk__::convert::out_exact_bytes(fv__, &mut d__.proof)?; f__.pc = 2; }
        _ => return ::core::result::Result::Ok(::core::option::Option::None),
    } }
}

#[rustfmt::skip]
unsafe fn c_in_logos_blockchain_Network_info_response_AR_Ok_t(f__: &mut sdk__::convert::InFrame, mut inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_blockchain_Network_info_response_AR_Ok_t>() };
    loop { match f__.pc {
        0 => { f__.entries.push((sdk__::cbor::Value::text("connections"), sdk__::cbor::Value::Uint(u64::from(s__.connections)))); f__.pc = 1; }
        1 => { f__.entries.push((sdk__::cbor::Value::text("discovered_peers"), sdk__::cbor::Value::Uint(u64::from(s__.discovered_peers)))); f__.pc = 2; }
        2 => { f__.entries.push((sdk__::cbor::Value::text("peers"), sdk__::cbor::Value::Uint(u64::from(s__.peers)))); f__.pc = 3; }
        3 => { f__.entries.push((sdk__::cbor::Value::text("pending_connections"), sdk__::cbor::Value::Uint(u64::from(s__.pending_connections)))); f__.pc = 4; }
        4 => { f__.entries.push((sdk__::cbor::Value::text("status"), unsafe { sdk__::arena::in_text(s__.status)? })); f__.pc = 5; }
        _ => return ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::Map(::core::mem::take(&mut f__.entries)))),
    } }
}

#[rustfmt::skip]
unsafe fn c_out_logos_blockchain_Network_info_response_AR_Ok_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_blockchain_Network_info_response_AR_Ok_t>() };
    loop { match f__.pc {
        0 => { let fv__ = f__.v.get("connections").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.connections = sdk__::convert::out_u32(fv__)?; f__.pc = 1; }
        1 => { let fv__ = f__.v.get("discovered_peers").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.discovered_peers = sdk__::convert::out_u32(fv__)?; f__.pc = 2; }
        2 => { let fv__ = f__.v.get("peers").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.peers = sdk__::convert::out_u32(fv__)?; f__.pc = 3; }
        3 => { let fv__ = f__.v.get("pending_connections").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.pending_connections = sdk__::convert::out_u32(fv__)?; f__.pc = 4; }
        4 => { let fv__ = f__.v.get("status").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.status = sdk__::convert::out_text(a__, fv__)?; f__.pc = 5; }
        _ => return ::core::result::Result::Ok(::core::option::Option::None),
    } }
}

#[rustfmt::skip]
unsafe fn c_in_logos_blockchain_No_proof_t(f__: &mut sdk__::convert::InFrame, mut inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_blockchain_No_proof_t>() };
    loop { match f__.pc {
        0 => { f__.entries.push((sdk__::cbor::Value::text("kind"), unsafe { sdk__::arena::in_text(s__.kind)? })); f__.pc = 1; }
        _ => return ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::Map(::core::mem::take(&mut f__.entries)))),
    } }
}

#[rustfmt::skip]
unsafe fn c_out_logos_blockchain_No_proof_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_blockchain_No_proof_t>() };
    loop { match f__.pc {
        0 => { let fv__ = f__.v.get("kind").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.kind = sdk__::convert::out_text(a__, fv__)?; f__.pc = 1; }
        _ => return ::core::result::Result::Ok(::core::option::Option::None),
    } }
}

#[rustfmt::skip]
unsafe fn c_in_logos_blockchain_Node_info_response_AR_Ok_t(f__: &mut sdk__::convert::InFrame, mut inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_blockchain_Node_info_response_AR_Ok_t>() };
    loop { match f__.pc {
        0 => { f__.entries.push((sdk__::cbor::Value::text("chain_id"), unsafe { sdk__::arena::in_text(s__.chain_id)? })); f__.pc = 1; }
        1 => { f__.entries.push((sdk__::cbor::Value::text("commit"), unsafe { sdk__::arena::in_text(s__.commit)? })); f__.pc = 2; }
        2 => { f__.entries.push((sdk__::cbor::Value::text("peer_id"), unsafe { sdk__::arena::in_text(s__.peer_id)? })); f__.pc = 3; }
        3 => { f__.entries.push((sdk__::cbor::Value::text("status"), unsafe { sdk__::arena::in_text(s__.status)? })); f__.pc = 4; }
        4 => { f__.entries.push((sdk__::cbor::Value::text("version"), unsafe { sdk__::arena::in_text(s__.version)? })); f__.pc = 5; }
        _ => return ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::Map(::core::mem::take(&mut f__.entries)))),
    } }
}

#[rustfmt::skip]
unsafe fn c_out_logos_blockchain_Node_info_response_AR_Ok_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_blockchain_Node_info_response_AR_Ok_t>() };
    loop { match f__.pc {
        0 => { let fv__ = f__.v.get("chain_id").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.chain_id = sdk__::convert::out_text(a__, fv__)?; f__.pc = 1; }
        1 => { let fv__ = f__.v.get("commit").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.commit = sdk__::convert::out_text(a__, fv__)?; f__.pc = 2; }
        2 => { let fv__ = f__.v.get("peer_id").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.peer_id = sdk__::convert::out_text(a__, fv__)?; f__.pc = 3; }
        3 => { let fv__ = f__.v.get("status").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.status = sdk__::convert::out_text(a__, fv__)?; f__.pc = 4; }
        4 => { let fv__ = f__.v.get("version").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.version = sdk__::convert::out_text(a__, fv__)?; f__.pc = 5; }
        _ => return ::core::result::Result::Ok(::core::option::Option::None),
    } }
}

#[rustfmt::skip]
unsafe fn c_in_logos_blockchain_Note_id_t(f__: &mut sdk__::convert::InFrame, _inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_blockchain_Note_id_t>() };
    ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::Bytes(s__.data.to_vec())))
}
#[rustfmt::skip]
unsafe fn c_out_logos_blockchain_Note_id_t<'v>(_a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_blockchain_Note_id_t>() };
    sdk__::convert::out_exact_bytes(f__.v, &mut d__.data)?;
    ::core::result::Result::Ok(::core::option::Option::None)
}

#[rustfmt::skip]
unsafe fn c_in_logos_blockchain_Open_metrics_response_AR_Ok_t(f__: &mut sdk__::convert::InFrame, mut inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_blockchain_Open_metrics_response_AR_Ok_t>() };
    loop { match f__.pc {
        0 => { f__.entries.push((sdk__::cbor::Value::text("status"), unsafe { sdk__::arena::in_text(s__.status)? })); f__.pc = 1; }
        1 => { f__.entries.push((sdk__::cbor::Value::text("text"), unsafe { sdk__::arena::in_text(s__.text)? })); f__.pc = 2; }
        _ => return ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::Map(::core::mem::take(&mut f__.entries)))),
    } }
}

#[rustfmt::skip]
unsafe fn c_out_logos_blockchain_Open_metrics_response_AR_Ok_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_blockchain_Open_metrics_response_AR_Ok_t>() };
    loop { match f__.pc {
        0 => { let fv__ = f__.v.get("status").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.status = sdk__::convert::out_text(a__, fv__)?; f__.pc = 1; }
        1 => { let fv__ = f__.v.get("text").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.text = sdk__::convert::out_text(a__, fv__)?; f__.pc = 2; }
        _ => return ::core::result::Result::Ok(::core::option::Option::None),
    } }
}

#[rustfmt::skip]
unsafe fn c_in_logos_blockchain_Pow_claimable_rewards_response_AR_Ok_t(f__: &mut sdk__::convert::InFrame, mut inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_blockchain_Pow_claimable_rewards_response_AR_Ok_t>() };
    loop { match f__.pc {
        0 => { f__.entries.push((sdk__::cbor::Value::text("claimable_tickets"), sdk__::cbor::Value::Uint(s__.claimable_tickets))); f__.pc = 1; }
        1 => { let n__ = sdk__::arena::counted(s__.slots_until_expiry, s__.slots_until_expiry_count)?; let mut out__ = sdk__::convert::PartialArray::new(n__); for i__ in 0..n__ { let el__ = unsafe { *s__.slots_until_expiry.add(i__) }; out__.push(sdk__::cbor::Value::Uint(el__)); } f__.entries.push((sdk__::cbor::Value::text("slots_until_expiry"), out__.finish())); f__.pc = 2; }
        2 => { f__.entries.push((sdk__::cbor::Value::text("status"), unsafe { sdk__::arena::in_text(s__.status)? })); f__.pc = 3; }
        _ => return ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::Map(::core::mem::take(&mut f__.entries)))),
    } }
}

#[rustfmt::skip]
unsafe fn c_out_logos_blockchain_Pow_claimable_rewards_response_AR_Ok_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_blockchain_Pow_claimable_rewards_response_AR_Ok_t>() };
    loop { match f__.pc {
        0 => { let fv__ = f__.v.get("claimable_tickets").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.claimable_tickets = sdk__::convert::out_u64(fv__)?; f__.pc = 1; }
        1 => { let fv__ = f__.v.get("slots_until_expiry").ok_or_else(|| ::std::string::String::from("missing field"))?; let xs__ = fv__.as_array().ok_or_else(|| ::std::string::String::from("expected list"))?; let buf__ = a__.list::<u64>(xs__.len())?; for (i__, x__) in xs__.iter().enumerate() { unsafe { *buf__.add(i__) = sdk__::convert::out_u64(x__)?; } } d__.slots_until_expiry = buf__.cast_const(); d__.slots_until_expiry_count = xs__.len(); f__.pc = 2; }
        2 => { let fv__ = f__.v.get("status").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.status = sdk__::convert::out_text(a__, fv__)?; f__.pc = 3; }
        _ => return ::core::result::Result::Ok(::core::option::Option::None),
    } }
}

#[rustfmt::skip]
unsafe fn c_in_logos_blockchain_Pow_start_mining_response_AR_Ok_t(f__: &mut sdk__::convert::InFrame, mut inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_blockchain_Pow_start_mining_response_AR_Ok_t>() };
    loop { match f__.pc {
        0 => { f__.entries.push((sdk__::cbor::Value::text("status"), unsafe { sdk__::arena::in_text(s__.status)? })); f__.pc = 1; }
        _ => return ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::Map(::core::mem::take(&mut f__.entries)))),
    } }
}

#[rustfmt::skip]
unsafe fn c_out_logos_blockchain_Pow_start_mining_response_AR_Ok_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_blockchain_Pow_start_mining_response_AR_Ok_t>() };
    loop { match f__.pc {
        0 => { let fv__ = f__.v.get("status").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.status = sdk__::convert::out_text(a__, fv__)?; f__.pc = 1; }
        _ => return ::core::result::Result::Ok(::core::option::Option::None),
    } }
}

#[rustfmt::skip]
unsafe fn c_in_logos_blockchain_Pow_stop_mining_response_AR_Ok_t(f__: &mut sdk__::convert::InFrame, mut inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_blockchain_Pow_stop_mining_response_AR_Ok_t>() };
    loop { match f__.pc {
        0 => { f__.entries.push((sdk__::cbor::Value::text("status"), unsafe { sdk__::arena::in_text(s__.status)? })); f__.pc = 1; }
        _ => return ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::Map(::core::mem::take(&mut f__.entries)))),
    } }
}

#[rustfmt::skip]
unsafe fn c_out_logos_blockchain_Pow_stop_mining_response_AR_Ok_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_blockchain_Pow_stop_mining_response_AR_Ok_t>() };
    loop { match f__.pc {
        0 => { let fv__ = f__.v.get("status").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.status = sdk__::convert::out_text(a__, fv__)?; f__.pc = 1; }
        _ => return ::core::result::Result::Ok(::core::option::Option::None),
    } }
}

#[rustfmt::skip]
unsafe fn c_in_logos_blockchain_Proof_reason_t(f__: &mut sdk__::convert::InFrame, inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    if f__.pc == 1 { return ::core::result::Result::Ok(sdk__::convert::InAction::Done(inc__.unwrap())); }
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_blockchain_Proof_reason_t>() };
    match s__.kind {
        0 => ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::text("declaration-not-found"))),
        1 => ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::text("first-epoch"))),
        2 => ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::text("funding-failed"))),
        3 => ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::text("mempool-rejected"))),
        4 => ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::text("network-below-minimum"))),
        5 => ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::text("no-proof"))),
        6 => ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::text("not-in-activity-epoch"))),
        7 => ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::text("transaction-build-failed"))),
        k__ => ::core::result::Result::Err(::std::format!("invalid discriminant {k__} for logos_blockchain_Proof_reason_t")),
    }
}

#[rustfmt::skip]
unsafe fn c_out_logos_blockchain_Proof_reason_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    if f__.pc == 1 { return ::core::result::Result::Ok(::core::option::Option::None); }
    f__.pc = 1;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_blockchain_Proof_reason_t>() };
    let arm__ = sdk__::schema::select_arm(<t__::blockchain::ProofReason as sdk__::typed::Typed>::schema(), f__.v).ok_or_else(|| ::std::string::String::from("no matching choice arm"))?;
    match arm__ {
        4 => { d__.kind = 0; ::core::result::Result::Ok(::core::option::Option::None) }
        1 => { d__.kind = 1; ::core::result::Result::Ok(::core::option::Option::None) }
        2 => { d__.kind = 2; ::core::result::Result::Ok(::core::option::Option::None) }
        3 => { d__.kind = 3; ::core::result::Result::Ok(::core::option::Option::None) }
        5 => { d__.kind = 4; ::core::result::Result::Ok(::core::option::Option::None) }
        0 => { d__.kind = 5; ::core::result::Result::Ok(::core::option::Option::None) }
        6 => { d__.kind = 6; ::core::result::Result::Ok(::core::option::Option::None) }
        7 => { d__.kind = 7; ::core::result::Result::Ok(::core::option::Option::None) }
        _ => ::core::result::Result::Err(::std::string::String::from("unexpected choice arm")),
    }
}

#[rustfmt::skip]
unsafe fn c_in_logos_blockchain_Proof_state_t(f__: &mut sdk__::convert::InFrame, inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    if f__.pc == 1 { return ::core::result::Result::Ok(sdk__::convert::InAction::Done(inc__.unwrap())); }
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_blockchain_Proof_state_t>() };
    match s__.kind {
        0 => ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::text("accepted"))),
        1 => ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::text("failed"))),
        2 => ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::text("not-required"))),
        3 => ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::text("pending"))),
        k__ => ::core::result::Result::Err(::std::format!("invalid discriminant {k__} for logos_blockchain_Proof_state_t")),
    }
}

#[rustfmt::skip]
unsafe fn c_out_logos_blockchain_Proof_state_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    if f__.pc == 1 { return ::core::result::Result::Ok(::core::option::Option::None); }
    f__.pc = 1;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_blockchain_Proof_state_t>() };
    let arm__ = sdk__::schema::select_arm(<t__::blockchain::ProofState as sdk__::typed::Typed>::schema(), f__.v).ok_or_else(|| ::std::string::String::from("no matching choice arm"))?;
    match arm__ {
        2 => { d__.kind = 0; ::core::result::Result::Ok(::core::option::Option::None) }
        0 => { d__.kind = 1; ::core::result::Result::Ok(::core::option::Option::None) }
        3 => { d__.kind = 2; ::core::result::Result::Ok(::core::option::Option::None) }
        1 => { d__.kind = 3; ::core::result::Result::Ok(::core::option::Option::None) }
        _ => ::core::result::Result::Err(::std::string::String::from("unexpected choice arm")),
    }
}

#[rustfmt::skip]
unsafe fn c_in_logos_blockchain_Protocol_names_t(f__: &mut sdk__::convert::InFrame, mut inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_blockchain_Protocol_names_t>() };
    loop { match f__.pc {
        0 => { f__.entries.push((sdk__::cbor::Value::text("blend"), unsafe { sdk__::arena::in_text(s__.blend)? })); f__.pc = 1; }
        1 => { f__.entries.push((sdk__::cbor::Value::text("chain_sync"), unsafe { sdk__::arena::in_text(s__.chain_sync)? })); f__.pc = 2; }
        2 => { f__.entries.push((sdk__::cbor::Value::text("cryptarchia"), unsafe { sdk__::arena::in_text(s__.cryptarchia)? })); f__.pc = 3; }
        3 => { f__.entries.push((sdk__::cbor::Value::text("identify"), unsafe { sdk__::arena::in_text(s__.identify)? })); f__.pc = 4; }
        4 => { f__.entries.push((sdk__::cbor::Value::text("kademlia"), unsafe { sdk__::arena::in_text(s__.kademlia)? })); f__.pc = 5; }
        5 => { f__.entries.push((sdk__::cbor::Value::text("mempool"), unsafe { sdk__::arena::in_text(s__.mempool)? })); f__.pc = 6; }
        _ => return ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::Map(::core::mem::take(&mut f__.entries)))),
    } }
}

#[rustfmt::skip]
unsafe fn c_out_logos_blockchain_Protocol_names_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_blockchain_Protocol_names_t>() };
    loop { match f__.pc {
        0 => { let fv__ = f__.v.get("blend").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.blend = sdk__::convert::out_text(a__, fv__)?; f__.pc = 1; }
        1 => { let fv__ = f__.v.get("chain_sync").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.chain_sync = sdk__::convert::out_text(a__, fv__)?; f__.pc = 2; }
        2 => { let fv__ = f__.v.get("cryptarchia").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.cryptarchia = sdk__::convert::out_text(a__, fv__)?; f__.pc = 3; }
        3 => { let fv__ = f__.v.get("identify").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.identify = sdk__::convert::out_text(a__, fv__)?; f__.pc = 4; }
        4 => { let fv__ = f__.v.get("kademlia").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.kademlia = sdk__::convert::out_text(a__, fv__)?; f__.pc = 5; }
        5 => { let fv__ = f__.v.get("mempool").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.mempool = sdk__::convert::out_text(a__, fv__)?; f__.pc = 6; }
        _ => return ::core::result::Result::Ok(::core::option::Option::None),
    } }
}

#[rustfmt::skip]
unsafe fn c_in_logos_blockchain_Request_id_t(f__: &mut sdk__::convert::InFrame, _inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_blockchain_Request_id_t>() };
    ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::Bytes(s__.data.to_vec())))
}
#[rustfmt::skip]
unsafe fn c_out_logos_blockchain_Request_id_t<'v>(_a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_blockchain_Request_id_t>() };
    sdk__::convert::out_exact_bytes(f__.v, &mut d__.data)?;
    ::core::result::Result::Ok(::core::option::Option::None)
}

#[rustfmt::skip]
unsafe fn c_in_logos_blockchain_Signature_t(f__: &mut sdk__::convert::InFrame, _inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_blockchain_Signature_t>() };
    ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::Bytes(s__.data.to_vec())))
}
#[rustfmt::skip]
unsafe fn c_out_logos_blockchain_Signature_t<'v>(_a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_blockchain_Signature_t>() };
    sdk__::convert::out_exact_bytes(f__.v, &mut d__.data)?;
    ::core::result::Result::Ok(::core::option::Option::None)
}

#[rustfmt::skip]
unsafe fn c_in_logos_blockchain_Spend_status_response_AR_Interrupted_t(f__: &mut sdk__::convert::InFrame, mut inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_blockchain_Spend_status_response_AR_Interrupted_t>() };
    loop { match f__.pc {
        0 => { f__.entries.push((sdk__::cbor::Value::text("status"), unsafe { sdk__::arena::in_text(s__.status)? })); f__.pc = 1; }
        _ => return ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::Map(::core::mem::take(&mut f__.entries)))),
    } }
}

#[rustfmt::skip]
unsafe fn c_out_logos_blockchain_Spend_status_response_AR_Interrupted_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_blockchain_Spend_status_response_AR_Interrupted_t>() };
    loop { match f__.pc {
        0 => { let fv__ = f__.v.get("status").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.status = sdk__::convert::out_text(a__, fv__)?; f__.pc = 1; }
        _ => return ::core::result::Result::Ok(::core::option::Option::None),
    } }
}

#[rustfmt::skip]
unsafe fn c_in_logos_blockchain_Spend_status_response_AR_Running_t(f__: &mut sdk__::convert::InFrame, mut inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_blockchain_Spend_status_response_AR_Running_t>() };
    loop { match f__.pc {
        0 => { f__.entries.push((sdk__::cbor::Value::text("status"), unsafe { sdk__::arena::in_text(s__.status)? })); f__.pc = 1; }
        _ => return ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::Map(::core::mem::take(&mut f__.entries)))),
    } }
}

#[rustfmt::skip]
unsafe fn c_out_logos_blockchain_Spend_status_response_AR_Running_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_blockchain_Spend_status_response_AR_Running_t>() };
    loop { match f__.pc {
        0 => { let fv__ = f__.v.get("status").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.status = sdk__::convert::out_text(a__, fv__)?; f__.pc = 1; }
        _ => return ::core::result::Result::Ok(::core::option::Option::None),
    } }
}

#[rustfmt::skip]
unsafe fn c_in_logos_blockchain_Spend_status_response_AR_Unknown_t(f__: &mut sdk__::convert::InFrame, mut inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_blockchain_Spend_status_response_AR_Unknown_t>() };
    loop { match f__.pc {
        0 => { f__.entries.push((sdk__::cbor::Value::text("status"), unsafe { sdk__::arena::in_text(s__.status)? })); f__.pc = 1; }
        _ => return ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::Map(::core::mem::take(&mut f__.entries)))),
    } }
}

#[rustfmt::skip]
unsafe fn c_out_logos_blockchain_Spend_status_response_AR_Unknown_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_blockchain_Spend_status_response_AR_Unknown_t>() };
    loop { match f__.pc {
        0 => { let fv__ = f__.v.get("status").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.status = sdk__::convert::out_text(a__, fv__)?; f__.pc = 1; }
        _ => return ::core::result::Result::Ok(::core::option::Option::None),
    } }
}

#[rustfmt::skip]
unsafe fn c_in_logos_blockchain_Tick_unit_t(f__: &mut sdk__::convert::InFrame, inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    if f__.pc == 1 { return ::core::result::Result::Ok(sdk__::convert::InAction::Done(inc__.unwrap())); }
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_blockchain_Tick_unit_t>() };
    match s__.kind {
        0 => ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::text("seconds"))),
        1 => ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::text("slots"))),
        k__ => ::core::result::Result::Err(::std::format!("invalid discriminant {k__} for logos_blockchain_Tick_unit_t")),
    }
}

#[rustfmt::skip]
unsafe fn c_out_logos_blockchain_Tick_unit_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    if f__.pc == 1 { return ::core::result::Result::Ok(::core::option::Option::None); }
    f__.pc = 1;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_blockchain_Tick_unit_t>() };
    let arm__ = sdk__::schema::select_arm(<t__::blockchain::TickUnit as sdk__::typed::Typed>::schema(), f__.v).ok_or_else(|| ::std::string::String::from("no matching choice arm"))?;
    match arm__ {
        1 => { d__.kind = 0; ::core::result::Result::Ok(::core::option::Option::None) }
        0 => { d__.kind = 1; ::core::result::Result::Ok(::core::option::Option::None) }
        _ => ::core::result::Result::Err(::std::string::String::from("unexpected choice arm")),
    }
}

#[rustfmt::skip]
unsafe fn c_in_logos_blockchain_Transaction_response_AR_Not_found_t(f__: &mut sdk__::convert::InFrame, mut inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_blockchain_Transaction_response_AR_Not_found_t>() };
    loop { match f__.pc {
        0 => { f__.entries.push((sdk__::cbor::Value::text("status"), unsafe { sdk__::arena::in_text(s__.status)? })); f__.pc = 1; }
        _ => return ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::Map(::core::mem::take(&mut f__.entries)))),
    } }
}

#[rustfmt::skip]
unsafe fn c_out_logos_blockchain_Transaction_response_AR_Not_found_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_blockchain_Transaction_response_AR_Not_found_t>() };
    loop { match f__.pc {
        0 => { let fv__ = f__.v.get("status").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.status = sdk__::convert::out_text(a__, fv__)?; f__.pc = 1; }
        _ => return ::core::result::Result::Ok(::core::option::Option::None),
    } }
}

#[rustfmt::skip]
unsafe fn c_in_logos_blockchain_Wallet_notes_response_AR_Not_found_t(f__: &mut sdk__::convert::InFrame, mut inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_blockchain_Wallet_notes_response_AR_Not_found_t>() };
    loop { match f__.pc {
        0 => { f__.entries.push((sdk__::cbor::Value::text("status"), unsafe { sdk__::arena::in_text(s__.status)? })); f__.pc = 1; }
        _ => return ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::Map(::core::mem::take(&mut f__.entries)))),
    } }
}

#[rustfmt::skip]
unsafe fn c_out_logos_blockchain_Wallet_notes_response_AR_Not_found_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_blockchain_Wallet_notes_response_AR_Not_found_t>() };
    loop { match f__.pc {
        0 => { let fv__ = f__.v.get("status").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.status = sdk__::convert::out_text(a__, fv__)?; f__.pc = 1; }
        _ => return ::core::result::Result::Ok(::core::option::Option::None),
    } }
}

#[rustfmt::skip]
unsafe fn c_in_logos_lcn_NS_metrics_source_Collect_open_metrics_text_response_AR_Map_text_t(f__: &mut sdk__::convert::InFrame, mut inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_lcn_NS_metrics_source_Collect_open_metrics_text_response_AR_Map_text_t>() };
    loop { match f__.pc {
        0 => { f__.entries.push((sdk__::cbor::Value::text("text"), unsafe { sdk__::arena::in_text(s__.text)? })); f__.pc = 1; }
        _ => return ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::Map(::core::mem::take(&mut f__.entries)))),
    } }
}

#[rustfmt::skip]
unsafe fn c_out_logos_lcn_NS_metrics_source_Collect_open_metrics_text_response_AR_Map_text_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_lcn_NS_metrics_source_Collect_open_metrics_text_response_AR_Map_text_t>() };
    loop { match f__.pc {
        0 => { let fv__ = f__.v.get("text").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.text = sdk__::convert::out_text(a__, fv__)?; f__.pc = 1; }
        _ => return ::core::result::Result::Ok(::core::option::Option::None),
    } }
}

#[rustfmt::skip]
unsafe fn c_in_logos_lcn_NS_metrics_source_Failure_Code_t(f__: &mut sdk__::convert::InFrame, inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    if f__.pc == 1 { return ::core::result::Result::Ok(sdk__::convert::InAction::Done(inc__.unwrap())); }
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_lcn_NS_metrics_source_Failure_Code_t>() };
    match s__.kind {
        0 => ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::text("failed"))),
        1 => ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::text("metrics-off"))),
        2 => ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::text("too-large"))),
        3 => ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::text("unavailable"))),
        k__ => ::core::result::Result::Err(::std::format!("invalid discriminant {k__} for logos_lcn_NS_metrics_source_Failure_Code_t")),
    }
}

#[rustfmt::skip]
unsafe fn c_out_logos_lcn_NS_metrics_source_Failure_Code_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    if f__.pc == 1 { return ::core::result::Result::Ok(::core::option::Option::None); }
    f__.pc = 1;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_lcn_NS_metrics_source_Failure_Code_t>() };
    let arm__ = sdk__::schema::select_arm(<t__::lcn::metrics_source::Failure_Code as sdk__::typed::Typed>::schema(), f__.v).ok_or_else(|| ::std::string::String::from("no matching choice arm"))?;
    match arm__ {
        0 => { d__.kind = 0; ::core::result::Result::Ok(::core::option::Option::None) }
        2 => { d__.kind = 1; ::core::result::Result::Ok(::core::option::Option::None) }
        1 => { d__.kind = 2; ::core::result::Result::Ok(::core::option::Option::None) }
        3 => { d__.kind = 3; ::core::result::Result::Ok(::core::option::Option::None) }
        _ => ::core::result::Result::Err(::std::string::String::from("unexpected choice arm")),
    }
}

#[rustfmt::skip]
unsafe fn c_in_logos_lcn_NS_metrics_source_Label_t(f__: &mut sdk__::convert::InFrame, mut inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_lcn_NS_metrics_source_Label_t>() };
    loop { match f__.pc {
        0 => { f__.entries.push((sdk__::cbor::Value::text("name"), unsafe { sdk__::arena::in_text(s__.name)? })); f__.pc = 1; }
        1 => { f__.entries.push((sdk__::cbor::Value::text("value"), unsafe { sdk__::arena::in_text(s__.value)? })); f__.pc = 2; }
        _ => return ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::Map(::core::mem::take(&mut f__.entries)))),
    } }
}

#[rustfmt::skip]
unsafe fn c_out_logos_lcn_NS_metrics_source_Label_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_lcn_NS_metrics_source_Label_t>() };
    loop { match f__.pc {
        0 => { let fv__ = f__.v.get("name").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.name = sdk__::convert::out_text(a__, fv__)?; f__.pc = 1; }
        1 => { let fv__ = f__.v.get("value").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.value = sdk__::convert::out_text(a__, fv__)?; f__.pc = 2; }
        _ => return ::core::result::Result::Ok(::core::option::Option::None),
    } }
}

#[rustfmt::skip]
unsafe fn c_in_logos_lcn_NS_metrics_source_Metric_kind_t(f__: &mut sdk__::convert::InFrame, inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    if f__.pc == 1 { return ::core::result::Result::Ok(sdk__::convert::InAction::Done(inc__.unwrap())); }
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_lcn_NS_metrics_source_Metric_kind_t>() };
    match s__.kind {
        0 => ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::text("counter"))),
        1 => ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::text("gauge"))),
        2 => ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::text("gaugehistogram"))),
        3 => ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::text("histogram"))),
        4 => ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::text("info"))),
        5 => ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::text("stateset"))),
        6 => ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::text("summary"))),
        7 => ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::text("unknown"))),
        k__ => ::core::result::Result::Err(::std::format!("invalid discriminant {k__} for logos_lcn_NS_metrics_source_Metric_kind_t")),
    }
}

#[rustfmt::skip]
unsafe fn c_out_logos_lcn_NS_metrics_source_Metric_kind_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    if f__.pc == 1 { return ::core::result::Result::Ok(::core::option::Option::None); }
    f__.pc = 1;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_lcn_NS_metrics_source_Metric_kind_t>() };
    let arm__ = sdk__::schema::select_arm(<t__::lcn::metrics_source::MetricKind as sdk__::typed::Typed>::schema(), f__.v).ok_or_else(|| ::std::string::String::from("no matching choice arm"))?;
    match arm__ {
        2 => { d__.kind = 0; ::core::result::Result::Ok(::core::option::Option::None) }
        1 => { d__.kind = 1; ::core::result::Result::Ok(::core::option::Option::None) }
        7 => { d__.kind = 2; ::core::result::Result::Ok(::core::option::Option::None) }
        6 => { d__.kind = 3; ::core::result::Result::Ok(::core::option::Option::None) }
        0 => { d__.kind = 4; ::core::result::Result::Ok(::core::option::Option::None) }
        5 => { d__.kind = 5; ::core::result::Result::Ok(::core::option::Option::None) }
        3 => { d__.kind = 6; ::core::result::Result::Ok(::core::option::Option::None) }
        4 => { d__.kind = 7; ::core::result::Result::Ok(::core::option::Option::None) }
        _ => ::core::result::Result::Err(::std::string::String::from("unexpected choice arm")),
    }
}

#[rustfmt::skip]
unsafe fn c_in_logos_blockchain_Add_placed_key_response_AR_Next_start_ok_t(f__: &mut sdk__::convert::InFrame, mut inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_blockchain_Add_placed_key_response_AR_Next_start_ok_t>() };
    loop { match f__.pc {
        0 => { f__.entries.push((sdk__::cbor::Value::text("applies"), unsafe { sdk__::arena::in_text(s__.applies)? })); f__.pc = 1; }
        1 => { f__.pc = 2; return ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_blockchain_Key_t, (&raw const s__.public_key).cast(), f__.depth + 1))); }
        2 => { f__.entries.push((sdk__::cbor::Value::text("public_key"), inc__.take().unwrap())); f__.pc = 3; }
        3 => { f__.entries.push((sdk__::cbor::Value::text("status"), unsafe { sdk__::arena::in_text(s__.status)? })); f__.pc = 4; }
        4 => { f__.entries.push((sdk__::cbor::Value::text("title"), unsafe { sdk__::arena::in_text(s__.title)? })); f__.pc = 5; }
        _ => return ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::Map(::core::mem::take(&mut f__.entries)))),
    } }
}

#[rustfmt::skip]
unsafe fn c_out_logos_blockchain_Add_placed_key_response_AR_Next_start_ok_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_blockchain_Add_placed_key_response_AR_Next_start_ok_t>() };
    loop { match f__.pc {
        0 => { let fv__ = f__.v.get("applies").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.applies = sdk__::convert::out_text(a__, fv__)?; f__.pc = 1; }
        1 => { let fv__ = f__.v.get("public_key").ok_or_else(|| ::std::string::String::from("missing field"))?; f__.pc = 2; return ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_blockchain_Key_t, fv__, (&raw mut d__.public_key).cast(), f__.depth + 1))); }
        2 => { let fv__ = f__.v.get("status").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.status = sdk__::convert::out_text(a__, fv__)?; f__.pc = 3; }
        3 => { let fv__ = f__.v.get("title").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.title = sdk__::convert::out_text(a__, fv__)?; f__.pc = 4; }
        _ => return ::core::result::Result::Ok(::core::option::Option::None),
    } }
}

#[rustfmt::skip]
unsafe fn c_in_logos_blockchain_Add_placed_key_response_AR_Unavailable_t(f__: &mut sdk__::convert::InFrame, mut inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_blockchain_Add_placed_key_response_AR_Unavailable_t>() };
    loop { match f__.pc {
        0 => { f__.entries.push((sdk__::cbor::Value::text("code"), unsafe { sdk__::arena::in_text(s__.code)? })); f__.pc = 1; }
        1 => { f__.entries.push((sdk__::cbor::Value::text("reason"), unsafe { sdk__::arena::in_text(s__.reason)? })); f__.pc = 2; }
        2 => { f__.entries.push((sdk__::cbor::Value::text("status"), unsafe { sdk__::arena::in_text(s__.status)? })); f__.pc = 3; }
        _ => return ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::Map(::core::mem::take(&mut f__.entries)))),
    } }
}

#[rustfmt::skip]
unsafe fn c_out_logos_blockchain_Add_placed_key_response_AR_Unavailable_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_blockchain_Add_placed_key_response_AR_Unavailable_t>() };
    loop { match f__.pc {
        0 => { let fv__ = f__.v.get("code").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.code = sdk__::convert::out_text(a__, fv__)?; f__.pc = 1; }
        1 => { let fv__ = f__.v.get("reason").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.reason = sdk__::convert::out_text(a__, fv__)?; f__.pc = 2; }
        2 => { let fv__ = f__.v.get("status").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.status = sdk__::convert::out_text(a__, fv__)?; f__.pc = 3; }
        _ => return ::core::result::Result::Ok(::core::option::Option::None),
    } }
}

#[rustfmt::skip]
unsafe fn c_in_logos_blockchain_Balance_response_AR_Ok_t(f__: &mut sdk__::convert::InFrame, mut inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_blockchain_Balance_response_AR_Ok_t>() };
    loop { match f__.pc {
        0 => { f__.entries.push((sdk__::cbor::Value::text("balance"), sdk__::cbor::Value::Uint(s__.balance))); f__.pc = 1; }
        1 => { f__.entries.push((sdk__::cbor::Value::text("status"), unsafe { sdk__::arena::in_text(s__.status)? })); f__.pc = 2; }
        2 => { f__.pc = 3; return ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_blockchain_Header_id_t, (&raw const s__.tip).cast(), f__.depth + 1))); }
        3 => { f__.entries.push((sdk__::cbor::Value::text("tip"), inc__.take().unwrap())); f__.pc = 4; }
        _ => return ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::Map(::core::mem::take(&mut f__.entries)))),
    } }
}

#[rustfmt::skip]
unsafe fn c_out_logos_blockchain_Balance_response_AR_Ok_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_blockchain_Balance_response_AR_Ok_t>() };
    loop { match f__.pc {
        0 => { let fv__ = f__.v.get("balance").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.balance = sdk__::convert::out_u64(fv__)?; f__.pc = 1; }
        1 => { let fv__ = f__.v.get("status").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.status = sdk__::convert::out_text(a__, fv__)?; f__.pc = 2; }
        2 => { let fv__ = f__.v.get("tip").ok_or_else(|| ::std::string::String::from("missing field"))?; f__.pc = 3; return ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_blockchain_Header_id_t, fv__, (&raw mut d__.tip).cast(), f__.depth + 1))); }
        _ => return ::core::result::Result::Ok(::core::option::Option::None),
    } }
}

#[rustfmt::skip]
unsafe fn c_in_logos_blockchain_Balance_response_AR_Unavailable_t(f__: &mut sdk__::convert::InFrame, mut inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_blockchain_Balance_response_AR_Unavailable_t>() };
    loop { match f__.pc {
        0 => { f__.entries.push((sdk__::cbor::Value::text("code"), unsafe { sdk__::arena::in_text(s__.code)? })); f__.pc = 1; }
        1 => { f__.entries.push((sdk__::cbor::Value::text("reason"), unsafe { sdk__::arena::in_text(s__.reason)? })); f__.pc = 2; }
        2 => { f__.entries.push((sdk__::cbor::Value::text("status"), unsafe { sdk__::arena::in_text(s__.status)? })); f__.pc = 3; }
        _ => return ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::Map(::core::mem::take(&mut f__.entries)))),
    } }
}

#[rustfmt::skip]
unsafe fn c_out_logos_blockchain_Balance_response_AR_Unavailable_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_blockchain_Balance_response_AR_Unavailable_t>() };
    loop { match f__.pc {
        0 => { let fv__ = f__.v.get("code").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.code = sdk__::convert::out_text(a__, fv__)?; f__.pc = 1; }
        1 => { let fv__ = f__.v.get("reason").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.reason = sdk__::convert::out_text(a__, fv__)?; f__.pc = 2; }
        2 => { let fv__ = f__.v.get("status").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.status = sdk__::convert::out_text(a__, fv__)?; f__.pc = 3; }
        _ => return ::core::result::Result::Ok(::core::option::Option::None),
    } }
}

#[rustfmt::skip]
unsafe fn c_in_logos_blockchain_Blend_activity_t(f__: &mut sdk__::convert::InFrame, mut inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_blockchain_Blend_activity_t>() };
    loop { match f__.pc {
        0 => { if !s__.has_activity_epoch { f__.pc = 1; continue; } f__.entries.push((sdk__::cbor::Value::text("activity_epoch"), sdk__::cbor::Value::Uint(u64::from(s__.activity_epoch)))); f__.pc = 1; }
        1 => { f__.entries.push((sdk__::cbor::Value::text("last_active_epoch"), sdk__::cbor::Value::Uint(u64::from(s__.last_active_epoch)))); f__.pc = 2; }
        2 => { if !s__.has_last_fee { f__.pc = 3; continue; } f__.entries.push((sdk__::cbor::Value::text("last_fee"), sdk__::cbor::Value::Uint(s__.last_fee))); f__.pc = 3; }
        3 => { f__.pc = 4; return ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_blockchain_Proof_state_t, (&raw const s__.proof).cast(), f__.depth + 1))); }
        4 => { f__.entries.push((sdk__::cbor::Value::text("proof"), inc__.take().unwrap())); f__.pc = 5; }
        5 => { if !s__.has_proof_reason { f__.pc = 7; continue; } f__.pc = 6; return ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_blockchain_Proof_reason_t, (&raw const s__.proof_reason).cast(), f__.depth + 1))); }
        6 => { f__.entries.push((sdk__::cbor::Value::text("proof_reason"), inc__.take().unwrap())); f__.pc = 7; }
        _ => return ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::Map(::core::mem::take(&mut f__.entries)))),
    } }
}

#[rustfmt::skip]
unsafe fn c_out_logos_blockchain_Blend_activity_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_blockchain_Blend_activity_t>() };
    loop { match f__.pc {
        0 => { let ::core::option::Option::Some(fv__) = f__.v.get("activity_epoch") else { d__.has_activity_epoch = false; f__.pc = 1; continue; }; d__.has_activity_epoch = true; d__.activity_epoch = sdk__::convert::out_u32(fv__)?; f__.pc = 1; }
        1 => { let fv__ = f__.v.get("last_active_epoch").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.last_active_epoch = sdk__::convert::out_u32(fv__)?; f__.pc = 2; }
        2 => { let ::core::option::Option::Some(fv__) = f__.v.get("last_fee") else { d__.has_last_fee = false; f__.pc = 3; continue; }; d__.has_last_fee = true; d__.last_fee = sdk__::convert::out_u64(fv__)?; f__.pc = 3; }
        3 => { let fv__ = f__.v.get("proof").ok_or_else(|| ::std::string::String::from("missing field"))?; f__.pc = 4; return ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_blockchain_Proof_state_t, fv__, (&raw mut d__.proof).cast(), f__.depth + 1))); }
        4 => { let ::core::option::Option::Some(fv__) = f__.v.get("proof_reason") else { d__.has_proof_reason = false; f__.pc = 5; continue; }; d__.has_proof_reason = true; f__.pc = 5; return ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_blockchain_Proof_reason_t, fv__, (&raw mut d__.proof_reason).cast(), f__.depth + 1))); }
        _ => return ::core::result::Result::Ok(::core::option::Option::None),
    } }
}

#[rustfmt::skip]
unsafe fn c_in_logos_blockchain_Blend_activity_proof_t(f__: &mut sdk__::convert::InFrame, mut inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_blockchain_Blend_activity_proof_t>() };
    loop { match f__.pc {
        0 => { f__.entries.push((sdk__::cbor::Value::text("epoch"), sdk__::cbor::Value::Uint(u64::from(s__.epoch)))); f__.pc = 1; }
        1 => { f__.pc = 2; return ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_blockchain_Hash_t, (&raw const s__.key_nullifier).cast(), f__.depth + 1))); }
        2 => { f__.entries.push((sdk__::cbor::Value::text("key_nullifier"), inc__.take().unwrap())); f__.pc = 3; }
        3 => { f__.pc = 4; return ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_blockchain_Groth16_proof_t, (&raw const s__.quota_proof).cast(), f__.depth + 1))); }
        4 => { f__.entries.push((sdk__::cbor::Value::text("quota_proof"), inc__.take().unwrap())); f__.pc = 5; }
        5 => { f__.pc = 6; return ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_blockchain_Hash_t, (&raw const s__.selection_randomness).cast(), f__.depth + 1))); }
        6 => { f__.entries.push((sdk__::cbor::Value::text("selection_randomness"), inc__.take().unwrap())); f__.pc = 7; }
        7 => { f__.pc = 8; return ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_blockchain_Key_t, (&raw const s__.signing_key).cast(), f__.depth + 1))); }
        8 => { f__.entries.push((sdk__::cbor::Value::text("signing_key"), inc__.take().unwrap())); f__.pc = 9; }
        _ => return ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::Map(::core::mem::take(&mut f__.entries)))),
    } }
}

#[rustfmt::skip]
unsafe fn c_out_logos_blockchain_Blend_activity_proof_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_blockchain_Blend_activity_proof_t>() };
    loop { match f__.pc {
        0 => { let fv__ = f__.v.get("epoch").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.epoch = sdk__::convert::out_u32(fv__)?; f__.pc = 1; }
        1 => { let fv__ = f__.v.get("key_nullifier").ok_or_else(|| ::std::string::String::from("missing field"))?; f__.pc = 2; return ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_blockchain_Hash_t, fv__, (&raw mut d__.key_nullifier).cast(), f__.depth + 1))); }
        2 => { let fv__ = f__.v.get("quota_proof").ok_or_else(|| ::std::string::String::from("missing field"))?; f__.pc = 3; return ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_blockchain_Groth16_proof_t, fv__, (&raw mut d__.quota_proof).cast(), f__.depth + 1))); }
        3 => { let fv__ = f__.v.get("selection_randomness").ok_or_else(|| ::std::string::String::from("missing field"))?; f__.pc = 4; return ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_blockchain_Hash_t, fv__, (&raw mut d__.selection_randomness).cast(), f__.depth + 1))); }
        4 => { let fv__ = f__.v.get("signing_key").ok_or_else(|| ::std::string::String::from("missing field"))?; f__.pc = 5; return ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_blockchain_Key_t, fv__, (&raw mut d__.signing_key).cast(), f__.depth + 1))); }
        _ => return ::core::result::Result::Ok(::core::option::Option::None),
    } }
}

#[rustfmt::skip]
unsafe fn c_in_logos_blockchain_Blend_declaration_t(f__: &mut sdk__::convert::InFrame, mut inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_blockchain_Blend_declaration_t>() };
    loop { match f__.pc {
        0 => { f__.entries.push((sdk__::cbor::Value::text("created_epoch"), sdk__::cbor::Value::Uint(u64::from(s__.created_epoch)))); f__.pc = 1; }
        1 => { f__.entries.push((sdk__::cbor::Value::text("first_epoch_in_snapshot"), sdk__::cbor::Value::Uint(u64::from(s__.first_epoch_in_snapshot)))); f__.pc = 2; }
        2 => { f__.pc = 3; return ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_blockchain_Hash_t, (&raw const s__.id).cast(), f__.depth + 1))); }
        3 => { f__.entries.push((sdk__::cbor::Value::text("id"), inc__.take().unwrap())); f__.pc = 4; }
        4 => { let n__ = sdk__::arena::counted(s__.locators, s__.locators_count)?; let mut out__ = sdk__::convert::PartialArray::new(n__); for i__ in 0..n__ { let el__ = unsafe { *s__.locators.add(i__) }; out__.push(unsafe { sdk__::arena::in_text(el__)? }); } f__.entries.push((sdk__::cbor::Value::text("locators"), out__.finish())); f__.pc = 5; }
        5 => { f__.pc = 6; return ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_blockchain_Note_id_t, (&raw const s__.locked_note_id).cast(), f__.depth + 1))); }
        6 => { f__.entries.push((sdk__::cbor::Value::text("locked_note_id"), inc__.take().unwrap())); f__.pc = 7; }
        7 => { f__.pc = 8; return ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_blockchain_Key_t, (&raw const s__.provider_id).cast(), f__.depth + 1))); }
        8 => { f__.entries.push((sdk__::cbor::Value::text("provider_id"), inc__.take().unwrap())); f__.pc = 9; }
        9 => { if !s__.has_withdraw_at { f__.pc = 10; continue; } f__.entries.push((sdk__::cbor::Value::text("withdraw_at"), sdk__::cbor::Value::Uint(u64::from(s__.withdraw_at)))); f__.pc = 10; }
        10 => { f__.pc = 11; return ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_blockchain_Key_t, (&raw const s__.zk_id).cast(), f__.depth + 1))); }
        11 => { f__.entries.push((sdk__::cbor::Value::text("zk_id"), inc__.take().unwrap())); f__.pc = 12; }
        _ => return ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::Map(::core::mem::take(&mut f__.entries)))),
    } }
}

#[rustfmt::skip]
unsafe fn c_out_logos_blockchain_Blend_declaration_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_blockchain_Blend_declaration_t>() };
    loop { match f__.pc {
        0 => { let fv__ = f__.v.get("created_epoch").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.created_epoch = sdk__::convert::out_u32(fv__)?; f__.pc = 1; }
        1 => { let fv__ = f__.v.get("first_epoch_in_snapshot").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.first_epoch_in_snapshot = sdk__::convert::out_u32(fv__)?; f__.pc = 2; }
        2 => { let fv__ = f__.v.get("id").ok_or_else(|| ::std::string::String::from("missing field"))?; f__.pc = 3; return ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_blockchain_Hash_t, fv__, (&raw mut d__.id).cast(), f__.depth + 1))); }
        3 => { let fv__ = f__.v.get("locators").ok_or_else(|| ::std::string::String::from("missing field"))?; let xs__ = fv__.as_array().ok_or_else(|| ::std::string::String::from("expected list"))?; let buf__ = a__.list::<t__::C::logos_tstr_size_0_512_t>(xs__.len())?; for (i__, x__) in xs__.iter().enumerate() { unsafe { *buf__.add(i__) = sdk__::convert::out_text(a__, x__)?; } } d__.locators = buf__.cast_const(); d__.locators_count = xs__.len(); f__.pc = 4; }
        4 => { let fv__ = f__.v.get("locked_note_id").ok_or_else(|| ::std::string::String::from("missing field"))?; f__.pc = 5; return ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_blockchain_Note_id_t, fv__, (&raw mut d__.locked_note_id).cast(), f__.depth + 1))); }
        5 => { let fv__ = f__.v.get("provider_id").ok_or_else(|| ::std::string::String::from("missing field"))?; f__.pc = 6; return ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_blockchain_Key_t, fv__, (&raw mut d__.provider_id).cast(), f__.depth + 1))); }
        6 => { let ::core::option::Option::Some(fv__) = f__.v.get("withdraw_at") else { d__.has_withdraw_at = false; f__.pc = 7; continue; }; d__.has_withdraw_at = true; d__.withdraw_at = sdk__::convert::out_u32(fv__)?; f__.pc = 7; }
        7 => { let fv__ = f__.v.get("zk_id").ok_or_else(|| ::std::string::String::from("missing field"))?; f__.pc = 8; return ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_blockchain_Key_t, fv__, (&raw mut d__.zk_id).cast(), f__.depth + 1))); }
        _ => return ::core::result::Result::Ok(::core::option::Option::None),
    } }
}

#[rustfmt::skip]
unsafe fn c_in_logos_blockchain_Blend_info_response_AR_Unavailable_t(f__: &mut sdk__::convert::InFrame, mut inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_blockchain_Blend_info_response_AR_Unavailable_t>() };
    loop { match f__.pc {
        0 => { f__.entries.push((sdk__::cbor::Value::text("code"), unsafe { sdk__::arena::in_text(s__.code)? })); f__.pc = 1; }
        1 => { f__.entries.push((sdk__::cbor::Value::text("reason"), unsafe { sdk__::arena::in_text(s__.reason)? })); f__.pc = 2; }
        2 => { f__.entries.push((sdk__::cbor::Value::text("status"), unsafe { sdk__::arena::in_text(s__.status)? })); f__.pc = 3; }
        _ => return ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::Map(::core::mem::take(&mut f__.entries)))),
    } }
}

#[rustfmt::skip]
unsafe fn c_out_logos_blockchain_Blend_info_response_AR_Unavailable_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_blockchain_Blend_info_response_AR_Unavailable_t>() };
    loop { match f__.pc {
        0 => { let fv__ = f__.v.get("code").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.code = sdk__::convert::out_text(a__, fv__)?; f__.pc = 1; }
        1 => { let fv__ = f__.v.get("reason").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.reason = sdk__::convert::out_text(a__, fv__)?; f__.pc = 2; }
        2 => { let fv__ = f__.v.get("status").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.status = sdk__::convert::out_text(a__, fv__)?; f__.pc = 3; }
        _ => return ::core::result::Result::Ok(::core::option::Option::None),
    } }
}

#[rustfmt::skip]
unsafe fn c_in_logos_blockchain_Blend_join_as_core_node_response_AR_Declared_t(f__: &mut sdk__::convert::InFrame, mut inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_blockchain_Blend_join_as_core_node_response_AR_Declared_t>() };
    loop { match f__.pc {
        0 => { f__.pc = 1; return ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_blockchain_Hash_t, (&raw const s__.declaration_id).cast(), f__.depth + 1))); }
        1 => { f__.entries.push((sdk__::cbor::Value::text("declaration_id"), inc__.take().unwrap())); f__.pc = 2; }
        2 => { f__.entries.push((sdk__::cbor::Value::text("status"), unsafe { sdk__::arena::in_text(s__.status)? })); f__.pc = 3; }
        _ => return ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::Map(::core::mem::take(&mut f__.entries)))),
    } }
}

#[rustfmt::skip]
unsafe fn c_out_logos_blockchain_Blend_join_as_core_node_response_AR_Declared_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_blockchain_Blend_join_as_core_node_response_AR_Declared_t>() };
    loop { match f__.pc {
        0 => { let fv__ = f__.v.get("declaration_id").ok_or_else(|| ::std::string::String::from("missing field"))?; f__.pc = 1; return ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_blockchain_Hash_t, fv__, (&raw mut d__.declaration_id).cast(), f__.depth + 1))); }
        1 => { let fv__ = f__.v.get("status").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.status = sdk__::convert::out_text(a__, fv__)?; f__.pc = 2; }
        _ => return ::core::result::Result::Ok(::core::option::Option::None),
    } }
}

#[rustfmt::skip]
unsafe fn c_in_logos_blockchain_Blend_join_as_core_node_response_AR_Unavailable_t(f__: &mut sdk__::convert::InFrame, mut inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_blockchain_Blend_join_as_core_node_response_AR_Unavailable_t>() };
    loop { match f__.pc {
        0 => { f__.entries.push((sdk__::cbor::Value::text("code"), unsafe { sdk__::arena::in_text(s__.code)? })); f__.pc = 1; }
        1 => { f__.entries.push((sdk__::cbor::Value::text("reason"), unsafe { sdk__::arena::in_text(s__.reason)? })); f__.pc = 2; }
        2 => { f__.entries.push((sdk__::cbor::Value::text("status"), unsafe { sdk__::arena::in_text(s__.status)? })); f__.pc = 3; }
        _ => return ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::Map(::core::mem::take(&mut f__.entries)))),
    } }
}

#[rustfmt::skip]
unsafe fn c_out_logos_blockchain_Blend_join_as_core_node_response_AR_Unavailable_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_blockchain_Blend_join_as_core_node_response_AR_Unavailable_t>() };
    loop { match f__.pc {
        0 => { let fv__ = f__.v.get("code").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.code = sdk__::convert::out_text(a__, fv__)?; f__.pc = 1; }
        1 => { let fv__ = f__.v.get("reason").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.reason = sdk__::convert::out_text(a__, fv__)?; f__.pc = 2; }
        2 => { let fv__ = f__.v.get("status").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.status = sdk__::convert::out_text(a__, fv__)?; f__.pc = 3; }
        _ => return ::core::result::Result::Ok(::core::option::Option::None),
    } }
}

#[rustfmt::skip]
unsafe fn c_in_logos_blockchain_Blend_participation_t(f__: &mut sdk__::convert::InFrame, mut inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_blockchain_Blend_participation_t>() };
    loop { match f__.pc {
        0 => { f__.pc = 1; return ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_blockchain_Hash_t, (&raw const s__.declaration_id).cast(), f__.depth + 1))); }
        1 => { f__.entries.push((sdk__::cbor::Value::text("declaration_id"), inc__.take().unwrap())); f__.pc = 2; }
        2 => { let n__ = sdk__::arena::counted(s__.locators, s__.locators_count)?; let mut out__ = sdk__::convert::PartialArray::new(n__); for i__ in 0..n__ { let el__ = unsafe { *s__.locators.add(i__) }; out__.push(unsafe { sdk__::arena::in_text(el__)? }); } f__.entries.push((sdk__::cbor::Value::text("locators"), out__.finish())); f__.pc = 3; }
        3 => { f__.pc = 4; return ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_blockchain_Key_t, (&raw const s__.provider_id).cast(), f__.depth + 1))); }
        4 => { f__.entries.push((sdk__::cbor::Value::text("provider_id"), inc__.take().unwrap())); f__.pc = 5; }
        5 => { f__.entries.push((sdk__::cbor::Value::text("service_type"), unsafe { sdk__::arena::in_text(s__.service_type)? })); f__.pc = 6; }
        6 => { f__.pc = 7; return ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_blockchain_Key_t, (&raw const s__.zk_id).cast(), f__.depth + 1))); }
        7 => { f__.entries.push((sdk__::cbor::Value::text("zk_id"), inc__.take().unwrap())); f__.pc = 8; }
        _ => return ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::Map(::core::mem::take(&mut f__.entries)))),
    } }
}

#[rustfmt::skip]
unsafe fn c_out_logos_blockchain_Blend_participation_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_blockchain_Blend_participation_t>() };
    loop { match f__.pc {
        0 => { let fv__ = f__.v.get("declaration_id").ok_or_else(|| ::std::string::String::from("missing field"))?; f__.pc = 1; return ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_blockchain_Hash_t, fv__, (&raw mut d__.declaration_id).cast(), f__.depth + 1))); }
        1 => { let fv__ = f__.v.get("locators").ok_or_else(|| ::std::string::String::from("missing field"))?; let xs__ = fv__.as_array().ok_or_else(|| ::std::string::String::from("expected list"))?; let buf__ = a__.list::<t__::C::logos_tstr_size_1_512_t>(xs__.len())?; for (i__, x__) in xs__.iter().enumerate() { unsafe { *buf__.add(i__) = sdk__::convert::out_text(a__, x__)?; } } d__.locators = buf__.cast_const(); d__.locators_count = xs__.len(); f__.pc = 2; }
        2 => { let fv__ = f__.v.get("provider_id").ok_or_else(|| ::std::string::String::from("missing field"))?; f__.pc = 3; return ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_blockchain_Key_t, fv__, (&raw mut d__.provider_id).cast(), f__.depth + 1))); }
        3 => { let fv__ = f__.v.get("service_type").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.service_type = sdk__::convert::out_text(a__, fv__)?; f__.pc = 4; }
        4 => { let fv__ = f__.v.get("zk_id").ok_or_else(|| ::std::string::String::from("missing field"))?; f__.pc = 5; return ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_blockchain_Key_t, fv__, (&raw mut d__.zk_id).cast(), f__.depth + 1))); }
        _ => return ::core::result::Result::Ok(::core::option::Option::None),
    } }
}

#[rustfmt::skip]
unsafe fn c_in_logos_blockchain_Blend_peer_t(f__: &mut sdk__::convert::InFrame, mut inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_blockchain_Blend_peer_t>() };
    loop { match f__.pc {
        0 => { f__.entries.push((sdk__::cbor::Value::text("healthy"), sdk__::cbor::Value::Bool(s__.healthy))); f__.pc = 1; }
        1 => { f__.entries.push((sdk__::cbor::Value::text("peer_id"), unsafe { sdk__::arena::in_text(s__.peer_id)? })); f__.pc = 2; }
        _ => return ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::Map(::core::mem::take(&mut f__.entries)))),
    } }
}

#[rustfmt::skip]
unsafe fn c_out_logos_blockchain_Blend_peer_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_blockchain_Blend_peer_t>() };
    loop { match f__.pc {
        0 => { let fv__ = f__.v.get("healthy").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.healthy = sdk__::convert::out_bool(fv__)?; f__.pc = 1; }
        1 => { let fv__ = f__.v.get("peer_id").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.peer_id = sdk__::convert::out_text(a__, fv__)?; f__.pc = 2; }
        _ => return ::core::result::Result::Ok(::core::option::Option::None),
    } }
}

#[rustfmt::skip]
unsafe fn c_in_logos_blockchain_Blend_requirements_response_AR_Unavailable_t(f__: &mut sdk__::convert::InFrame, mut inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_blockchain_Blend_requirements_response_AR_Unavailable_t>() };
    loop { match f__.pc {
        0 => { f__.entries.push((sdk__::cbor::Value::text("code"), unsafe { sdk__::arena::in_text(s__.code)? })); f__.pc = 1; }
        1 => { f__.entries.push((sdk__::cbor::Value::text("reason"), unsafe { sdk__::arena::in_text(s__.reason)? })); f__.pc = 2; }
        2 => { f__.entries.push((sdk__::cbor::Value::text("status"), unsafe { sdk__::arena::in_text(s__.status)? })); f__.pc = 3; }
        _ => return ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::Map(::core::mem::take(&mut f__.entries)))),
    } }
}

#[rustfmt::skip]
unsafe fn c_out_logos_blockchain_Blend_requirements_response_AR_Unavailable_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_blockchain_Blend_requirements_response_AR_Unavailable_t>() };
    loop { match f__.pc {
        0 => { let fv__ = f__.v.get("code").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.code = sdk__::convert::out_text(a__, fv__)?; f__.pc = 1; }
        1 => { let fv__ = f__.v.get("reason").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.reason = sdk__::convert::out_text(a__, fv__)?; f__.pc = 2; }
        2 => { let fv__ = f__.v.get("status").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.status = sdk__::convert::out_text(a__, fv__)?; f__.pc = 3; }
        _ => return ::core::result::Result::Ok(::core::option::Option::None),
    } }
}

#[rustfmt::skip]
unsafe fn c_in_logos_blockchain_Blend_rewards_response_AR_Ok_t(f__: &mut sdk__::convert::InFrame, mut inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_blockchain_Blend_rewards_response_AR_Ok_t>() };
    loop { match f__.pc {
        0 => { if !s__.has_estimate { f__.pc = 2; continue; } f__.pc = 1; return ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_blockchain_Blend_reward_estimate_t, (&raw const s__.estimate).cast(), f__.depth + 1))); }
        1 => { f__.entries.push((sdk__::cbor::Value::text("estimate"), inc__.take().unwrap())); f__.pc = 2; }
        2 => { f__.entries.push((sdk__::cbor::Value::text("status"), unsafe { sdk__::arena::in_text(s__.status)? })); f__.pc = 3; }
        3 => { f__.pc = 4; return ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_blockchain_Key_t, (&raw const s__.zk_id).cast(), f__.depth + 1))); }
        4 => { f__.entries.push((sdk__::cbor::Value::text("zk_id"), inc__.take().unwrap())); f__.pc = 5; }
        _ => return ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::Map(::core::mem::take(&mut f__.entries)))),
    } }
}

#[rustfmt::skip]
unsafe fn c_out_logos_blockchain_Blend_rewards_response_AR_Ok_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_blockchain_Blend_rewards_response_AR_Ok_t>() };
    loop { match f__.pc {
        0 => { let ::core::option::Option::Some(fv__) = f__.v.get("estimate") else { d__.has_estimate = false; f__.pc = 1; continue; }; d__.has_estimate = true; f__.pc = 1; return ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_blockchain_Blend_reward_estimate_t, fv__, (&raw mut d__.estimate).cast(), f__.depth + 1))); }
        1 => { let fv__ = f__.v.get("status").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.status = sdk__::convert::out_text(a__, fv__)?; f__.pc = 2; }
        2 => { let fv__ = f__.v.get("zk_id").ok_or_else(|| ::std::string::String::from("missing field"))?; f__.pc = 3; return ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_blockchain_Key_t, fv__, (&raw mut d__.zk_id).cast(), f__.depth + 1))); }
        _ => return ::core::result::Result::Ok(::core::option::Option::None),
    } }
}

#[rustfmt::skip]
unsafe fn c_in_logos_blockchain_Blend_rewards_response_AR_Unavailable_t(f__: &mut sdk__::convert::InFrame, mut inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_blockchain_Blend_rewards_response_AR_Unavailable_t>() };
    loop { match f__.pc {
        0 => { f__.entries.push((sdk__::cbor::Value::text("code"), unsafe { sdk__::arena::in_text(s__.code)? })); f__.pc = 1; }
        1 => { f__.entries.push((sdk__::cbor::Value::text("reason"), unsafe { sdk__::arena::in_text(s__.reason)? })); f__.pc = 2; }
        2 => { f__.entries.push((sdk__::cbor::Value::text("status"), unsafe { sdk__::arena::in_text(s__.status)? })); f__.pc = 3; }
        _ => return ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::Map(::core::mem::take(&mut f__.entries)))),
    } }
}

#[rustfmt::skip]
unsafe fn c_out_logos_blockchain_Blend_rewards_response_AR_Unavailable_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_blockchain_Blend_rewards_response_AR_Unavailable_t>() };
    loop { match f__.pc {
        0 => { let fv__ = f__.v.get("code").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.code = sdk__::convert::out_text(a__, fv__)?; f__.pc = 1; }
        1 => { let fv__ = f__.v.get("reason").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.reason = sdk__::convert::out_text(a__, fv__)?; f__.pc = 2; }
        2 => { let fv__ = f__.v.get("status").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.status = sdk__::convert::out_text(a__, fv__)?; f__.pc = 3; }
        _ => return ::core::result::Result::Ok(::core::option::Option::None),
    } }
}

#[rustfmt::skip]
unsafe fn c_in_logos_blockchain_Blend_status_response_AR_Unavailable_t(f__: &mut sdk__::convert::InFrame, mut inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_blockchain_Blend_status_response_AR_Unavailable_t>() };
    loop { match f__.pc {
        0 => { f__.entries.push((sdk__::cbor::Value::text("code"), unsafe { sdk__::arena::in_text(s__.code)? })); f__.pc = 1; }
        1 => { f__.entries.push((sdk__::cbor::Value::text("reason"), unsafe { sdk__::arena::in_text(s__.reason)? })); f__.pc = 2; }
        2 => { f__.entries.push((sdk__::cbor::Value::text("status"), unsafe { sdk__::arena::in_text(s__.status)? })); f__.pc = 3; }
        _ => return ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::Map(::core::mem::take(&mut f__.entries)))),
    } }
}

#[rustfmt::skip]
unsafe fn c_out_logos_blockchain_Blend_status_response_AR_Unavailable_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_blockchain_Blend_status_response_AR_Unavailable_t>() };
    loop { match f__.pc {
        0 => { let fv__ = f__.v.get("code").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.code = sdk__::convert::out_text(a__, fv__)?; f__.pc = 1; }
        1 => { let fv__ = f__.v.get("reason").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.reason = sdk__::convert::out_text(a__, fv__)?; f__.pc = 2; }
        2 => { let fv__ = f__.v.get("status").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.status = sdk__::convert::out_text(a__, fv__)?; f__.pc = 3; }
        _ => return ::core::result::Result::Ok(::core::option::Option::None),
    } }
}

#[rustfmt::skip]
unsafe fn c_in_logos_blockchain_Blend_withdraw_response_AR_Unavailable_t(f__: &mut sdk__::convert::InFrame, mut inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_blockchain_Blend_withdraw_response_AR_Unavailable_t>() };
    loop { match f__.pc {
        0 => { f__.entries.push((sdk__::cbor::Value::text("code"), unsafe { sdk__::arena::in_text(s__.code)? })); f__.pc = 1; }
        1 => { f__.entries.push((sdk__::cbor::Value::text("reason"), unsafe { sdk__::arena::in_text(s__.reason)? })); f__.pc = 2; }
        2 => { f__.entries.push((sdk__::cbor::Value::text("status"), unsafe { sdk__::arena::in_text(s__.status)? })); f__.pc = 3; }
        _ => return ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::Map(::core::mem::take(&mut f__.entries)))),
    } }
}

#[rustfmt::skip]
unsafe fn c_out_logos_blockchain_Blend_withdraw_response_AR_Unavailable_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_blockchain_Blend_withdraw_response_AR_Unavailable_t>() };
    loop { match f__.pc {
        0 => { let fv__ = f__.v.get("code").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.code = sdk__::convert::out_text(a__, fv__)?; f__.pc = 1; }
        1 => { let fv__ = f__.v.get("reason").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.reason = sdk__::convert::out_text(a__, fv__)?; f__.pc = 2; }
        2 => { let fv__ = f__.v.get("status").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.status = sdk__::convert::out_text(a__, fv__)?; f__.pc = 3; }
        _ => return ::core::result::Result::Ok(::core::option::Option::None),
    } }
}

#[rustfmt::skip]
unsafe fn c_in_logos_blockchain_Blend_withdraw_response_AR_Withdrawn_t(f__: &mut sdk__::convert::InFrame, mut inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_blockchain_Blend_withdraw_response_AR_Withdrawn_t>() };
    loop { match f__.pc {
        0 => { f__.entries.push((sdk__::cbor::Value::text("status"), unsafe { sdk__::arena::in_text(s__.status)? })); f__.pc = 1; }
        1 => { f__.pc = 2; return ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_blockchain_Hash_t, (&raw const s__.tx_hash).cast(), f__.depth + 1))); }
        2 => { f__.entries.push((sdk__::cbor::Value::text("tx_hash"), inc__.take().unwrap())); f__.pc = 3; }
        3 => { f__.entries.push((sdk__::cbor::Value::text("unlocks_at_epoch"), sdk__::cbor::Value::Uint(u64::from(s__.unlocks_at_epoch)))); f__.pc = 4; }
        _ => return ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::Map(::core::mem::take(&mut f__.entries)))),
    } }
}

#[rustfmt::skip]
unsafe fn c_out_logos_blockchain_Blend_withdraw_response_AR_Withdrawn_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_blockchain_Blend_withdraw_response_AR_Withdrawn_t>() };
    loop { match f__.pc {
        0 => { let fv__ = f__.v.get("status").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.status = sdk__::convert::out_text(a__, fv__)?; f__.pc = 1; }
        1 => { let fv__ = f__.v.get("tx_hash").ok_or_else(|| ::std::string::String::from("missing field"))?; f__.pc = 2; return ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_blockchain_Hash_t, fv__, (&raw mut d__.tx_hash).cast(), f__.depth + 1))); }
        2 => { let fv__ = f__.v.get("unlocks_at_epoch").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.unlocks_at_epoch = sdk__::convert::out_u32(fv__)?; f__.pc = 3; }
        _ => return ::core::result::Result::Ok(::core::option::Option::None),
    } }
}

#[rustfmt::skip]
unsafe fn c_in_logos_blockchain_Block_events_response_AR_Unavailable_t(f__: &mut sdk__::convert::InFrame, mut inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_blockchain_Block_events_response_AR_Unavailable_t>() };
    loop { match f__.pc {
        0 => { f__.entries.push((sdk__::cbor::Value::text("code"), unsafe { sdk__::arena::in_text(s__.code)? })); f__.pc = 1; }
        1 => { f__.entries.push((sdk__::cbor::Value::text("reason"), unsafe { sdk__::arena::in_text(s__.reason)? })); f__.pc = 2; }
        2 => { f__.entries.push((sdk__::cbor::Value::text("status"), unsafe { sdk__::arena::in_text(s__.status)? })); f__.pc = 3; }
        _ => return ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::Map(::core::mem::take(&mut f__.entries)))),
    } }
}

#[rustfmt::skip]
unsafe fn c_out_logos_blockchain_Block_events_response_AR_Unavailable_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_blockchain_Block_events_response_AR_Unavailable_t>() };
    loop { match f__.pc {
        0 => { let fv__ = f__.v.get("code").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.code = sdk__::convert::out_text(a__, fv__)?; f__.pc = 1; }
        1 => { let fv__ = f__.v.get("reason").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.reason = sdk__::convert::out_text(a__, fv__)?; f__.pc = 2; }
        2 => { let fv__ = f__.v.get("status").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.status = sdk__::convert::out_text(a__, fv__)?; f__.pc = 3; }
        _ => return ::core::result::Result::Ok(::core::option::Option::None),
    } }
}

#[rustfmt::skip]
unsafe fn c_in_logos_blockchain_Block_response_AR_Unavailable_t(f__: &mut sdk__::convert::InFrame, mut inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_blockchain_Block_response_AR_Unavailable_t>() };
    loop { match f__.pc {
        0 => { f__.entries.push((sdk__::cbor::Value::text("code"), unsafe { sdk__::arena::in_text(s__.code)? })); f__.pc = 1; }
        1 => { f__.entries.push((sdk__::cbor::Value::text("reason"), unsafe { sdk__::arena::in_text(s__.reason)? })); f__.pc = 2; }
        2 => { f__.entries.push((sdk__::cbor::Value::text("status"), unsafe { sdk__::arena::in_text(s__.status)? })); f__.pc = 3; }
        _ => return ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::Map(::core::mem::take(&mut f__.entries)))),
    } }
}

#[rustfmt::skip]
unsafe fn c_out_logos_blockchain_Block_response_AR_Unavailable_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_blockchain_Block_response_AR_Unavailable_t>() };
    loop { match f__.pc {
        0 => { let fv__ = f__.v.get("code").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.code = sdk__::convert::out_text(a__, fv__)?; f__.pc = 1; }
        1 => { let fv__ = f__.v.get("reason").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.reason = sdk__::convert::out_text(a__, fv__)?; f__.pc = 2; }
        2 => { let fv__ = f__.v.get("status").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.status = sdk__::convert::out_text(a__, fv__)?; f__.pc = 3; }
        _ => return ::core::result::Result::Ok(::core::option::Option::None),
    } }
}

#[rustfmt::skip]
unsafe fn c_in_logos_blockchain_Blocks_response_AR_Unavailable_t(f__: &mut sdk__::convert::InFrame, mut inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_blockchain_Blocks_response_AR_Unavailable_t>() };
    loop { match f__.pc {
        0 => { f__.entries.push((sdk__::cbor::Value::text("code"), unsafe { sdk__::arena::in_text(s__.code)? })); f__.pc = 1; }
        1 => { f__.entries.push((sdk__::cbor::Value::text("reason"), unsafe { sdk__::arena::in_text(s__.reason)? })); f__.pc = 2; }
        2 => { f__.entries.push((sdk__::cbor::Value::text("status"), unsafe { sdk__::arena::in_text(s__.status)? })); f__.pc = 3; }
        _ => return ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::Map(::core::mem::take(&mut f__.entries)))),
    } }
}

#[rustfmt::skip]
unsafe fn c_out_logos_blockchain_Blocks_response_AR_Unavailable_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_blockchain_Blocks_response_AR_Unavailable_t>() };
    loop { match f__.pc {
        0 => { let fv__ = f__.v.get("code").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.code = sdk__::convert::out_text(a__, fv__)?; f__.pc = 1; }
        1 => { let fv__ = f__.v.get("reason").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.reason = sdk__::convert::out_text(a__, fv__)?; f__.pc = 2; }
        2 => { let fv__ = f__.v.get("status").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.status = sdk__::convert::out_text(a__, fv__)?; f__.pc = 3; }
        _ => return ::core::result::Result::Ok(::core::option::Option::None),
    } }
}

#[rustfmt::skip]
unsafe fn c_in_logos_blockchain_Chain_progress_event_t(f__: &mut sdk__::convert::InFrame, mut inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_blockchain_Chain_progress_event_t>() };
    loop { match f__.pc {
        0 => { f__.pc = 1; return ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_blockchain_Header_id_t, (&raw const s__.header_id).cast(), f__.depth + 1))); }
        1 => { f__.entries.push((sdk__::cbor::Value::text("header_id"), inc__.take().unwrap())); f__.pc = 2; }
        2 => { f__.pc = 3; return ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_blockchain_Header_id_t, (&raw const s__.lib).cast(), f__.depth + 1))); }
        3 => { f__.entries.push((sdk__::cbor::Value::text("lib"), inc__.take().unwrap())); f__.pc = 4; }
        4 => { f__.entries.push((sdk__::cbor::Value::text("lib_slot"), sdk__::cbor::Value::Uint(s__.lib_slot))); f__.pc = 5; }
        5 => { f__.pc = 6; return ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_blockchain_Header_id_t, (&raw const s__.parent_id).cast(), f__.depth + 1))); }
        6 => { f__.entries.push((sdk__::cbor::Value::text("parent_id"), inc__.take().unwrap())); f__.pc = 7; }
        7 => { f__.entries.push((sdk__::cbor::Value::text("slot"), sdk__::cbor::Value::Uint(s__.slot))); f__.pc = 8; }
        8 => { f__.pc = 9; return ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_blockchain_Header_id_t, (&raw const s__.tip).cast(), f__.depth + 1))); }
        9 => { f__.entries.push((sdk__::cbor::Value::text("tip"), inc__.take().unwrap())); f__.pc = 10; }
        10 => { f__.entries.push((sdk__::cbor::Value::text("tip_slot"), sdk__::cbor::Value::Uint(s__.tip_slot))); f__.pc = 11; }
        11 => { f__.entries.push((sdk__::cbor::Value::text("transactions"), sdk__::cbor::Value::Uint(u64::from(s__.transactions)))); f__.pc = 12; }
        _ => return ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::Map(::core::mem::take(&mut f__.entries)))),
    } }
}

#[rustfmt::skip]
unsafe fn c_out_logos_blockchain_Chain_progress_event_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_blockchain_Chain_progress_event_t>() };
    loop { match f__.pc {
        0 => { let fv__ = f__.v.get("header_id").ok_or_else(|| ::std::string::String::from("missing field"))?; f__.pc = 1; return ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_blockchain_Header_id_t, fv__, (&raw mut d__.header_id).cast(), f__.depth + 1))); }
        1 => { let fv__ = f__.v.get("lib").ok_or_else(|| ::std::string::String::from("missing field"))?; f__.pc = 2; return ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_blockchain_Header_id_t, fv__, (&raw mut d__.lib).cast(), f__.depth + 1))); }
        2 => { let fv__ = f__.v.get("lib_slot").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.lib_slot = sdk__::convert::out_u64(fv__)?; f__.pc = 3; }
        3 => { let fv__ = f__.v.get("parent_id").ok_or_else(|| ::std::string::String::from("missing field"))?; f__.pc = 4; return ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_blockchain_Header_id_t, fv__, (&raw mut d__.parent_id).cast(), f__.depth + 1))); }
        4 => { let fv__ = f__.v.get("slot").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.slot = sdk__::convert::out_u64(fv__)?; f__.pc = 5; }
        5 => { let fv__ = f__.v.get("tip").ok_or_else(|| ::std::string::String::from("missing field"))?; f__.pc = 6; return ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_blockchain_Header_id_t, fv__, (&raw mut d__.tip).cast(), f__.depth + 1))); }
        6 => { let fv__ = f__.v.get("tip_slot").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.tip_slot = sdk__::convert::out_u64(fv__)?; f__.pc = 7; }
        7 => { let fv__ = f__.v.get("transactions").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.transactions = sdk__::convert::out_u32(fv__)?; f__.pc = 8; }
        _ => return ::core::result::Result::Ok(::core::option::Option::None),
    } }
}

#[rustfmt::skip]
unsafe fn c_in_logos_blockchain_Channel_config_op_t(f__: &mut sdk__::convert::InFrame, mut inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_blockchain_Channel_config_op_t>() };
    loop { match f__.pc {
        0 => { f__.pc = 1; return ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_blockchain_Hash_t, (&raw const s__.channel_id).cast(), f__.depth + 1))); }
        1 => { f__.entries.push((sdk__::cbor::Value::text("channel_id"), inc__.take().unwrap())); f__.pc = 2; }
        2 => { f__.entries.push((sdk__::cbor::Value::text("configuration_threshold"), sdk__::cbor::Value::Uint(u64::from(s__.configuration_threshold)))); f__.pc = 3; }
        3 => { let n__ = sdk__::arena::counted(s__.keys, s__.keys_count)?; if n__ == 0 { f__.entries.push((sdk__::cbor::Value::text("keys"), sdk__::cbor::Value::Array(::std::vec::Vec::new()))); f__.pc = 5; } else { f__.list = ::std::vec::Vec::with_capacity(n__); f__.i = 1; f__.pc = 4; return ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_blockchain_Key_t, s__.keys.cast(), f__.depth + 2))); } }
        4 => { if let ::core::option::Option::Some(v__) = inc__.take() { f__.list.push(v__); } if f__.i < s__.keys_count { let idx__ = f__.i; f__.i += 1; return ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_blockchain_Key_t, unsafe { s__.keys.add(idx__) }.cast(), f__.depth + 2))); } f__.entries.push((sdk__::cbor::Value::text("keys"), sdk__::cbor::Value::Array(::core::mem::take(&mut f__.list)))); f__.pc = 5; }
        5 => { f__.entries.push((sdk__::cbor::Value::text("kind"), unsafe { sdk__::arena::in_text(s__.kind)? })); f__.pc = 6; }
        6 => { f__.pc = 7; return ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_blockchain_Hash_t, (&raw const s__.parent).cast(), f__.depth + 1))); }
        7 => { f__.entries.push((sdk__::cbor::Value::text("parent"), inc__.take().unwrap())); f__.pc = 8; }
        8 => { f__.entries.push((sdk__::cbor::Value::text("posting_timeframe"), sdk__::cbor::Value::Uint(u64::from(s__.posting_timeframe)))); f__.pc = 9; }
        9 => { f__.entries.push((sdk__::cbor::Value::text("posting_timeout"), sdk__::cbor::Value::Uint(u64::from(s__.posting_timeout)))); f__.pc = 10; }
        10 => { f__.entries.push((sdk__::cbor::Value::text("transfer_threshold"), sdk__::cbor::Value::Uint(u64::from(s__.transfer_threshold)))); f__.pc = 11; }
        _ => return ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::Map(::core::mem::take(&mut f__.entries)))),
    } }
}

#[rustfmt::skip]
unsafe fn c_out_logos_blockchain_Channel_config_op_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_blockchain_Channel_config_op_t>() };
    loop { match f__.pc {
        0 => { let fv__ = f__.v.get("channel_id").ok_or_else(|| ::std::string::String::from("missing field"))?; f__.pc = 1; return ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_blockchain_Hash_t, fv__, (&raw mut d__.channel_id).cast(), f__.depth + 1))); }
        1 => { let fv__ = f__.v.get("configuration_threshold").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.configuration_threshold = sdk__::convert::out_u16(fv__)?; f__.pc = 2; }
        2 => { let fv__ = f__.v.get("keys").ok_or_else(|| ::std::string::String::from("missing field"))?; let xs__ = fv__.as_array().ok_or_else(|| ::std::string::String::from("expected list"))?; let buf__ = a__.list::<t__::C::logos_blockchain_Key_t>(xs__.len())?; d__.keys = buf__.cast_const(); d__.keys_count = xs__.len(); if xs__.is_empty() { f__.pc = 4; } else { f__.list_dst = buf__.cast(); f__.i = 1; f__.pc = 3; return ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_blockchain_Key_t, &xs__[0], buf__.cast(), f__.depth + 2))); } }
        3 => { let xs__ = f__.v.get("keys").and_then(sdk__::cbor::Value::as_array).ok_or_else(|| ::std::string::String::from("expected list"))?; if f__.i < xs__.len() { let idx__ = f__.i; f__.i += 1; let dst__ = unsafe { f__.list_dst.cast::<t__::C::logos_blockchain_Key_t>().add(idx__) }; return ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_blockchain_Key_t, &xs__[idx__], dst__.cast(), f__.depth + 2))); } f__.pc = 4; }
        4 => { let fv__ = f__.v.get("kind").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.kind = sdk__::convert::out_text(a__, fv__)?; f__.pc = 5; }
        5 => { let fv__ = f__.v.get("parent").ok_or_else(|| ::std::string::String::from("missing field"))?; f__.pc = 6; return ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_blockchain_Hash_t, fv__, (&raw mut d__.parent).cast(), f__.depth + 1))); }
        6 => { let fv__ = f__.v.get("posting_timeframe").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.posting_timeframe = sdk__::convert::out_u32(fv__)?; f__.pc = 7; }
        7 => { let fv__ = f__.v.get("posting_timeout").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.posting_timeout = sdk__::convert::out_u32(fv__)?; f__.pc = 8; }
        8 => { let fv__ = f__.v.get("transfer_threshold").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.transfer_threshold = sdk__::convert::out_u16(fv__)?; f__.pc = 9; }
        _ => return ::core::result::Result::Ok(::core::option::Option::None),
    } }
}

#[rustfmt::skip]
unsafe fn c_in_logos_blockchain_Channel_deposit_op_t(f__: &mut sdk__::convert::InFrame, mut inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_blockchain_Channel_deposit_op_t>() };
    loop { match f__.pc {
        0 => { f__.pc = 1; return ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_blockchain_Hash_t, (&raw const s__.channel_id).cast(), f__.depth + 1))); }
        1 => { f__.entries.push((sdk__::cbor::Value::text("channel_id"), inc__.take().unwrap())); f__.pc = 2; }
        2 => { let n__ = sdk__::arena::counted(s__.inputs, s__.inputs_count)?; if n__ == 0 { f__.entries.push((sdk__::cbor::Value::text("inputs"), sdk__::cbor::Value::Array(::std::vec::Vec::new()))); f__.pc = 4; } else { f__.list = ::std::vec::Vec::with_capacity(n__); f__.i = 1; f__.pc = 3; return ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_blockchain_Note_id_t, s__.inputs.cast(), f__.depth + 2))); } }
        3 => { if let ::core::option::Option::Some(v__) = inc__.take() { f__.list.push(v__); } if f__.i < s__.inputs_count { let idx__ = f__.i; f__.i += 1; return ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_blockchain_Note_id_t, unsafe { s__.inputs.add(idx__) }.cast(), f__.depth + 2))); } f__.entries.push((sdk__::cbor::Value::text("inputs"), sdk__::cbor::Value::Array(::core::mem::take(&mut f__.list)))); f__.pc = 4; }
        4 => { f__.entries.push((sdk__::cbor::Value::text("kind"), unsafe { sdk__::arena::in_text(s__.kind)? })); f__.pc = 5; }
        5 => { let v__ = unsafe { sdk__::arena::in_bytes(s__.metadata, s__.metadata_len)? }; f__.entries.push((sdk__::cbor::Value::text("metadata"), v__)); f__.pc = 6; }
        _ => return ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::Map(::core::mem::take(&mut f__.entries)))),
    } }
}

#[rustfmt::skip]
unsafe fn c_out_logos_blockchain_Channel_deposit_op_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_blockchain_Channel_deposit_op_t>() };
    loop { match f__.pc {
        0 => { let fv__ = f__.v.get("channel_id").ok_or_else(|| ::std::string::String::from("missing field"))?; f__.pc = 1; return ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_blockchain_Hash_t, fv__, (&raw mut d__.channel_id).cast(), f__.depth + 1))); }
        1 => { let fv__ = f__.v.get("inputs").ok_or_else(|| ::std::string::String::from("missing field"))?; let xs__ = fv__.as_array().ok_or_else(|| ::std::string::String::from("expected list"))?; let buf__ = a__.list::<t__::C::logos_blockchain_Note_id_t>(xs__.len())?; d__.inputs = buf__.cast_const(); d__.inputs_count = xs__.len(); if xs__.is_empty() { f__.pc = 3; } else { f__.list_dst = buf__.cast(); f__.i = 1; f__.pc = 2; return ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_blockchain_Note_id_t, &xs__[0], buf__.cast(), f__.depth + 2))); } }
        2 => { let xs__ = f__.v.get("inputs").and_then(sdk__::cbor::Value::as_array).ok_or_else(|| ::std::string::String::from("expected list"))?; if f__.i < xs__.len() { let idx__ = f__.i; f__.i += 1; let dst__ = unsafe { f__.list_dst.cast::<t__::C::logos_blockchain_Note_id_t>().add(idx__) }; return ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_blockchain_Note_id_t, &xs__[idx__], dst__.cast(), f__.depth + 2))); } f__.pc = 3; }
        3 => { let fv__ = f__.v.get("kind").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.kind = sdk__::convert::out_text(a__, fv__)?; f__.pc = 4; }
        4 => { let fv__ = f__.v.get("metadata").ok_or_else(|| ::std::string::String::from("missing field"))?; let (p__, n__) = sdk__::convert::out_bytes(a__, fv__)?; d__.metadata = p__; d__.metadata_len = n__; f__.pc = 5; }
        _ => return ::core::result::Result::Ok(::core::option::Option::None),
    } }
}

#[rustfmt::skip]
unsafe fn c_in_logos_blockchain_Channel_deposit_response_AR_Submitted_t(f__: &mut sdk__::convert::InFrame, mut inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_blockchain_Channel_deposit_response_AR_Submitted_t>() };
    loop { match f__.pc {
        0 => { f__.entries.push((sdk__::cbor::Value::text("status"), unsafe { sdk__::arena::in_text(s__.status)? })); f__.pc = 1; }
        1 => { f__.pc = 2; return ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_blockchain_Hash_t, (&raw const s__.tx_hash).cast(), f__.depth + 1))); }
        2 => { f__.entries.push((sdk__::cbor::Value::text("tx_hash"), inc__.take().unwrap())); f__.pc = 3; }
        _ => return ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::Map(::core::mem::take(&mut f__.entries)))),
    } }
}

#[rustfmt::skip]
unsafe fn c_out_logos_blockchain_Channel_deposit_response_AR_Submitted_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_blockchain_Channel_deposit_response_AR_Submitted_t>() };
    loop { match f__.pc {
        0 => { let fv__ = f__.v.get("status").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.status = sdk__::convert::out_text(a__, fv__)?; f__.pc = 1; }
        1 => { let fv__ = f__.v.get("tx_hash").ok_or_else(|| ::std::string::String::from("missing field"))?; f__.pc = 2; return ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_blockchain_Hash_t, fv__, (&raw mut d__.tx_hash).cast(), f__.depth + 1))); }
        _ => return ::core::result::Result::Ok(::core::option::Option::None),
    } }
}

#[rustfmt::skip]
unsafe fn c_in_logos_blockchain_Channel_deposit_response_AR_Unavailable_t(f__: &mut sdk__::convert::InFrame, mut inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_blockchain_Channel_deposit_response_AR_Unavailable_t>() };
    loop { match f__.pc {
        0 => { f__.entries.push((sdk__::cbor::Value::text("code"), unsafe { sdk__::arena::in_text(s__.code)? })); f__.pc = 1; }
        1 => { f__.entries.push((sdk__::cbor::Value::text("reason"), unsafe { sdk__::arena::in_text(s__.reason)? })); f__.pc = 2; }
        2 => { f__.entries.push((sdk__::cbor::Value::text("status"), unsafe { sdk__::arena::in_text(s__.status)? })); f__.pc = 3; }
        _ => return ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::Map(::core::mem::take(&mut f__.entries)))),
    } }
}

#[rustfmt::skip]
unsafe fn c_out_logos_blockchain_Channel_deposit_response_AR_Unavailable_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_blockchain_Channel_deposit_response_AR_Unavailable_t>() };
    loop { match f__.pc {
        0 => { let fv__ = f__.v.get("code").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.code = sdk__::convert::out_text(a__, fv__)?; f__.pc = 1; }
        1 => { let fv__ = f__.v.get("reason").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.reason = sdk__::convert::out_text(a__, fv__)?; f__.pc = 2; }
        2 => { let fv__ = f__.v.get("status").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.status = sdk__::convert::out_text(a__, fv__)?; f__.pc = 3; }
        _ => return ::core::result::Result::Ok(::core::option::Option::None),
    } }
}

#[rustfmt::skip]
unsafe fn c_in_logos_blockchain_Channel_deposit_with_notes_response_AR_Submitted_t(f__: &mut sdk__::convert::InFrame, mut inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_blockchain_Channel_deposit_with_notes_response_AR_Submitted_t>() };
    loop { match f__.pc {
        0 => { f__.entries.push((sdk__::cbor::Value::text("status"), unsafe { sdk__::arena::in_text(s__.status)? })); f__.pc = 1; }
        1 => { f__.pc = 2; return ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_blockchain_Hash_t, (&raw const s__.tx_hash).cast(), f__.depth + 1))); }
        2 => { f__.entries.push((sdk__::cbor::Value::text("tx_hash"), inc__.take().unwrap())); f__.pc = 3; }
        _ => return ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::Map(::core::mem::take(&mut f__.entries)))),
    } }
}

#[rustfmt::skip]
unsafe fn c_out_logos_blockchain_Channel_deposit_with_notes_response_AR_Submitted_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_blockchain_Channel_deposit_with_notes_response_AR_Submitted_t>() };
    loop { match f__.pc {
        0 => { let fv__ = f__.v.get("status").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.status = sdk__::convert::out_text(a__, fv__)?; f__.pc = 1; }
        1 => { let fv__ = f__.v.get("tx_hash").ok_or_else(|| ::std::string::String::from("missing field"))?; f__.pc = 2; return ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_blockchain_Hash_t, fv__, (&raw mut d__.tx_hash).cast(), f__.depth + 1))); }
        _ => return ::core::result::Result::Ok(::core::option::Option::None),
    } }
}

#[rustfmt::skip]
unsafe fn c_in_logos_blockchain_Channel_deposit_with_notes_response_AR_Unavailable_t(f__: &mut sdk__::convert::InFrame, mut inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_blockchain_Channel_deposit_with_notes_response_AR_Unavailable_t>() };
    loop { match f__.pc {
        0 => { f__.entries.push((sdk__::cbor::Value::text("code"), unsafe { sdk__::arena::in_text(s__.code)? })); f__.pc = 1; }
        1 => { f__.entries.push((sdk__::cbor::Value::text("reason"), unsafe { sdk__::arena::in_text(s__.reason)? })); f__.pc = 2; }
        2 => { f__.entries.push((sdk__::cbor::Value::text("status"), unsafe { sdk__::arena::in_text(s__.status)? })); f__.pc = 3; }
        _ => return ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::Map(::core::mem::take(&mut f__.entries)))),
    } }
}

#[rustfmt::skip]
unsafe fn c_out_logos_blockchain_Channel_deposit_with_notes_response_AR_Unavailable_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_blockchain_Channel_deposit_with_notes_response_AR_Unavailable_t>() };
    loop { match f__.pc {
        0 => { let fv__ = f__.v.get("code").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.code = sdk__::convert::out_text(a__, fv__)?; f__.pc = 1; }
        1 => { let fv__ = f__.v.get("reason").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.reason = sdk__::convert::out_text(a__, fv__)?; f__.pc = 2; }
        2 => { let fv__ = f__.v.get("status").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.status = sdk__::convert::out_text(a__, fv__)?; f__.pc = 3; }
        _ => return ::core::result::Result::Ok(::core::option::Option::None),
    } }
}

#[rustfmt::skip]
unsafe fn c_in_logos_blockchain_Channel_inscribe_op_t(f__: &mut sdk__::convert::InFrame, mut inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_blockchain_Channel_inscribe_op_t>() };
    loop { match f__.pc {
        0 => { f__.pc = 1; return ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_blockchain_Hash_t, (&raw const s__.channel_id).cast(), f__.depth + 1))); }
        1 => { f__.entries.push((sdk__::cbor::Value::text("channel_id"), inc__.take().unwrap())); f__.pc = 2; }
        2 => { let v__ = unsafe { sdk__::arena::in_bytes(s__.inscription, s__.inscription_len)? }; f__.entries.push((sdk__::cbor::Value::text("inscription"), v__)); f__.pc = 3; }
        3 => { f__.entries.push((sdk__::cbor::Value::text("kind"), unsafe { sdk__::arena::in_text(s__.kind)? })); f__.pc = 4; }
        4 => { f__.pc = 5; return ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_blockchain_Hash_t, (&raw const s__.parent).cast(), f__.depth + 1))); }
        5 => { f__.entries.push((sdk__::cbor::Value::text("parent"), inc__.take().unwrap())); f__.pc = 6; }
        6 => { f__.pc = 7; return ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_blockchain_Key_t, (&raw const s__.signer).cast(), f__.depth + 1))); }
        7 => { f__.entries.push((sdk__::cbor::Value::text("signer"), inc__.take().unwrap())); f__.pc = 8; }
        _ => return ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::Map(::core::mem::take(&mut f__.entries)))),
    } }
}

#[rustfmt::skip]
unsafe fn c_out_logos_blockchain_Channel_inscribe_op_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_blockchain_Channel_inscribe_op_t>() };
    loop { match f__.pc {
        0 => { let fv__ = f__.v.get("channel_id").ok_or_else(|| ::std::string::String::from("missing field"))?; f__.pc = 1; return ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_blockchain_Hash_t, fv__, (&raw mut d__.channel_id).cast(), f__.depth + 1))); }
        1 => { let fv__ = f__.v.get("inscription").ok_or_else(|| ::std::string::String::from("missing field"))?; let (p__, n__) = sdk__::convert::out_bytes(a__, fv__)?; d__.inscription = p__; d__.inscription_len = n__; f__.pc = 2; }
        2 => { let fv__ = f__.v.get("kind").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.kind = sdk__::convert::out_text(a__, fv__)?; f__.pc = 3; }
        3 => { let fv__ = f__.v.get("parent").ok_or_else(|| ::std::string::String::from("missing field"))?; f__.pc = 4; return ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_blockchain_Hash_t, fv__, (&raw mut d__.parent).cast(), f__.depth + 1))); }
        4 => { let fv__ = f__.v.get("signer").ok_or_else(|| ::std::string::String::from("missing field"))?; f__.pc = 5; return ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_blockchain_Key_t, fv__, (&raw mut d__.signer).cast(), f__.depth + 1))); }
        _ => return ::core::result::Result::Ok(::core::option::Option::None),
    } }
}

#[rustfmt::skip]
unsafe fn c_in_logos_blockchain_Channel_signature_t(f__: &mut sdk__::convert::InFrame, mut inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_blockchain_Channel_signature_t>() };
    loop { match f__.pc {
        0 => { f__.entries.push((sdk__::cbor::Value::text("key_index"), sdk__::cbor::Value::Uint(u64::from(s__.key_index)))); f__.pc = 1; }
        1 => { f__.pc = 2; return ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_blockchain_Signature_t, (&raw const s__.signature).cast(), f__.depth + 1))); }
        2 => { f__.entries.push((sdk__::cbor::Value::text("signature"), inc__.take().unwrap())); f__.pc = 3; }
        _ => return ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::Map(::core::mem::take(&mut f__.entries)))),
    } }
}

#[rustfmt::skip]
unsafe fn c_out_logos_blockchain_Channel_signature_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_blockchain_Channel_signature_t>() };
    loop { match f__.pc {
        0 => { let fv__ = f__.v.get("key_index").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.key_index = sdk__::convert::out_u16(fv__)?; f__.pc = 1; }
        1 => { let fv__ = f__.v.get("signature").ok_or_else(|| ::std::string::String::from("missing field"))?; f__.pc = 2; return ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_blockchain_Signature_t, fv__, (&raw mut d__.signature).cast(), f__.depth + 1))); }
        _ => return ::core::result::Result::Ok(::core::option::Option::None),
    } }
}

#[rustfmt::skip]
unsafe fn c_in_logos_blockchain_Channel_state_response_AR_Ok_t(f__: &mut sdk__::convert::InFrame, mut inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_blockchain_Channel_state_response_AR_Ok_t>() };
    loop { match f__.pc {
        0 => { let n__ = sdk__::arena::counted(s__.accredited_keys, s__.accredited_keys_count)?; if n__ == 0 { f__.entries.push((sdk__::cbor::Value::text("accredited_keys"), sdk__::cbor::Value::Array(::std::vec::Vec::new()))); f__.pc = 2; } else { f__.list = ::std::vec::Vec::with_capacity(n__); f__.i = 1; f__.pc = 1; return ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_blockchain_Key_t, s__.accredited_keys.cast(), f__.depth + 2))); } }
        1 => { if let ::core::option::Option::Some(v__) = inc__.take() { f__.list.push(v__); } if f__.i < s__.accredited_keys_count { let idx__ = f__.i; f__.i += 1; return ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_blockchain_Key_t, unsafe { s__.accredited_keys.add(idx__) }.cast(), f__.depth + 2))); } f__.entries.push((sdk__::cbor::Value::text("accredited_keys"), sdk__::cbor::Value::Array(::core::mem::take(&mut f__.list)))); f__.pc = 2; }
        2 => { f__.pc = 3; return ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_blockchain_Hash_t, (&raw const s__.config_tip_hash).cast(), f__.depth + 1))); }
        3 => { f__.entries.push((sdk__::cbor::Value::text("config_tip_hash"), inc__.take().unwrap())); f__.pc = 4; }
        4 => { f__.entries.push((sdk__::cbor::Value::text("configuration_threshold"), sdk__::cbor::Value::Uint(u64::from(s__.configuration_threshold)))); f__.pc = 5; }
        5 => { f__.entries.push((sdk__::cbor::Value::text("posting_timeframe"), sdk__::cbor::Value::Uint(u64::from(s__.posting_timeframe)))); f__.pc = 6; }
        6 => { f__.entries.push((sdk__::cbor::Value::text("posting_timeout"), sdk__::cbor::Value::Uint(u64::from(s__.posting_timeout)))); f__.pc = 7; }
        7 => { f__.entries.push((sdk__::cbor::Value::text("status"), unsafe { sdk__::arena::in_text(s__.status)? })); f__.pc = 8; }
        8 => { f__.pc = 9; return ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_blockchain_Hash_t, (&raw const s__.tip_message).cast(), f__.depth + 1))); }
        9 => { f__.entries.push((sdk__::cbor::Value::text("tip_message"), inc__.take().unwrap())); f__.pc = 10; }
        10 => { f__.entries.push((sdk__::cbor::Value::text("tip_sequencer"), sdk__::cbor::Value::Uint(u64::from(s__.tip_sequencer)))); f__.pc = 11; }
        11 => { f__.entries.push((sdk__::cbor::Value::text("tip_sequencer_starting_slot"), sdk__::cbor::Value::Uint(s__.tip_sequencer_starting_slot))); f__.pc = 12; }
        12 => { f__.entries.push((sdk__::cbor::Value::text("tip_slot"), sdk__::cbor::Value::Uint(s__.tip_slot))); f__.pc = 13; }
        13 => { f__.entries.push((sdk__::cbor::Value::text("transfer_threshold"), sdk__::cbor::Value::Uint(u64::from(s__.transfer_threshold)))); f__.pc = 14; }
        _ => return ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::Map(::core::mem::take(&mut f__.entries)))),
    } }
}

#[rustfmt::skip]
unsafe fn c_out_logos_blockchain_Channel_state_response_AR_Ok_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_blockchain_Channel_state_response_AR_Ok_t>() };
    loop { match f__.pc {
        0 => { let fv__ = f__.v.get("accredited_keys").ok_or_else(|| ::std::string::String::from("missing field"))?; let xs__ = fv__.as_array().ok_or_else(|| ::std::string::String::from("expected list"))?; let buf__ = a__.list::<t__::C::logos_blockchain_Key_t>(xs__.len())?; d__.accredited_keys = buf__.cast_const(); d__.accredited_keys_count = xs__.len(); if xs__.is_empty() { f__.pc = 2; } else { f__.list_dst = buf__.cast(); f__.i = 1; f__.pc = 1; return ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_blockchain_Key_t, &xs__[0], buf__.cast(), f__.depth + 2))); } }
        1 => { let xs__ = f__.v.get("accredited_keys").and_then(sdk__::cbor::Value::as_array).ok_or_else(|| ::std::string::String::from("expected list"))?; if f__.i < xs__.len() { let idx__ = f__.i; f__.i += 1; let dst__ = unsafe { f__.list_dst.cast::<t__::C::logos_blockchain_Key_t>().add(idx__) }; return ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_blockchain_Key_t, &xs__[idx__], dst__.cast(), f__.depth + 2))); } f__.pc = 2; }
        2 => { let fv__ = f__.v.get("config_tip_hash").ok_or_else(|| ::std::string::String::from("missing field"))?; f__.pc = 3; return ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_blockchain_Hash_t, fv__, (&raw mut d__.config_tip_hash).cast(), f__.depth + 1))); }
        3 => { let fv__ = f__.v.get("configuration_threshold").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.configuration_threshold = sdk__::convert::out_u16(fv__)?; f__.pc = 4; }
        4 => { let fv__ = f__.v.get("posting_timeframe").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.posting_timeframe = sdk__::convert::out_u32(fv__)?; f__.pc = 5; }
        5 => { let fv__ = f__.v.get("posting_timeout").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.posting_timeout = sdk__::convert::out_u32(fv__)?; f__.pc = 6; }
        6 => { let fv__ = f__.v.get("status").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.status = sdk__::convert::out_text(a__, fv__)?; f__.pc = 7; }
        7 => { let fv__ = f__.v.get("tip_message").ok_or_else(|| ::std::string::String::from("missing field"))?; f__.pc = 8; return ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_blockchain_Hash_t, fv__, (&raw mut d__.tip_message).cast(), f__.depth + 1))); }
        8 => { let fv__ = f__.v.get("tip_sequencer").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.tip_sequencer = sdk__::convert::out_u16(fv__)?; f__.pc = 9; }
        9 => { let fv__ = f__.v.get("tip_sequencer_starting_slot").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.tip_sequencer_starting_slot = sdk__::convert::out_u64(fv__)?; f__.pc = 10; }
        10 => { let fv__ = f__.v.get("tip_slot").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.tip_slot = sdk__::convert::out_u64(fv__)?; f__.pc = 11; }
        11 => { let fv__ = f__.v.get("transfer_threshold").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.transfer_threshold = sdk__::convert::out_u16(fv__)?; f__.pc = 12; }
        _ => return ::core::result::Result::Ok(::core::option::Option::None),
    } }
}

#[rustfmt::skip]
unsafe fn c_in_logos_blockchain_Channel_state_response_AR_Unavailable_t(f__: &mut sdk__::convert::InFrame, mut inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_blockchain_Channel_state_response_AR_Unavailable_t>() };
    loop { match f__.pc {
        0 => { f__.entries.push((sdk__::cbor::Value::text("code"), unsafe { sdk__::arena::in_text(s__.code)? })); f__.pc = 1; }
        1 => { f__.entries.push((sdk__::cbor::Value::text("reason"), unsafe { sdk__::arena::in_text(s__.reason)? })); f__.pc = 2; }
        2 => { f__.entries.push((sdk__::cbor::Value::text("status"), unsafe { sdk__::arena::in_text(s__.status)? })); f__.pc = 3; }
        _ => return ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::Map(::core::mem::take(&mut f__.entries)))),
    } }
}

#[rustfmt::skip]
unsafe fn c_out_logos_blockchain_Channel_state_response_AR_Unavailable_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_blockchain_Channel_state_response_AR_Unavailable_t>() };
    loop { match f__.pc {
        0 => { let fv__ = f__.v.get("code").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.code = sdk__::convert::out_text(a__, fv__)?; f__.pc = 1; }
        1 => { let fv__ = f__.v.get("reason").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.reason = sdk__::convert::out_text(a__, fv__)?; f__.pc = 2; }
        2 => { let fv__ = f__.v.get("status").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.status = sdk__::convert::out_text(a__, fv__)?; f__.pc = 3; }
        _ => return ::core::result::Result::Ok(::core::option::Option::None),
    } }
}

#[rustfmt::skip]
unsafe fn c_in_logos_blockchain_Channel_withdraw_op_t(f__: &mut sdk__::convert::InFrame, mut inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_blockchain_Channel_withdraw_op_t>() };
    loop { match f__.pc {
        0 => { f__.pc = 1; return ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_blockchain_Hash_t, (&raw const s__.channel_id).cast(), f__.depth + 1))); }
        1 => { f__.entries.push((sdk__::cbor::Value::text("channel_id"), inc__.take().unwrap())); f__.pc = 2; }
        2 => { let n__ = sdk__::arena::counted(s__.inputs, s__.inputs_count)?; if n__ == 0 { f__.entries.push((sdk__::cbor::Value::text("inputs"), sdk__::cbor::Value::Array(::std::vec::Vec::new()))); f__.pc = 4; } else { f__.list = ::std::vec::Vec::with_capacity(n__); f__.i = 1; f__.pc = 3; return ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_blockchain_Note_id_t, s__.inputs.cast(), f__.depth + 2))); } }
        3 => { if let ::core::option::Option::Some(v__) = inc__.take() { f__.list.push(v__); } if f__.i < s__.inputs_count { let idx__ = f__.i; f__.i += 1; return ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_blockchain_Note_id_t, unsafe { s__.inputs.add(idx__) }.cast(), f__.depth + 2))); } f__.entries.push((sdk__::cbor::Value::text("inputs"), sdk__::cbor::Value::Array(::core::mem::take(&mut f__.list)))); f__.pc = 4; }
        4 => { f__.entries.push((sdk__::cbor::Value::text("kind"), unsafe { sdk__::arena::in_text(s__.kind)? })); f__.pc = 5; }
        _ => return ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::Map(::core::mem::take(&mut f__.entries)))),
    } }
}

#[rustfmt::skip]
unsafe fn c_out_logos_blockchain_Channel_withdraw_op_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_blockchain_Channel_withdraw_op_t>() };
    loop { match f__.pc {
        0 => { let fv__ = f__.v.get("channel_id").ok_or_else(|| ::std::string::String::from("missing field"))?; f__.pc = 1; return ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_blockchain_Hash_t, fv__, (&raw mut d__.channel_id).cast(), f__.depth + 1))); }
        1 => { let fv__ = f__.v.get("inputs").ok_or_else(|| ::std::string::String::from("missing field"))?; let xs__ = fv__.as_array().ok_or_else(|| ::std::string::String::from("expected list"))?; let buf__ = a__.list::<t__::C::logos_blockchain_Note_id_t>(xs__.len())?; d__.inputs = buf__.cast_const(); d__.inputs_count = xs__.len(); if xs__.is_empty() { f__.pc = 3; } else { f__.list_dst = buf__.cast(); f__.i = 1; f__.pc = 2; return ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_blockchain_Note_id_t, &xs__[0], buf__.cast(), f__.depth + 2))); } }
        2 => { let xs__ = f__.v.get("inputs").and_then(sdk__::cbor::Value::as_array).ok_or_else(|| ::std::string::String::from("expected list"))?; if f__.i < xs__.len() { let idx__ = f__.i; f__.i += 1; let dst__ = unsafe { f__.list_dst.cast::<t__::C::logos_blockchain_Note_id_t>().add(idx__) }; return ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_blockchain_Note_id_t, &xs__[idx__], dst__.cast(), f__.depth + 2))); } f__.pc = 3; }
        3 => { let fv__ = f__.v.get("kind").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.kind = sdk__::convert::out_text(a__, fv__)?; f__.pc = 4; }
        _ => return ::core::result::Result::Ok(::core::option::Option::None),
    } }
}

#[rustfmt::skip]
unsafe fn c_in_logos_blockchain_Claimable_voucher_t(f__: &mut sdk__::convert::InFrame, mut inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_blockchain_Claimable_voucher_t>() };
    loop { match f__.pc {
        0 => { f__.pc = 1; return ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_blockchain_Hash_t, (&raw const s__.commitment).cast(), f__.depth + 1))); }
        1 => { f__.entries.push((sdk__::cbor::Value::text("commitment"), inc__.take().unwrap())); f__.pc = 2; }
        2 => { f__.pc = 3; return ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_blockchain_Hash_t, (&raw const s__.nullifier).cast(), f__.depth + 1))); }
        3 => { f__.entries.push((sdk__::cbor::Value::text("nullifier"), inc__.take().unwrap())); f__.pc = 4; }
        _ => return ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::Map(::core::mem::take(&mut f__.entries)))),
    } }
}

#[rustfmt::skip]
unsafe fn c_out_logos_blockchain_Claimable_voucher_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_blockchain_Claimable_voucher_t>() };
    loop { match f__.pc {
        0 => { let fv__ = f__.v.get("commitment").ok_or_else(|| ::std::string::String::from("missing field"))?; f__.pc = 1; return ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_blockchain_Hash_t, fv__, (&raw mut d__.commitment).cast(), f__.depth + 1))); }
        1 => { let fv__ = f__.v.get("nullifier").ok_or_else(|| ::std::string::String::from("missing field"))?; f__.pc = 2; return ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_blockchain_Hash_t, fv__, (&raw mut d__.nullifier).cast(), f__.depth + 1))); }
        _ => return ::core::result::Result::Ok(::core::option::Option::None),
    } }
}

#[rustfmt::skip]
unsafe fn c_in_logos_blockchain_Claimable_vouchers_response_AR_Unavailable_t(f__: &mut sdk__::convert::InFrame, mut inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_blockchain_Claimable_vouchers_response_AR_Unavailable_t>() };
    loop { match f__.pc {
        0 => { f__.entries.push((sdk__::cbor::Value::text("code"), unsafe { sdk__::arena::in_text(s__.code)? })); f__.pc = 1; }
        1 => { f__.entries.push((sdk__::cbor::Value::text("reason"), unsafe { sdk__::arena::in_text(s__.reason)? })); f__.pc = 2; }
        2 => { f__.entries.push((sdk__::cbor::Value::text("status"), unsafe { sdk__::arena::in_text(s__.status)? })); f__.pc = 3; }
        _ => return ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::Map(::core::mem::take(&mut f__.entries)))),
    } }
}

#[rustfmt::skip]
unsafe fn c_out_logos_blockchain_Claimable_vouchers_response_AR_Unavailable_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_blockchain_Claimable_vouchers_response_AR_Unavailable_t>() };
    loop { match f__.pc {
        0 => { let fv__ = f__.v.get("code").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.code = sdk__::convert::out_text(a__, fv__)?; f__.pc = 1; }
        1 => { let fv__ = f__.v.get("reason").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.reason = sdk__::convert::out_text(a__, fv__)?; f__.pc = 2; }
        2 => { let fv__ = f__.v.get("status").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.status = sdk__::convert::out_text(a__, fv__)?; f__.pc = 3; }
        _ => return ::core::result::Result::Ok(::core::option::Option::None),
    } }
}

#[rustfmt::skip]
unsafe fn c_in_logos_blockchain_Cryptarchia_info_response_AR_Ok_t(f__: &mut sdk__::convert::InFrame, mut inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_blockchain_Cryptarchia_info_response_AR_Ok_t>() };
    loop { match f__.pc {
        0 => { f__.entries.push((sdk__::cbor::Value::text("height"), sdk__::cbor::Value::Uint(s__.height))); f__.pc = 1; }
        1 => { f__.pc = 2; return ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_blockchain_Header_id_t, (&raw const s__.lib).cast(), f__.depth + 1))); }
        2 => { f__.entries.push((sdk__::cbor::Value::text("lib"), inc__.take().unwrap())); f__.pc = 3; }
        3 => { f__.pc = 4; return ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_blockchain_Cryptarchia_info_response_AR_Ok_Mode_t, (&raw const s__.mode).cast(), f__.depth + 1))); }
        4 => { f__.entries.push((sdk__::cbor::Value::text("mode"), inc__.take().unwrap())); f__.pc = 5; }
        5 => { f__.entries.push((sdk__::cbor::Value::text("slot"), sdk__::cbor::Value::Uint(s__.slot))); f__.pc = 6; }
        6 => { f__.entries.push((sdk__::cbor::Value::text("status"), unsafe { sdk__::arena::in_text(s__.status)? })); f__.pc = 7; }
        7 => { f__.pc = 8; return ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_blockchain_Header_id_t, (&raw const s__.tip).cast(), f__.depth + 1))); }
        8 => { f__.entries.push((sdk__::cbor::Value::text("tip"), inc__.take().unwrap())); f__.pc = 9; }
        _ => return ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::Map(::core::mem::take(&mut f__.entries)))),
    } }
}

#[rustfmt::skip]
unsafe fn c_out_logos_blockchain_Cryptarchia_info_response_AR_Ok_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_blockchain_Cryptarchia_info_response_AR_Ok_t>() };
    loop { match f__.pc {
        0 => { let fv__ = f__.v.get("height").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.height = sdk__::convert::out_u64(fv__)?; f__.pc = 1; }
        1 => { let fv__ = f__.v.get("lib").ok_or_else(|| ::std::string::String::from("missing field"))?; f__.pc = 2; return ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_blockchain_Header_id_t, fv__, (&raw mut d__.lib).cast(), f__.depth + 1))); }
        2 => { let fv__ = f__.v.get("mode").ok_or_else(|| ::std::string::String::from("missing field"))?; f__.pc = 3; return ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_blockchain_Cryptarchia_info_response_AR_Ok_Mode_t, fv__, (&raw mut d__.mode).cast(), f__.depth + 1))); }
        3 => { let fv__ = f__.v.get("slot").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.slot = sdk__::convert::out_u64(fv__)?; f__.pc = 4; }
        4 => { let fv__ = f__.v.get("status").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.status = sdk__::convert::out_text(a__, fv__)?; f__.pc = 5; }
        5 => { let fv__ = f__.v.get("tip").ok_or_else(|| ::std::string::String::from("missing field"))?; f__.pc = 6; return ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_blockchain_Header_id_t, fv__, (&raw mut d__.tip).cast(), f__.depth + 1))); }
        _ => return ::core::result::Result::Ok(::core::option::Option::None),
    } }
}

#[rustfmt::skip]
unsafe fn c_in_logos_blockchain_Cryptarchia_info_response_AR_Unavailable_t(f__: &mut sdk__::convert::InFrame, mut inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_blockchain_Cryptarchia_info_response_AR_Unavailable_t>() };
    loop { match f__.pc {
        0 => { f__.entries.push((sdk__::cbor::Value::text("code"), unsafe { sdk__::arena::in_text(s__.code)? })); f__.pc = 1; }
        1 => { f__.entries.push((sdk__::cbor::Value::text("reason"), unsafe { sdk__::arena::in_text(s__.reason)? })); f__.pc = 2; }
        2 => { f__.entries.push((sdk__::cbor::Value::text("status"), unsafe { sdk__::arena::in_text(s__.status)? })); f__.pc = 3; }
        _ => return ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::Map(::core::mem::take(&mut f__.entries)))),
    } }
}

#[rustfmt::skip]
unsafe fn c_out_logos_blockchain_Cryptarchia_info_response_AR_Unavailable_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_blockchain_Cryptarchia_info_response_AR_Unavailable_t>() };
    loop { match f__.pc {
        0 => { let fv__ = f__.v.get("code").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.code = sdk__::convert::out_text(a__, fv__)?; f__.pc = 1; }
        1 => { let fv__ = f__.v.get("reason").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.reason = sdk__::convert::out_text(a__, fv__)?; f__.pc = 2; }
        2 => { let fv__ = f__.v.get("status").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.status = sdk__::convert::out_text(a__, fv__)?; f__.pc = 3; }
        _ => return ::core::result::Result::Ok(::core::option::Option::None),
    } }
}

#[rustfmt::skip]
unsafe fn c_in_logos_blockchain_Deployment_info_response_AR_Ok_t(f__: &mut sdk__::convert::InFrame, mut inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_blockchain_Deployment_info_response_AR_Ok_t>() };
    loop { match f__.pc {
        0 => { f__.entries.push((sdk__::cbor::Value::text("chain_id"), unsafe { sdk__::arena::in_text(s__.chain_id)? })); f__.pc = 1; }
        1 => { f__.entries.push((sdk__::cbor::Value::text("genesis_time"), sdk__::cbor::Value::Uint(u64::from(s__.genesis_time)))); f__.pc = 2; }
        2 => { f__.entries.push((sdk__::cbor::Value::text("node_version"), unsafe { sdk__::arena::in_text(s__.node_version)? })); f__.pc = 3; }
        3 => { f__.pc = 4; return ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_blockchain_Protocol_names_t, (&raw const s__.protocol_names).cast(), f__.depth + 1))); }
        4 => { f__.entries.push((sdk__::cbor::Value::text("protocol_names"), inc__.take().unwrap())); f__.pc = 5; }
        5 => { f__.entries.push((sdk__::cbor::Value::text("status"), unsafe { sdk__::arena::in_text(s__.status)? })); f__.pc = 6; }
        _ => return ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::Map(::core::mem::take(&mut f__.entries)))),
    } }
}

#[rustfmt::skip]
unsafe fn c_out_logos_blockchain_Deployment_info_response_AR_Ok_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_blockchain_Deployment_info_response_AR_Ok_t>() };
    loop { match f__.pc {
        0 => { let fv__ = f__.v.get("chain_id").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.chain_id = sdk__::convert::out_text(a__, fv__)?; f__.pc = 1; }
        1 => { let fv__ = f__.v.get("genesis_time").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.genesis_time = sdk__::convert::out_u32(fv__)?; f__.pc = 2; }
        2 => { let fv__ = f__.v.get("node_version").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.node_version = sdk__::convert::out_text(a__, fv__)?; f__.pc = 3; }
        3 => { let fv__ = f__.v.get("protocol_names").ok_or_else(|| ::std::string::String::from("missing field"))?; f__.pc = 4; return ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_blockchain_Protocol_names_t, fv__, (&raw mut d__.protocol_names).cast(), f__.depth + 1))); }
        4 => { let fv__ = f__.v.get("status").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.status = sdk__::convert::out_text(a__, fv__)?; f__.pc = 5; }
        _ => return ::core::result::Result::Ok(::core::option::Option::None),
    } }
}

#[rustfmt::skip]
unsafe fn c_in_logos_blockchain_Deployment_info_response_AR_Unavailable_t(f__: &mut sdk__::convert::InFrame, mut inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_blockchain_Deployment_info_response_AR_Unavailable_t>() };
    loop { match f__.pc {
        0 => { f__.entries.push((sdk__::cbor::Value::text("code"), unsafe { sdk__::arena::in_text(s__.code)? })); f__.pc = 1; }
        1 => { f__.entries.push((sdk__::cbor::Value::text("reason"), unsafe { sdk__::arena::in_text(s__.reason)? })); f__.pc = 2; }
        2 => { f__.entries.push((sdk__::cbor::Value::text("status"), unsafe { sdk__::arena::in_text(s__.status)? })); f__.pc = 3; }
        _ => return ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::Map(::core::mem::take(&mut f__.entries)))),
    } }
}

#[rustfmt::skip]
unsafe fn c_out_logos_blockchain_Deployment_info_response_AR_Unavailable_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_blockchain_Deployment_info_response_AR_Unavailable_t>() };
    loop { match f__.pc {
        0 => { let fv__ = f__.v.get("code").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.code = sdk__::convert::out_text(a__, fv__)?; f__.pc = 1; }
        1 => { let fv__ = f__.v.get("reason").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.reason = sdk__::convert::out_text(a__, fv__)?; f__.pc = 2; }
        2 => { let fv__ = f__.v.get("status").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.status = sdk__::convert::out_text(a__, fv__)?; f__.pc = 3; }
        _ => return ::core::result::Result::Ok(::core::option::Option::None),
    } }
}

#[rustfmt::skip]
unsafe fn c_in_logos_blockchain_Deposit_note_t(f__: &mut sdk__::convert::InFrame, mut inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_blockchain_Deposit_note_t>() };
    loop { match f__.pc {
        0 => { f__.pc = 1; return ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_blockchain_Note_id_t, (&raw const s__.note_id).cast(), f__.depth + 1))); }
        1 => { f__.entries.push((sdk__::cbor::Value::text("note_id"), inc__.take().unwrap())); f__.pc = 2; }
        2 => { f__.pc = 3; return ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_blockchain_Key_t, (&raw const s__.public_key).cast(), f__.depth + 1))); }
        3 => { f__.entries.push((sdk__::cbor::Value::text("public_key"), inc__.take().unwrap())); f__.pc = 4; }
        4 => { f__.entries.push((sdk__::cbor::Value::text("value"), sdk__::cbor::Value::Uint(s__.value))); f__.pc = 5; }
        _ => return ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::Map(::core::mem::take(&mut f__.entries)))),
    } }
}

#[rustfmt::skip]
unsafe fn c_out_logos_blockchain_Deposit_note_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_blockchain_Deposit_note_t>() };
    loop { match f__.pc {
        0 => { let fv__ = f__.v.get("note_id").ok_or_else(|| ::std::string::String::from("missing field"))?; f__.pc = 1; return ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_blockchain_Note_id_t, fv__, (&raw mut d__.note_id).cast(), f__.depth + 1))); }
        1 => { let fv__ = f__.v.get("public_key").ok_or_else(|| ::std::string::String::from("missing field"))?; f__.pc = 2; return ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_blockchain_Key_t, fv__, (&raw mut d__.public_key).cast(), f__.depth + 1))); }
        2 => { let fv__ = f__.v.get("value").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.value = sdk__::convert::out_u64(fv__)?; f__.pc = 3; }
        _ => return ::core::result::Result::Ok(::core::option::Option::None),
    } }
}

#[rustfmt::skip]
unsafe fn c_in_logos_blockchain_Ed25519_proof_t(f__: &mut sdk__::convert::InFrame, mut inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_blockchain_Ed25519_proof_t>() };
    loop { match f__.pc {
        0 => { f__.entries.push((sdk__::cbor::Value::text("kind"), unsafe { sdk__::arena::in_text(s__.kind)? })); f__.pc = 1; }
        1 => { f__.pc = 2; return ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_blockchain_Signature_t, (&raw const s__.signature).cast(), f__.depth + 1))); }
        2 => { f__.entries.push((sdk__::cbor::Value::text("signature"), inc__.take().unwrap())); f__.pc = 3; }
        _ => return ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::Map(::core::mem::take(&mut f__.entries)))),
    } }
}

#[rustfmt::skip]
unsafe fn c_out_logos_blockchain_Ed25519_proof_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_blockchain_Ed25519_proof_t>() };
    loop { match f__.pc {
        0 => { let fv__ = f__.v.get("kind").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.kind = sdk__::convert::out_text(a__, fv__)?; f__.pc = 1; }
        1 => { let fv__ = f__.v.get("signature").ok_or_else(|| ::std::string::String::from("missing field"))?; f__.pc = 2; return ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_blockchain_Signature_t, fv__, (&raw mut d__.signature).cast(), f__.depth + 1))); }
        _ => return ::core::result::Result::Ok(::core::option::Option::None),
    } }
}

#[rustfmt::skip]
unsafe fn c_in_logos_blockchain_Fork_digest_response_AR_Unavailable_t(f__: &mut sdk__::convert::InFrame, mut inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_blockchain_Fork_digest_response_AR_Unavailable_t>() };
    loop { match f__.pc {
        0 => { f__.entries.push((sdk__::cbor::Value::text("code"), unsafe { sdk__::arena::in_text(s__.code)? })); f__.pc = 1; }
        1 => { f__.entries.push((sdk__::cbor::Value::text("reason"), unsafe { sdk__::arena::in_text(s__.reason)? })); f__.pc = 2; }
        2 => { f__.entries.push((sdk__::cbor::Value::text("status"), unsafe { sdk__::arena::in_text(s__.status)? })); f__.pc = 3; }
        _ => return ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::Map(::core::mem::take(&mut f__.entries)))),
    } }
}

#[rustfmt::skip]
unsafe fn c_out_logos_blockchain_Fork_digest_response_AR_Unavailable_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_blockchain_Fork_digest_response_AR_Unavailable_t>() };
    loop { match f__.pc {
        0 => { let fv__ = f__.v.get("code").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.code = sdk__::convert::out_text(a__, fv__)?; f__.pc = 1; }
        1 => { let fv__ = f__.v.get("reason").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.reason = sdk__::convert::out_text(a__, fv__)?; f__.pc = 2; }
        2 => { let fv__ = f__.v.get("status").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.status = sdk__::convert::out_text(a__, fv__)?; f__.pc = 3; }
        _ => return ::core::result::Result::Ok(::core::option::Option::None),
    } }
}

#[rustfmt::skip]
unsafe fn c_in_logos_blockchain_Generate_key_response_AR_Next_start_ok_t(f__: &mut sdk__::convert::InFrame, mut inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_blockchain_Generate_key_response_AR_Next_start_ok_t>() };
    loop { match f__.pc {
        0 => { f__.entries.push((sdk__::cbor::Value::text("applies"), unsafe { sdk__::arena::in_text(s__.applies)? })); f__.pc = 1; }
        1 => { f__.pc = 2; return ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_blockchain_Key_t, (&raw const s__.public_key).cast(), f__.depth + 1))); }
        2 => { f__.entries.push((sdk__::cbor::Value::text("public_key"), inc__.take().unwrap())); f__.pc = 3; }
        3 => { f__.entries.push((sdk__::cbor::Value::text("status"), unsafe { sdk__::arena::in_text(s__.status)? })); f__.pc = 4; }
        4 => { f__.entries.push((sdk__::cbor::Value::text("title"), unsafe { sdk__::arena::in_text(s__.title)? })); f__.pc = 5; }
        _ => return ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::Map(::core::mem::take(&mut f__.entries)))),
    } }
}

#[rustfmt::skip]
unsafe fn c_out_logos_blockchain_Generate_key_response_AR_Next_start_ok_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_blockchain_Generate_key_response_AR_Next_start_ok_t>() };
    loop { match f__.pc {
        0 => { let fv__ = f__.v.get("applies").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.applies = sdk__::convert::out_text(a__, fv__)?; f__.pc = 1; }
        1 => { let fv__ = f__.v.get("public_key").ok_or_else(|| ::std::string::String::from("missing field"))?; f__.pc = 2; return ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_blockchain_Key_t, fv__, (&raw mut d__.public_key).cast(), f__.depth + 1))); }
        2 => { let fv__ = f__.v.get("status").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.status = sdk__::convert::out_text(a__, fv__)?; f__.pc = 3; }
        3 => { let fv__ = f__.v.get("title").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.title = sdk__::convert::out_text(a__, fv__)?; f__.pc = 4; }
        _ => return ::core::result::Result::Ok(::core::option::Option::None),
    } }
}

#[rustfmt::skip]
unsafe fn c_in_logos_blockchain_Generate_key_response_AR_Unavailable_t(f__: &mut sdk__::convert::InFrame, mut inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_blockchain_Generate_key_response_AR_Unavailable_t>() };
    loop { match f__.pc {
        0 => { f__.entries.push((sdk__::cbor::Value::text("code"), unsafe { sdk__::arena::in_text(s__.code)? })); f__.pc = 1; }
        1 => { f__.entries.push((sdk__::cbor::Value::text("reason"), unsafe { sdk__::arena::in_text(s__.reason)? })); f__.pc = 2; }
        2 => { f__.entries.push((sdk__::cbor::Value::text("status"), unsafe { sdk__::arena::in_text(s__.status)? })); f__.pc = 3; }
        _ => return ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::Map(::core::mem::take(&mut f__.entries)))),
    } }
}

#[rustfmt::skip]
unsafe fn c_out_logos_blockchain_Generate_key_response_AR_Unavailable_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_blockchain_Generate_key_response_AR_Unavailable_t>() };
    loop { match f__.pc {
        0 => { let fv__ = f__.v.get("code").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.code = sdk__::convert::out_text(a__, fv__)?; f__.pc = 1; }
        1 => { let fv__ = f__.v.get("reason").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.reason = sdk__::convert::out_text(a__, fv__)?; f__.pc = 2; }
        2 => { let fv__ = f__.v.get("status").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.status = sdk__::convert::out_text(a__, fv__)?; f__.pc = 3; }
        _ => return ::core::result::Result::Ok(::core::option::Option::None),
    } }
}

#[rustfmt::skip]
unsafe fn c_in_logos_blockchain_Known_addresses_response_AR_Ok_t(f__: &mut sdk__::convert::InFrame, mut inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_blockchain_Known_addresses_response_AR_Ok_t>() };
    loop { match f__.pc {
        0 => { let n__ = sdk__::arena::counted(s__.addresses, s__.addresses_count)?; if n__ == 0 { f__.entries.push((sdk__::cbor::Value::text("addresses"), sdk__::cbor::Value::Array(::std::vec::Vec::new()))); f__.pc = 2; } else { f__.list = ::std::vec::Vec::with_capacity(n__); f__.i = 1; f__.pc = 1; return ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_blockchain_Key_t, s__.addresses.cast(), f__.depth + 2))); } }
        1 => { if let ::core::option::Option::Some(v__) = inc__.take() { f__.list.push(v__); } if f__.i < s__.addresses_count { let idx__ = f__.i; f__.i += 1; return ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_blockchain_Key_t, unsafe { s__.addresses.add(idx__) }.cast(), f__.depth + 2))); } f__.entries.push((sdk__::cbor::Value::text("addresses"), sdk__::cbor::Value::Array(::core::mem::take(&mut f__.list)))); f__.pc = 2; }
        2 => { f__.entries.push((sdk__::cbor::Value::text("status"), unsafe { sdk__::arena::in_text(s__.status)? })); f__.pc = 3; }
        _ => return ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::Map(::core::mem::take(&mut f__.entries)))),
    } }
}

#[rustfmt::skip]
unsafe fn c_out_logos_blockchain_Known_addresses_response_AR_Ok_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_blockchain_Known_addresses_response_AR_Ok_t>() };
    loop { match f__.pc {
        0 => { let fv__ = f__.v.get("addresses").ok_or_else(|| ::std::string::String::from("missing field"))?; let xs__ = fv__.as_array().ok_or_else(|| ::std::string::String::from("expected list"))?; let buf__ = a__.list::<t__::C::logos_blockchain_Key_t>(xs__.len())?; d__.addresses = buf__.cast_const(); d__.addresses_count = xs__.len(); if xs__.is_empty() { f__.pc = 2; } else { f__.list_dst = buf__.cast(); f__.i = 1; f__.pc = 1; return ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_blockchain_Key_t, &xs__[0], buf__.cast(), f__.depth + 2))); } }
        1 => { let xs__ = f__.v.get("addresses").and_then(sdk__::cbor::Value::as_array).ok_or_else(|| ::std::string::String::from("expected list"))?; if f__.i < xs__.len() { let idx__ = f__.i; f__.i += 1; let dst__ = unsafe { f__.list_dst.cast::<t__::C::logos_blockchain_Key_t>().add(idx__) }; return ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_blockchain_Key_t, &xs__[idx__], dst__.cast(), f__.depth + 2))); } f__.pc = 2; }
        2 => { let fv__ = f__.v.get("status").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.status = sdk__::convert::out_text(a__, fv__)?; f__.pc = 3; }
        _ => return ::core::result::Result::Ok(::core::option::Option::None),
    } }
}

#[rustfmt::skip]
unsafe fn c_in_logos_blockchain_Known_addresses_response_AR_Unavailable_t(f__: &mut sdk__::convert::InFrame, mut inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_blockchain_Known_addresses_response_AR_Unavailable_t>() };
    loop { match f__.pc {
        0 => { f__.entries.push((sdk__::cbor::Value::text("code"), unsafe { sdk__::arena::in_text(s__.code)? })); f__.pc = 1; }
        1 => { f__.entries.push((sdk__::cbor::Value::text("reason"), unsafe { sdk__::arena::in_text(s__.reason)? })); f__.pc = 2; }
        2 => { f__.entries.push((sdk__::cbor::Value::text("status"), unsafe { sdk__::arena::in_text(s__.status)? })); f__.pc = 3; }
        _ => return ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::Map(::core::mem::take(&mut f__.entries)))),
    } }
}

#[rustfmt::skip]
unsafe fn c_out_logos_blockchain_Known_addresses_response_AR_Unavailable_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_blockchain_Known_addresses_response_AR_Unavailable_t>() };
    loop { match f__.pc {
        0 => { let fv__ = f__.v.get("code").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.code = sdk__::convert::out_text(a__, fv__)?; f__.pc = 1; }
        1 => { let fv__ = f__.v.get("reason").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.reason = sdk__::convert::out_text(a__, fv__)?; f__.pc = 2; }
        2 => { let fv__ = f__.v.get("status").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.status = sdk__::convert::out_text(a__, fv__)?; f__.pc = 3; }
        _ => return ::core::result::Result::Ok(::core::option::Option::None),
    } }
}

#[rustfmt::skip]
unsafe fn c_in_logos_blockchain_Leader_aged_note_t(f__: &mut sdk__::convert::InFrame, mut inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_blockchain_Leader_aged_note_t>() };
    loop { match f__.pc {
        0 => { f__.pc = 1; return ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_blockchain_Note_id_t, (&raw const s__.id).cast(), f__.depth + 1))); }
        1 => { f__.entries.push((sdk__::cbor::Value::text("id"), inc__.take().unwrap())); f__.pc = 2; }
        2 => { f__.pc = 3; return ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_blockchain_Key_t, (&raw const s__.public_key).cast(), f__.depth + 1))); }
        3 => { f__.entries.push((sdk__::cbor::Value::text("public_key"), inc__.take().unwrap())); f__.pc = 4; }
        4 => { f__.entries.push((sdk__::cbor::Value::text("value"), sdk__::cbor::Value::Uint(s__.value))); f__.pc = 5; }
        _ => return ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::Map(::core::mem::take(&mut f__.entries)))),
    } }
}

#[rustfmt::skip]
unsafe fn c_out_logos_blockchain_Leader_aged_note_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_blockchain_Leader_aged_note_t>() };
    loop { match f__.pc {
        0 => { let fv__ = f__.v.get("id").ok_or_else(|| ::std::string::String::from("missing field"))?; f__.pc = 1; return ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_blockchain_Note_id_t, fv__, (&raw mut d__.id).cast(), f__.depth + 1))); }
        1 => { let fv__ = f__.v.get("public_key").ok_or_else(|| ::std::string::String::from("missing field"))?; f__.pc = 2; return ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_blockchain_Key_t, fv__, (&raw mut d__.public_key).cast(), f__.depth + 1))); }
        2 => { let fv__ = f__.v.get("value").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.value = sdk__::convert::out_u64(fv__)?; f__.pc = 3; }
        _ => return ::core::result::Result::Ok(::core::option::Option::None),
    } }
}

#[rustfmt::skip]
unsafe fn c_in_logos_blockchain_Leader_aged_notes_response_AR_Unavailable_t(f__: &mut sdk__::convert::InFrame, mut inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_blockchain_Leader_aged_notes_response_AR_Unavailable_t>() };
    loop { match f__.pc {
        0 => { f__.entries.push((sdk__::cbor::Value::text("code"), unsafe { sdk__::arena::in_text(s__.code)? })); f__.pc = 1; }
        1 => { f__.entries.push((sdk__::cbor::Value::text("reason"), unsafe { sdk__::arena::in_text(s__.reason)? })); f__.pc = 2; }
        2 => { f__.entries.push((sdk__::cbor::Value::text("status"), unsafe { sdk__::arena::in_text(s__.status)? })); f__.pc = 3; }
        _ => return ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::Map(::core::mem::take(&mut f__.entries)))),
    } }
}

#[rustfmt::skip]
unsafe fn c_out_logos_blockchain_Leader_aged_notes_response_AR_Unavailable_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_blockchain_Leader_aged_notes_response_AR_Unavailable_t>() };
    loop { match f__.pc {
        0 => { let fv__ = f__.v.get("code").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.code = sdk__::convert::out_text(a__, fv__)?; f__.pc = 1; }
        1 => { let fv__ = f__.v.get("reason").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.reason = sdk__::convert::out_text(a__, fv__)?; f__.pc = 2; }
        2 => { let fv__ = f__.v.get("status").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.status = sdk__::convert::out_text(a__, fv__)?; f__.pc = 3; }
        _ => return ::core::result::Result::Ok(::core::option::Option::None),
    } }
}

#[rustfmt::skip]
unsafe fn c_in_logos_blockchain_Leader_claim_op_t(f__: &mut sdk__::convert::InFrame, mut inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_blockchain_Leader_claim_op_t>() };
    loop { match f__.pc {
        0 => { f__.entries.push((sdk__::cbor::Value::text("kind"), unsafe { sdk__::arena::in_text(s__.kind)? })); f__.pc = 1; }
        1 => { f__.pc = 2; return ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_blockchain_Key_t, (&raw const s__.public_key).cast(), f__.depth + 1))); }
        2 => { f__.entries.push((sdk__::cbor::Value::text("public_key"), inc__.take().unwrap())); f__.pc = 3; }
        3 => { f__.pc = 4; return ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_blockchain_Hash_t, (&raw const s__.rewards_root).cast(), f__.depth + 1))); }
        4 => { f__.entries.push((sdk__::cbor::Value::text("rewards_root"), inc__.take().unwrap())); f__.pc = 5; }
        5 => { f__.pc = 6; return ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_blockchain_Hash_t, (&raw const s__.voucher_nullifier).cast(), f__.depth + 1))); }
        6 => { f__.entries.push((sdk__::cbor::Value::text("voucher_nullifier"), inc__.take().unwrap())); f__.pc = 7; }
        _ => return ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::Map(::core::mem::take(&mut f__.entries)))),
    } }
}

#[rustfmt::skip]
unsafe fn c_out_logos_blockchain_Leader_claim_op_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_blockchain_Leader_claim_op_t>() };
    loop { match f__.pc {
        0 => { let fv__ = f__.v.get("kind").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.kind = sdk__::convert::out_text(a__, fv__)?; f__.pc = 1; }
        1 => { let fv__ = f__.v.get("public_key").ok_or_else(|| ::std::string::String::from("missing field"))?; f__.pc = 2; return ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_blockchain_Key_t, fv__, (&raw mut d__.public_key).cast(), f__.depth + 1))); }
        2 => { let fv__ = f__.v.get("rewards_root").ok_or_else(|| ::std::string::String::from("missing field"))?; f__.pc = 3; return ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_blockchain_Hash_t, fv__, (&raw mut d__.rewards_root).cast(), f__.depth + 1))); }
        3 => { let fv__ = f__.v.get("voucher_nullifier").ok_or_else(|| ::std::string::String::from("missing field"))?; f__.pc = 4; return ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_blockchain_Hash_t, fv__, (&raw mut d__.voucher_nullifier).cast(), f__.depth + 1))); }
        _ => return ::core::result::Result::Ok(::core::option::Option::None),
    } }
}

#[rustfmt::skip]
unsafe fn c_in_logos_blockchain_Leader_claim_response_AR_Submitted_t(f__: &mut sdk__::convert::InFrame, mut inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_blockchain_Leader_claim_response_AR_Submitted_t>() };
    loop { match f__.pc {
        0 => { f__.entries.push((sdk__::cbor::Value::text("status"), unsafe { sdk__::arena::in_text(s__.status)? })); f__.pc = 1; }
        1 => { f__.pc = 2; return ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_blockchain_Hash_t, (&raw const s__.tx_hash).cast(), f__.depth + 1))); }
        2 => { f__.entries.push((sdk__::cbor::Value::text("tx_hash"), inc__.take().unwrap())); f__.pc = 3; }
        _ => return ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::Map(::core::mem::take(&mut f__.entries)))),
    } }
}

#[rustfmt::skip]
unsafe fn c_out_logos_blockchain_Leader_claim_response_AR_Submitted_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_blockchain_Leader_claim_response_AR_Submitted_t>() };
    loop { match f__.pc {
        0 => { let fv__ = f__.v.get("status").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.status = sdk__::convert::out_text(a__, fv__)?; f__.pc = 1; }
        1 => { let fv__ = f__.v.get("tx_hash").ok_or_else(|| ::std::string::String::from("missing field"))?; f__.pc = 2; return ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_blockchain_Hash_t, fv__, (&raw mut d__.tx_hash).cast(), f__.depth + 1))); }
        _ => return ::core::result::Result::Ok(::core::option::Option::None),
    } }
}

#[rustfmt::skip]
unsafe fn c_in_logos_blockchain_Leader_claim_response_AR_Unavailable_t(f__: &mut sdk__::convert::InFrame, mut inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_blockchain_Leader_claim_response_AR_Unavailable_t>() };
    loop { match f__.pc {
        0 => { f__.entries.push((sdk__::cbor::Value::text("code"), unsafe { sdk__::arena::in_text(s__.code)? })); f__.pc = 1; }
        1 => { f__.entries.push((sdk__::cbor::Value::text("reason"), unsafe { sdk__::arena::in_text(s__.reason)? })); f__.pc = 2; }
        2 => { f__.entries.push((sdk__::cbor::Value::text("status"), unsafe { sdk__::arena::in_text(s__.status)? })); f__.pc = 3; }
        _ => return ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::Map(::core::mem::take(&mut f__.entries)))),
    } }
}

#[rustfmt::skip]
unsafe fn c_out_logos_blockchain_Leader_claim_response_AR_Unavailable_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_blockchain_Leader_claim_response_AR_Unavailable_t>() };
    loop { match f__.pc {
        0 => { let fv__ = f__.v.get("code").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.code = sdk__::convert::out_text(a__, fv__)?; f__.pc = 1; }
        1 => { let fv__ = f__.v.get("reason").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.reason = sdk__::convert::out_text(a__, fv__)?; f__.pc = 2; }
        2 => { let fv__ = f__.v.get("status").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.status = sdk__::convert::out_text(a__, fv__)?; f__.pc = 3; }
        _ => return ::core::result::Result::Ok(::core::option::Option::None),
    } }
}

#[rustfmt::skip]
unsafe fn c_in_logos_blockchain_Leader_proof_t(f__: &mut sdk__::convert::InFrame, mut inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_blockchain_Leader_proof_t>() };
    loop { match f__.pc {
        0 => { f__.pc = 1; return ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_blockchain_Hash_t, (&raw const s__.entropy_contribution).cast(), f__.depth + 1))); }
        1 => { f__.entries.push((sdk__::cbor::Value::text("entropy_contribution"), inc__.take().unwrap())); f__.pc = 2; }
        2 => { f__.pc = 3; return ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_blockchain_Key_t, (&raw const s__.leader_key).cast(), f__.depth + 1))); }
        3 => { f__.entries.push((sdk__::cbor::Value::text("leader_key"), inc__.take().unwrap())); f__.pc = 4; }
        4 => { f__.entries.push((sdk__::cbor::Value::text("proof"), sdk__::cbor::Value::Bytes(s__.proof[..128].to_vec()))); f__.pc = 5; }
        5 => { f__.pc = 6; return ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_blockchain_Hash_t, (&raw const s__.voucher_cm).cast(), f__.depth + 1))); }
        6 => { f__.entries.push((sdk__::cbor::Value::text("voucher_cm"), inc__.take().unwrap())); f__.pc = 7; }
        _ => return ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::Map(::core::mem::take(&mut f__.entries)))),
    } }
}

#[rustfmt::skip]
unsafe fn c_out_logos_blockchain_Leader_proof_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_blockchain_Leader_proof_t>() };
    loop { match f__.pc {
        0 => { let fv__ = f__.v.get("entropy_contribution").ok_or_else(|| ::std::string::String::from("missing field"))?; f__.pc = 1; return ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_blockchain_Hash_t, fv__, (&raw mut d__.entropy_contribution).cast(), f__.depth + 1))); }
        1 => { let fv__ = f__.v.get("leader_key").ok_or_else(|| ::std::string::String::from("missing field"))?; f__.pc = 2; return ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_blockchain_Key_t, fv__, (&raw mut d__.leader_key).cast(), f__.depth + 1))); }
        2 => { let fv__ = f__.v.get("proof").ok_or_else(|| ::std::string::String::from("missing field"))?; sdk__::convert::out_exact_bytes(fv__, &mut d__.proof)?; f__.pc = 3; }
        3 => { let fv__ = f__.v.get("voucher_cm").ok_or_else(|| ::std::string::String::from("missing field"))?; f__.pc = 4; return ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_blockchain_Hash_t, fv__, (&raw mut d__.voucher_cm).cast(), f__.depth + 1))); }
        _ => return ::core::result::Result::Ok(::core::option::Option::None),
    } }
}

#[rustfmt::skip]
unsafe fn c_in_logos_blockchain_Lib_event_t(f__: &mut sdk__::convert::InFrame, mut inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_blockchain_Lib_event_t>() };
    loop { match f__.pc {
        0 => { f__.pc = 1; return ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_blockchain_Header_id_t, (&raw const s__.header_id).cast(), f__.depth + 1))); }
        1 => { f__.entries.push((sdk__::cbor::Value::text("header_id"), inc__.take().unwrap())); f__.pc = 2; }
        2 => { f__.entries.push((sdk__::cbor::Value::text("height"), sdk__::cbor::Value::Uint(s__.height))); f__.pc = 3; }
        _ => return ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::Map(::core::mem::take(&mut f__.entries)))),
    } }
}

#[rustfmt::skip]
unsafe fn c_out_logos_blockchain_Lib_event_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_blockchain_Lib_event_t>() };
    loop { match f__.pc {
        0 => { let fv__ = f__.v.get("header_id").ok_or_else(|| ::std::string::String::from("missing field"))?; f__.pc = 1; return ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_blockchain_Header_id_t, fv__, (&raw mut d__.header_id).cast(), f__.depth + 1))); }
        1 => { let fv__ = f__.v.get("height").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.height = sdk__::convert::out_u64(fv__)?; f__.pc = 2; }
        _ => return ::core::result::Result::Ok(::core::option::Option::None),
    } }
}

#[rustfmt::skip]
unsafe fn c_in_logos_blockchain_Network_info_response_AR_Unavailable_t(f__: &mut sdk__::convert::InFrame, mut inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_blockchain_Network_info_response_AR_Unavailable_t>() };
    loop { match f__.pc {
        0 => { f__.entries.push((sdk__::cbor::Value::text("code"), unsafe { sdk__::arena::in_text(s__.code)? })); f__.pc = 1; }
        1 => { f__.entries.push((sdk__::cbor::Value::text("reason"), unsafe { sdk__::arena::in_text(s__.reason)? })); f__.pc = 2; }
        2 => { f__.entries.push((sdk__::cbor::Value::text("status"), unsafe { sdk__::arena::in_text(s__.status)? })); f__.pc = 3; }
        _ => return ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::Map(::core::mem::take(&mut f__.entries)))),
    } }
}

#[rustfmt::skip]
unsafe fn c_out_logos_blockchain_Network_info_response_AR_Unavailable_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_blockchain_Network_info_response_AR_Unavailable_t>() };
    loop { match f__.pc {
        0 => { let fv__ = f__.v.get("code").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.code = sdk__::convert::out_text(a__, fv__)?; f__.pc = 1; }
        1 => { let fv__ = f__.v.get("reason").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.reason = sdk__::convert::out_text(a__, fv__)?; f__.pc = 2; }
        2 => { let fv__ = f__.v.get("status").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.status = sdk__::convert::out_text(a__, fv__)?; f__.pc = 3; }
        _ => return ::core::result::Result::Ok(::core::option::Option::None),
    } }
}

#[rustfmt::skip]
unsafe fn c_in_logos_blockchain_New_block_event_t(f__: &mut sdk__::convert::InFrame, mut inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_blockchain_New_block_event_t>() };
    loop { match f__.pc {
        0 => { f__.pc = 1; return ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_blockchain_Header_id_t, (&raw const s__.header_id).cast(), f__.depth + 1))); }
        1 => { f__.entries.push((sdk__::cbor::Value::text("header_id"), inc__.take().unwrap())); f__.pc = 2; }
        2 => { f__.pc = 3; return ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_blockchain_Header_id_t, (&raw const s__.parent_id).cast(), f__.depth + 1))); }
        3 => { f__.entries.push((sdk__::cbor::Value::text("parent_id"), inc__.take().unwrap())); f__.pc = 4; }
        4 => { f__.entries.push((sdk__::cbor::Value::text("slot"), sdk__::cbor::Value::Uint(s__.slot))); f__.pc = 5; }
        5 => { let n__ = sdk__::arena::counted(s__.transactions, s__.transactions_count)?; if n__ == 0 { f__.entries.push((sdk__::cbor::Value::text("transactions"), sdk__::cbor::Value::Array(::std::vec::Vec::new()))); f__.pc = 7; } else { f__.list = ::std::vec::Vec::with_capacity(n__); f__.i = 1; f__.pc = 6; return ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_blockchain_Hash_t, s__.transactions.cast(), f__.depth + 2))); } }
        6 => { if let ::core::option::Option::Some(v__) = inc__.take() { f__.list.push(v__); } if f__.i < s__.transactions_count { let idx__ = f__.i; f__.i += 1; return ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_blockchain_Hash_t, unsafe { s__.transactions.add(idx__) }.cast(), f__.depth + 2))); } f__.entries.push((sdk__::cbor::Value::text("transactions"), sdk__::cbor::Value::Array(::core::mem::take(&mut f__.list)))); f__.pc = 7; }
        _ => return ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::Map(::core::mem::take(&mut f__.entries)))),
    } }
}

#[rustfmt::skip]
unsafe fn c_out_logos_blockchain_New_block_event_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_blockchain_New_block_event_t>() };
    loop { match f__.pc {
        0 => { let fv__ = f__.v.get("header_id").ok_or_else(|| ::std::string::String::from("missing field"))?; f__.pc = 1; return ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_blockchain_Header_id_t, fv__, (&raw mut d__.header_id).cast(), f__.depth + 1))); }
        1 => { let fv__ = f__.v.get("parent_id").ok_or_else(|| ::std::string::String::from("missing field"))?; f__.pc = 2; return ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_blockchain_Header_id_t, fv__, (&raw mut d__.parent_id).cast(), f__.depth + 1))); }
        2 => { let fv__ = f__.v.get("slot").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.slot = sdk__::convert::out_u64(fv__)?; f__.pc = 3; }
        3 => { let fv__ = f__.v.get("transactions").ok_or_else(|| ::std::string::String::from("missing field"))?; let xs__ = fv__.as_array().ok_or_else(|| ::std::string::String::from("expected list"))?; let buf__ = a__.list::<t__::C::logos_blockchain_Hash_t>(xs__.len())?; d__.transactions = buf__.cast_const(); d__.transactions_count = xs__.len(); if xs__.is_empty() { f__.pc = 5; } else { f__.list_dst = buf__.cast(); f__.i = 1; f__.pc = 4; return ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_blockchain_Hash_t, &xs__[0], buf__.cast(), f__.depth + 2))); } }
        4 => { let xs__ = f__.v.get("transactions").and_then(sdk__::cbor::Value::as_array).ok_or_else(|| ::std::string::String::from("expected list"))?; if f__.i < xs__.len() { let idx__ = f__.i; f__.i += 1; let dst__ = unsafe { f__.list_dst.cast::<t__::C::logos_blockchain_Hash_t>().add(idx__) }; return ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_blockchain_Hash_t, &xs__[idx__], dst__.cast(), f__.depth + 2))); } f__.pc = 5; }
        _ => return ::core::result::Result::Ok(::core::option::Option::None),
    } }
}

#[rustfmt::skip]
unsafe fn c_in_logos_blockchain_Node_info_response_AR_Unavailable_t(f__: &mut sdk__::convert::InFrame, mut inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_blockchain_Node_info_response_AR_Unavailable_t>() };
    loop { match f__.pc {
        0 => { f__.entries.push((sdk__::cbor::Value::text("code"), unsafe { sdk__::arena::in_text(s__.code)? })); f__.pc = 1; }
        1 => { f__.entries.push((sdk__::cbor::Value::text("reason"), unsafe { sdk__::arena::in_text(s__.reason)? })); f__.pc = 2; }
        2 => { f__.entries.push((sdk__::cbor::Value::text("status"), unsafe { sdk__::arena::in_text(s__.status)? })); f__.pc = 3; }
        _ => return ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::Map(::core::mem::take(&mut f__.entries)))),
    } }
}

#[rustfmt::skip]
unsafe fn c_out_logos_blockchain_Node_info_response_AR_Unavailable_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_blockchain_Node_info_response_AR_Unavailable_t>() };
    loop { match f__.pc {
        0 => { let fv__ = f__.v.get("code").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.code = sdk__::convert::out_text(a__, fv__)?; f__.pc = 1; }
        1 => { let fv__ = f__.v.get("reason").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.reason = sdk__::convert::out_text(a__, fv__)?; f__.pc = 2; }
        2 => { let fv__ = f__.v.get("status").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.status = sdk__::convert::out_text(a__, fv__)?; f__.pc = 3; }
        _ => return ::core::result::Result::Ok(::core::option::Option::None),
    } }
}

#[rustfmt::skip]
unsafe fn c_in_logos_blockchain_Note_t(f__: &mut sdk__::convert::InFrame, mut inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_blockchain_Note_t>() };
    loop { match f__.pc {
        0 => { f__.pc = 1; return ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_blockchain_Key_t, (&raw const s__.public_key).cast(), f__.depth + 1))); }
        1 => { f__.entries.push((sdk__::cbor::Value::text("public_key"), inc__.take().unwrap())); f__.pc = 2; }
        2 => { f__.entries.push((sdk__::cbor::Value::text("value"), sdk__::cbor::Value::Uint(s__.value))); f__.pc = 3; }
        _ => return ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::Map(::core::mem::take(&mut f__.entries)))),
    } }
}

#[rustfmt::skip]
unsafe fn c_out_logos_blockchain_Note_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_blockchain_Note_t>() };
    loop { match f__.pc {
        0 => { let fv__ = f__.v.get("public_key").ok_or_else(|| ::std::string::String::from("missing field"))?; f__.pc = 1; return ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_blockchain_Key_t, fv__, (&raw mut d__.public_key).cast(), f__.depth + 1))); }
        1 => { let fv__ = f__.v.get("value").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.value = sdk__::convert::out_u64(fv__)?; f__.pc = 2; }
        _ => return ::core::result::Result::Ok(::core::option::Option::None),
    } }
}

#[rustfmt::skip]
unsafe fn c_in_logos_blockchain_Open_metrics_response_AR_Unavailable_t(f__: &mut sdk__::convert::InFrame, mut inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_blockchain_Open_metrics_response_AR_Unavailable_t>() };
    loop { match f__.pc {
        0 => { f__.entries.push((sdk__::cbor::Value::text("code"), unsafe { sdk__::arena::in_text(s__.code)? })); f__.pc = 1; }
        1 => { f__.entries.push((sdk__::cbor::Value::text("reason"), unsafe { sdk__::arena::in_text(s__.reason)? })); f__.pc = 2; }
        2 => { f__.entries.push((sdk__::cbor::Value::text("status"), unsafe { sdk__::arena::in_text(s__.status)? })); f__.pc = 3; }
        _ => return ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::Map(::core::mem::take(&mut f__.entries)))),
    } }
}

#[rustfmt::skip]
unsafe fn c_out_logos_blockchain_Open_metrics_response_AR_Unavailable_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_blockchain_Open_metrics_response_AR_Unavailable_t>() };
    loop { match f__.pc {
        0 => { let fv__ = f__.v.get("code").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.code = sdk__::convert::out_text(a__, fv__)?; f__.pc = 1; }
        1 => { let fv__ = f__.v.get("reason").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.reason = sdk__::convert::out_text(a__, fv__)?; f__.pc = 2; }
        2 => { let fv__ = f__.v.get("status").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.status = sdk__::convert::out_text(a__, fv__)?; f__.pc = 3; }
        _ => return ::core::result::Result::Ok(::core::option::Option::None),
    } }
}

#[rustfmt::skip]
unsafe fn c_in_logos_blockchain_Participation_data_response_AR_Unavailable_t(f__: &mut sdk__::convert::InFrame, mut inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_blockchain_Participation_data_response_AR_Unavailable_t>() };
    loop { match f__.pc {
        0 => { f__.entries.push((sdk__::cbor::Value::text("code"), unsafe { sdk__::arena::in_text(s__.code)? })); f__.pc = 1; }
        1 => { f__.entries.push((sdk__::cbor::Value::text("reason"), unsafe { sdk__::arena::in_text(s__.reason)? })); f__.pc = 2; }
        2 => { f__.entries.push((sdk__::cbor::Value::text("status"), unsafe { sdk__::arena::in_text(s__.status)? })); f__.pc = 3; }
        _ => return ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::Map(::core::mem::take(&mut f__.entries)))),
    } }
}

#[rustfmt::skip]
unsafe fn c_out_logos_blockchain_Participation_data_response_AR_Unavailable_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_blockchain_Participation_data_response_AR_Unavailable_t>() };
    loop { match f__.pc {
        0 => { let fv__ = f__.v.get("code").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.code = sdk__::convert::out_text(a__, fv__)?; f__.pc = 1; }
        1 => { let fv__ = f__.v.get("reason").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.reason = sdk__::convert::out_text(a__, fv__)?; f__.pc = 2; }
        2 => { let fv__ = f__.v.get("status").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.status = sdk__::convert::out_text(a__, fv__)?; f__.pc = 3; }
        _ => return ::core::result::Result::Ok(::core::option::Option::None),
    } }
}

#[rustfmt::skip]
unsafe fn c_in_logos_blockchain_Pow_claim_op_t(f__: &mut sdk__::convert::InFrame, mut inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_blockchain_Pow_claim_op_t>() };
    loop { match f__.pc {
        0 => { f__.pc = 1; return ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_blockchain_Hash_t, (&raw const s__.block_hash).cast(), f__.depth + 1))); }
        1 => { f__.entries.push((sdk__::cbor::Value::text("block_hash"), inc__.take().unwrap())); f__.pc = 2; }
        2 => { f__.pc = 3; return ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_blockchain_Hash_t, (&raw const s__.epoch_nonce).cast(), f__.depth + 1))); }
        3 => { f__.entries.push((sdk__::cbor::Value::text("epoch_nonce"), inc__.take().unwrap())); f__.pc = 4; }
        4 => { f__.entries.push((sdk__::cbor::Value::text("kind"), unsafe { sdk__::arena::in_text(s__.kind)? })); f__.pc = 5; }
        5 => { f__.pc = 6; return ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_blockchain_Key_t, (&raw const s__.public_key).cast(), f__.depth + 1))); }
        6 => { f__.entries.push((sdk__::cbor::Value::text("public_key"), inc__.take().unwrap())); f__.pc = 7; }
        _ => return ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::Map(::core::mem::take(&mut f__.entries)))),
    } }
}

#[rustfmt::skip]
unsafe fn c_out_logos_blockchain_Pow_claim_op_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_blockchain_Pow_claim_op_t>() };
    loop { match f__.pc {
        0 => { let fv__ = f__.v.get("block_hash").ok_or_else(|| ::std::string::String::from("missing field"))?; f__.pc = 1; return ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_blockchain_Hash_t, fv__, (&raw mut d__.block_hash).cast(), f__.depth + 1))); }
        1 => { let fv__ = f__.v.get("epoch_nonce").ok_or_else(|| ::std::string::String::from("missing field"))?; f__.pc = 2; return ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_blockchain_Hash_t, fv__, (&raw mut d__.epoch_nonce).cast(), f__.depth + 1))); }
        2 => { let fv__ = f__.v.get("kind").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.kind = sdk__::convert::out_text(a__, fv__)?; f__.pc = 3; }
        3 => { let fv__ = f__.v.get("public_key").ok_or_else(|| ::std::string::String::from("missing field"))?; f__.pc = 4; return ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_blockchain_Key_t, fv__, (&raw mut d__.public_key).cast(), f__.depth + 1))); }
        _ => return ::core::result::Result::Ok(::core::option::Option::None),
    } }
}

#[rustfmt::skip]
unsafe fn c_in_logos_blockchain_Pow_claim_response_AR_Submitted_t(f__: &mut sdk__::convert::InFrame, mut inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_blockchain_Pow_claim_response_AR_Submitted_t>() };
    loop { match f__.pc {
        0 => { f__.entries.push((sdk__::cbor::Value::text("status"), unsafe { sdk__::arena::in_text(s__.status)? })); f__.pc = 1; }
        1 => { f__.pc = 2; return ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_blockchain_Hash_t, (&raw const s__.tx_hash).cast(), f__.depth + 1))); }
        2 => { f__.entries.push((sdk__::cbor::Value::text("tx_hash"), inc__.take().unwrap())); f__.pc = 3; }
        _ => return ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::Map(::core::mem::take(&mut f__.entries)))),
    } }
}

#[rustfmt::skip]
unsafe fn c_out_logos_blockchain_Pow_claim_response_AR_Submitted_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_blockchain_Pow_claim_response_AR_Submitted_t>() };
    loop { match f__.pc {
        0 => { let fv__ = f__.v.get("status").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.status = sdk__::convert::out_text(a__, fv__)?; f__.pc = 1; }
        1 => { let fv__ = f__.v.get("tx_hash").ok_or_else(|| ::std::string::String::from("missing field"))?; f__.pc = 2; return ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_blockchain_Hash_t, fv__, (&raw mut d__.tx_hash).cast(), f__.depth + 1))); }
        _ => return ::core::result::Result::Ok(::core::option::Option::None),
    } }
}

#[rustfmt::skip]
unsafe fn c_in_logos_blockchain_Pow_claim_response_AR_Unavailable_t(f__: &mut sdk__::convert::InFrame, mut inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_blockchain_Pow_claim_response_AR_Unavailable_t>() };
    loop { match f__.pc {
        0 => { f__.entries.push((sdk__::cbor::Value::text("code"), unsafe { sdk__::arena::in_text(s__.code)? })); f__.pc = 1; }
        1 => { f__.entries.push((sdk__::cbor::Value::text("reason"), unsafe { sdk__::arena::in_text(s__.reason)? })); f__.pc = 2; }
        2 => { f__.entries.push((sdk__::cbor::Value::text("status"), unsafe { sdk__::arena::in_text(s__.status)? })); f__.pc = 3; }
        _ => return ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::Map(::core::mem::take(&mut f__.entries)))),
    } }
}

#[rustfmt::skip]
unsafe fn c_out_logos_blockchain_Pow_claim_response_AR_Unavailable_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_blockchain_Pow_claim_response_AR_Unavailable_t>() };
    loop { match f__.pc {
        0 => { let fv__ = f__.v.get("code").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.code = sdk__::convert::out_text(a__, fv__)?; f__.pc = 1; }
        1 => { let fv__ = f__.v.get("reason").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.reason = sdk__::convert::out_text(a__, fv__)?; f__.pc = 2; }
        2 => { let fv__ = f__.v.get("status").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.status = sdk__::convert::out_text(a__, fv__)?; f__.pc = 3; }
        _ => return ::core::result::Result::Ok(::core::option::Option::None),
    } }
}

#[rustfmt::skip]
unsafe fn c_in_logos_blockchain_Pow_claim_target_t(f__: &mut sdk__::convert::InFrame, mut inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_blockchain_Pow_claim_target_t>() };
    loop { match f__.pc {
        0 => { if !s__.has_balance { f__.pc = 1; continue; } f__.entries.push((sdk__::cbor::Value::text("balance"), sdk__::cbor::Value::Uint(s__.balance))); f__.pc = 1; }
        1 => { f__.pc = 2; return ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_blockchain_Key_t, (&raw const s__.public_key).cast(), f__.depth + 1))); }
        2 => { f__.entries.push((sdk__::cbor::Value::text("public_key"), inc__.take().unwrap())); f__.pc = 3; }
        3 => { f__.entries.push((sdk__::cbor::Value::text("threshold"), sdk__::cbor::Value::Uint(s__.threshold))); f__.pc = 4; }
        _ => return ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::Map(::core::mem::take(&mut f__.entries)))),
    } }
}

#[rustfmt::skip]
unsafe fn c_out_logos_blockchain_Pow_claim_target_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_blockchain_Pow_claim_target_t>() };
    loop { match f__.pc {
        0 => { let ::core::option::Option::Some(fv__) = f__.v.get("balance") else { d__.has_balance = false; f__.pc = 1; continue; }; d__.has_balance = true; d__.balance = sdk__::convert::out_u64(fv__)?; f__.pc = 1; }
        1 => { let fv__ = f__.v.get("public_key").ok_or_else(|| ::std::string::String::from("missing field"))?; f__.pc = 2; return ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_blockchain_Key_t, fv__, (&raw mut d__.public_key).cast(), f__.depth + 1))); }
        2 => { let fv__ = f__.v.get("threshold").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.threshold = sdk__::convert::out_u64(fv__)?; f__.pc = 3; }
        _ => return ::core::result::Result::Ok(::core::option::Option::None),
    } }
}

#[rustfmt::skip]
unsafe fn c_in_logos_blockchain_Pow_claimable_rewards_response_AR_Unavailable_t(f__: &mut sdk__::convert::InFrame, mut inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_blockchain_Pow_claimable_rewards_response_AR_Unavailable_t>() };
    loop { match f__.pc {
        0 => { f__.entries.push((sdk__::cbor::Value::text("code"), unsafe { sdk__::arena::in_text(s__.code)? })); f__.pc = 1; }
        1 => { f__.entries.push((sdk__::cbor::Value::text("reason"), unsafe { sdk__::arena::in_text(s__.reason)? })); f__.pc = 2; }
        2 => { f__.entries.push((sdk__::cbor::Value::text("status"), unsafe { sdk__::arena::in_text(s__.status)? })); f__.pc = 3; }
        _ => return ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::Map(::core::mem::take(&mut f__.entries)))),
    } }
}

#[rustfmt::skip]
unsafe fn c_out_logos_blockchain_Pow_claimable_rewards_response_AR_Unavailable_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_blockchain_Pow_claimable_rewards_response_AR_Unavailable_t>() };
    loop { match f__.pc {
        0 => { let fv__ = f__.v.get("code").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.code = sdk__::convert::out_text(a__, fv__)?; f__.pc = 1; }
        1 => { let fv__ = f__.v.get("reason").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.reason = sdk__::convert::out_text(a__, fv__)?; f__.pc = 2; }
        2 => { let fv__ = f__.v.get("status").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.status = sdk__::convert::out_text(a__, fv__)?; f__.pc = 3; }
        _ => return ::core::result::Result::Ok(::core::option::Option::None),
    } }
}

#[rustfmt::skip]
unsafe fn c_in_logos_blockchain_Pow_start_mining_response_AR_Unavailable_t(f__: &mut sdk__::convert::InFrame, mut inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_blockchain_Pow_start_mining_response_AR_Unavailable_t>() };
    loop { match f__.pc {
        0 => { f__.entries.push((sdk__::cbor::Value::text("code"), unsafe { sdk__::arena::in_text(s__.code)? })); f__.pc = 1; }
        1 => { f__.entries.push((sdk__::cbor::Value::text("reason"), unsafe { sdk__::arena::in_text(s__.reason)? })); f__.pc = 2; }
        2 => { f__.entries.push((sdk__::cbor::Value::text("status"), unsafe { sdk__::arena::in_text(s__.status)? })); f__.pc = 3; }
        _ => return ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::Map(::core::mem::take(&mut f__.entries)))),
    } }
}

#[rustfmt::skip]
unsafe fn c_out_logos_blockchain_Pow_start_mining_response_AR_Unavailable_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_blockchain_Pow_start_mining_response_AR_Unavailable_t>() };
    loop { match f__.pc {
        0 => { let fv__ = f__.v.get("code").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.code = sdk__::convert::out_text(a__, fv__)?; f__.pc = 1; }
        1 => { let fv__ = f__.v.get("reason").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.reason = sdk__::convert::out_text(a__, fv__)?; f__.pc = 2; }
        2 => { let fv__ = f__.v.get("status").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.status = sdk__::convert::out_text(a__, fv__)?; f__.pc = 3; }
        _ => return ::core::result::Result::Ok(::core::option::Option::None),
    } }
}

#[rustfmt::skip]
unsafe fn c_in_logos_blockchain_Pow_status_response_AR_Unavailable_t(f__: &mut sdk__::convert::InFrame, mut inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_blockchain_Pow_status_response_AR_Unavailable_t>() };
    loop { match f__.pc {
        0 => { f__.entries.push((sdk__::cbor::Value::text("code"), unsafe { sdk__::arena::in_text(s__.code)? })); f__.pc = 1; }
        1 => { f__.entries.push((sdk__::cbor::Value::text("reason"), unsafe { sdk__::arena::in_text(s__.reason)? })); f__.pc = 2; }
        2 => { f__.entries.push((sdk__::cbor::Value::text("status"), unsafe { sdk__::arena::in_text(s__.status)? })); f__.pc = 3; }
        _ => return ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::Map(::core::mem::take(&mut f__.entries)))),
    } }
}

#[rustfmt::skip]
unsafe fn c_out_logos_blockchain_Pow_status_response_AR_Unavailable_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_blockchain_Pow_status_response_AR_Unavailable_t>() };
    loop { match f__.pc {
        0 => { let fv__ = f__.v.get("code").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.code = sdk__::convert::out_text(a__, fv__)?; f__.pc = 1; }
        1 => { let fv__ = f__.v.get("reason").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.reason = sdk__::convert::out_text(a__, fv__)?; f__.pc = 2; }
        2 => { let fv__ = f__.v.get("status").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.status = sdk__::convert::out_text(a__, fv__)?; f__.pc = 3; }
        _ => return ::core::result::Result::Ok(::core::option::Option::None),
    } }
}

#[rustfmt::skip]
unsafe fn c_in_logos_blockchain_Pow_stop_mining_response_AR_Unavailable_t(f__: &mut sdk__::convert::InFrame, mut inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_blockchain_Pow_stop_mining_response_AR_Unavailable_t>() };
    loop { match f__.pc {
        0 => { f__.entries.push((sdk__::cbor::Value::text("code"), unsafe { sdk__::arena::in_text(s__.code)? })); f__.pc = 1; }
        1 => { f__.entries.push((sdk__::cbor::Value::text("reason"), unsafe { sdk__::arena::in_text(s__.reason)? })); f__.pc = 2; }
        2 => { f__.entries.push((sdk__::cbor::Value::text("status"), unsafe { sdk__::arena::in_text(s__.status)? })); f__.pc = 3; }
        _ => return ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::Map(::core::mem::take(&mut f__.entries)))),
    } }
}

#[rustfmt::skip]
unsafe fn c_out_logos_blockchain_Pow_stop_mining_response_AR_Unavailable_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_blockchain_Pow_stop_mining_response_AR_Unavailable_t>() };
    loop { match f__.pc {
        0 => { let fv__ = f__.v.get("code").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.code = sdk__::convert::out_text(a__, fv__)?; f__.pc = 1; }
        1 => { let fv__ = f__.v.get("reason").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.reason = sdk__::convert::out_text(a__, fv__)?; f__.pc = 2; }
        2 => { let fv__ = f__.v.get("status").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.status = sdk__::convert::out_text(a__, fv__)?; f__.pc = 3; }
        _ => return ::core::result::Result::Ok(::core::option::Option::None),
    } }
}

#[rustfmt::skip]
unsafe fn c_in_logos_blockchain_Sdp_declare_op_t(f__: &mut sdk__::convert::InFrame, mut inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_blockchain_Sdp_declare_op_t>() };
    loop { match f__.pc {
        0 => { f__.entries.push((sdk__::cbor::Value::text("kind"), unsafe { sdk__::arena::in_text(s__.kind)? })); f__.pc = 1; }
        1 => { let n__ = sdk__::arena::counted(s__.locators, s__.locators_count)?; let mut out__ = sdk__::convert::PartialArray::new(n__); for i__ in 0..n__ { let el__ = unsafe { *s__.locators.add(i__) }; out__.push(unsafe { sdk__::arena::in_text(el__)? }); } f__.entries.push((sdk__::cbor::Value::text("locators"), out__.finish())); f__.pc = 2; }
        2 => { f__.pc = 3; return ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_blockchain_Key_t, (&raw const s__.provider_id).cast(), f__.depth + 1))); }
        3 => { f__.entries.push((sdk__::cbor::Value::text("provider_id"), inc__.take().unwrap())); f__.pc = 4; }
        4 => { f__.pc = 5; return ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_blockchain_Note_id_t, (&raw const s__.service_note_id).cast(), f__.depth + 1))); }
        5 => { f__.entries.push((sdk__::cbor::Value::text("service_note_id"), inc__.take().unwrap())); f__.pc = 6; }
        6 => { f__.entries.push((sdk__::cbor::Value::text("service_type"), unsafe { sdk__::arena::in_text(s__.service_type)? })); f__.pc = 7; }
        7 => { f__.pc = 8; return ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_blockchain_Key_t, (&raw const s__.zk_id).cast(), f__.depth + 1))); }
        8 => { f__.entries.push((sdk__::cbor::Value::text("zk_id"), inc__.take().unwrap())); f__.pc = 9; }
        _ => return ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::Map(::core::mem::take(&mut f__.entries)))),
    } }
}

#[rustfmt::skip]
unsafe fn c_out_logos_blockchain_Sdp_declare_op_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_blockchain_Sdp_declare_op_t>() };
    loop { match f__.pc {
        0 => { let fv__ = f__.v.get("kind").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.kind = sdk__::convert::out_text(a__, fv__)?; f__.pc = 1; }
        1 => { let fv__ = f__.v.get("locators").ok_or_else(|| ::std::string::String::from("missing field"))?; let xs__ = fv__.as_array().ok_or_else(|| ::std::string::String::from("expected list"))?; let buf__ = a__.list::<t__::C::logos_tstr_size_1_512_t>(xs__.len())?; for (i__, x__) in xs__.iter().enumerate() { unsafe { *buf__.add(i__) = sdk__::convert::out_text(a__, x__)?; } } d__.locators = buf__.cast_const(); d__.locators_count = xs__.len(); f__.pc = 2; }
        2 => { let fv__ = f__.v.get("provider_id").ok_or_else(|| ::std::string::String::from("missing field"))?; f__.pc = 3; return ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_blockchain_Key_t, fv__, (&raw mut d__.provider_id).cast(), f__.depth + 1))); }
        3 => { let fv__ = f__.v.get("service_note_id").ok_or_else(|| ::std::string::String::from("missing field"))?; f__.pc = 4; return ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_blockchain_Note_id_t, fv__, (&raw mut d__.service_note_id).cast(), f__.depth + 1))); }
        4 => { let fv__ = f__.v.get("service_type").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.service_type = sdk__::convert::out_text(a__, fv__)?; f__.pc = 5; }
        5 => { let fv__ = f__.v.get("zk_id").ok_or_else(|| ::std::string::String::from("missing field"))?; f__.pc = 6; return ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_blockchain_Key_t, fv__, (&raw mut d__.zk_id).cast(), f__.depth + 1))); }
        _ => return ::core::result::Result::Ok(::core::option::Option::None),
    } }
}

#[rustfmt::skip]
unsafe fn c_in_logos_blockchain_Sdp_note_unlocked_t(f__: &mut sdk__::convert::InFrame, mut inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_blockchain_Sdp_note_unlocked_t>() };
    loop { match f__.pc {
        0 => { f__.pc = 1; return ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_blockchain_Hash_t, (&raw const s__.declaration_id).cast(), f__.depth + 1))); }
        1 => { f__.entries.push((sdk__::cbor::Value::text("declaration_id"), inc__.take().unwrap())); f__.pc = 2; }
        2 => { f__.entries.push((sdk__::cbor::Value::text("kind"), unsafe { sdk__::arena::in_text(s__.kind)? })); f__.pc = 3; }
        3 => { f__.pc = 4; return ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_blockchain_Note_id_t, (&raw const s__.note_id).cast(), f__.depth + 1))); }
        4 => { f__.entries.push((sdk__::cbor::Value::text("note_id"), inc__.take().unwrap())); f__.pc = 5; }
        5 => { f__.entries.push((sdk__::cbor::Value::text("service_type"), unsafe { sdk__::arena::in_text(s__.service_type)? })); f__.pc = 6; }
        _ => return ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::Map(::core::mem::take(&mut f__.entries)))),
    } }
}

#[rustfmt::skip]
unsafe fn c_out_logos_blockchain_Sdp_note_unlocked_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_blockchain_Sdp_note_unlocked_t>() };
    loop { match f__.pc {
        0 => { let fv__ = f__.v.get("declaration_id").ok_or_else(|| ::std::string::String::from("missing field"))?; f__.pc = 1; return ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_blockchain_Hash_t, fv__, (&raw mut d__.declaration_id).cast(), f__.depth + 1))); }
        1 => { let fv__ = f__.v.get("kind").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.kind = sdk__::convert::out_text(a__, fv__)?; f__.pc = 2; }
        2 => { let fv__ = f__.v.get("note_id").ok_or_else(|| ::std::string::String::from("missing field"))?; f__.pc = 3; return ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_blockchain_Note_id_t, fv__, (&raw mut d__.note_id).cast(), f__.depth + 1))); }
        3 => { let fv__ = f__.v.get("service_type").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.service_type = sdk__::convert::out_text(a__, fv__)?; f__.pc = 4; }
        _ => return ::core::result::Result::Ok(::core::option::Option::None),
    } }
}

#[rustfmt::skip]
unsafe fn c_in_logos_blockchain_Sdp_withdraw_op_t(f__: &mut sdk__::convert::InFrame, mut inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_blockchain_Sdp_withdraw_op_t>() };
    loop { match f__.pc {
        0 => { f__.pc = 1; return ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_blockchain_Hash_t, (&raw const s__.declaration_id).cast(), f__.depth + 1))); }
        1 => { f__.entries.push((sdk__::cbor::Value::text("declaration_id"), inc__.take().unwrap())); f__.pc = 2; }
        2 => { f__.entries.push((sdk__::cbor::Value::text("kind"), unsafe { sdk__::arena::in_text(s__.kind)? })); f__.pc = 3; }
        3 => { f__.entries.push((sdk__::cbor::Value::text("nonce"), sdk__::cbor::Value::Uint(s__.nonce))); f__.pc = 4; }
        _ => return ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::Map(::core::mem::take(&mut f__.entries)))),
    } }
}

#[rustfmt::skip]
unsafe fn c_out_logos_blockchain_Sdp_withdraw_op_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_blockchain_Sdp_withdraw_op_t>() };
    loop { match f__.pc {
        0 => { let fv__ = f__.v.get("declaration_id").ok_or_else(|| ::std::string::String::from("missing field"))?; f__.pc = 1; return ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_blockchain_Hash_t, fv__, (&raw mut d__.declaration_id).cast(), f__.depth + 1))); }
        1 => { let fv__ = f__.v.get("kind").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.kind = sdk__::convert::out_text(a__, fv__)?; f__.pc = 2; }
        2 => { let fv__ = f__.v.get("nonce").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.nonce = sdk__::convert::out_u64(fv__)?; f__.pc = 3; }
        _ => return ::core::result::Result::Ok(::core::option::Option::None),
    } }
}

#[rustfmt::skip]
unsafe fn c_in_logos_blockchain_Spend_status_response_AR_Declared_t(f__: &mut sdk__::convert::InFrame, mut inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_blockchain_Spend_status_response_AR_Declared_t>() };
    loop { match f__.pc {
        0 => { f__.pc = 1; return ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_blockchain_Hash_t, (&raw const s__.declaration_id).cast(), f__.depth + 1))); }
        1 => { f__.entries.push((sdk__::cbor::Value::text("declaration_id"), inc__.take().unwrap())); f__.pc = 2; }
        2 => { f__.entries.push((sdk__::cbor::Value::text("status"), unsafe { sdk__::arena::in_text(s__.status)? })); f__.pc = 3; }
        _ => return ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::Map(::core::mem::take(&mut f__.entries)))),
    } }
}

#[rustfmt::skip]
unsafe fn c_out_logos_blockchain_Spend_status_response_AR_Declared_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_blockchain_Spend_status_response_AR_Declared_t>() };
    loop { match f__.pc {
        0 => { let fv__ = f__.v.get("declaration_id").ok_or_else(|| ::std::string::String::from("missing field"))?; f__.pc = 1; return ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_blockchain_Hash_t, fv__, (&raw mut d__.declaration_id).cast(), f__.depth + 1))); }
        1 => { let fv__ = f__.v.get("status").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.status = sdk__::convert::out_text(a__, fv__)?; f__.pc = 2; }
        _ => return ::core::result::Result::Ok(::core::option::Option::None),
    } }
}

#[rustfmt::skip]
unsafe fn c_in_logos_blockchain_Spend_status_response_AR_Failed_t(f__: &mut sdk__::convert::InFrame, mut inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_blockchain_Spend_status_response_AR_Failed_t>() };
    loop { match f__.pc {
        0 => { f__.entries.push((sdk__::cbor::Value::text("code"), unsafe { sdk__::arena::in_text(s__.code)? })); f__.pc = 1; }
        1 => { f__.entries.push((sdk__::cbor::Value::text("status"), unsafe { sdk__::arena::in_text(s__.status)? })); f__.pc = 2; }
        _ => return ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::Map(::core::mem::take(&mut f__.entries)))),
    } }
}

#[rustfmt::skip]
unsafe fn c_out_logos_blockchain_Spend_status_response_AR_Failed_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_blockchain_Spend_status_response_AR_Failed_t>() };
    loop { match f__.pc {
        0 => { let fv__ = f__.v.get("code").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.code = sdk__::convert::out_text(a__, fv__)?; f__.pc = 1; }
        1 => { let fv__ = f__.v.get("status").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.status = sdk__::convert::out_text(a__, fv__)?; f__.pc = 2; }
        _ => return ::core::result::Result::Ok(::core::option::Option::None),
    } }
}

#[rustfmt::skip]
unsafe fn c_in_logos_blockchain_Spend_status_response_AR_Included_t(f__: &mut sdk__::convert::InFrame, mut inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_blockchain_Spend_status_response_AR_Included_t>() };
    loop { match f__.pc {
        0 => { f__.pc = 1; return ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_blockchain_Header_id_t, (&raw const s__.header_id).cast(), f__.depth + 1))); }
        1 => { f__.entries.push((sdk__::cbor::Value::text("header_id"), inc__.take().unwrap())); f__.pc = 2; }
        2 => { f__.entries.push((sdk__::cbor::Value::text("slot"), sdk__::cbor::Value::Uint(s__.slot))); f__.pc = 3; }
        3 => { f__.entries.push((sdk__::cbor::Value::text("status"), unsafe { sdk__::arena::in_text(s__.status)? })); f__.pc = 4; }
        4 => { f__.pc = 5; return ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_blockchain_Hash_t, (&raw const s__.tx_hash).cast(), f__.depth + 1))); }
        5 => { f__.entries.push((sdk__::cbor::Value::text("tx_hash"), inc__.take().unwrap())); f__.pc = 6; }
        _ => return ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::Map(::core::mem::take(&mut f__.entries)))),
    } }
}

#[rustfmt::skip]
unsafe fn c_out_logos_blockchain_Spend_status_response_AR_Included_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_blockchain_Spend_status_response_AR_Included_t>() };
    loop { match f__.pc {
        0 => { let fv__ = f__.v.get("header_id").ok_or_else(|| ::std::string::String::from("missing field"))?; f__.pc = 1; return ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_blockchain_Header_id_t, fv__, (&raw mut d__.header_id).cast(), f__.depth + 1))); }
        1 => { let fv__ = f__.v.get("slot").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.slot = sdk__::convert::out_u64(fv__)?; f__.pc = 2; }
        2 => { let fv__ = f__.v.get("status").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.status = sdk__::convert::out_text(a__, fv__)?; f__.pc = 3; }
        3 => { let fv__ = f__.v.get("tx_hash").ok_or_else(|| ::std::string::String::from("missing field"))?; f__.pc = 4; return ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_blockchain_Hash_t, fv__, (&raw mut d__.tx_hash).cast(), f__.depth + 1))); }
        _ => return ::core::result::Result::Ok(::core::option::Option::None),
    } }
}

#[rustfmt::skip]
unsafe fn c_in_logos_blockchain_Spend_status_response_AR_Submitted_t(f__: &mut sdk__::convert::InFrame, mut inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_blockchain_Spend_status_response_AR_Submitted_t>() };
    loop { match f__.pc {
        0 => { f__.entries.push((sdk__::cbor::Value::text("status"), unsafe { sdk__::arena::in_text(s__.status)? })); f__.pc = 1; }
        1 => { f__.pc = 2; return ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_blockchain_Hash_t, (&raw const s__.tx_hash).cast(), f__.depth + 1))); }
        2 => { f__.entries.push((sdk__::cbor::Value::text("tx_hash"), inc__.take().unwrap())); f__.pc = 3; }
        _ => return ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::Map(::core::mem::take(&mut f__.entries)))),
    } }
}

#[rustfmt::skip]
unsafe fn c_out_logos_blockchain_Spend_status_response_AR_Submitted_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_blockchain_Spend_status_response_AR_Submitted_t>() };
    loop { match f__.pc {
        0 => { let fv__ = f__.v.get("status").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.status = sdk__::convert::out_text(a__, fv__)?; f__.pc = 1; }
        1 => { let fv__ = f__.v.get("tx_hash").ok_or_else(|| ::std::string::String::from("missing field"))?; f__.pc = 2; return ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_blockchain_Hash_t, fv__, (&raw mut d__.tx_hash).cast(), f__.depth + 1))); }
        _ => return ::core::result::Result::Ok(::core::option::Option::None),
    } }
}

#[rustfmt::skip]
unsafe fn c_in_logos_blockchain_Spend_status_response_AR_Unavailable_t(f__: &mut sdk__::convert::InFrame, mut inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_blockchain_Spend_status_response_AR_Unavailable_t>() };
    loop { match f__.pc {
        0 => { f__.entries.push((sdk__::cbor::Value::text("code"), unsafe { sdk__::arena::in_text(s__.code)? })); f__.pc = 1; }
        1 => { f__.entries.push((sdk__::cbor::Value::text("reason"), unsafe { sdk__::arena::in_text(s__.reason)? })); f__.pc = 2; }
        2 => { f__.entries.push((sdk__::cbor::Value::text("status"), unsafe { sdk__::arena::in_text(s__.status)? })); f__.pc = 3; }
        _ => return ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::Map(::core::mem::take(&mut f__.entries)))),
    } }
}

#[rustfmt::skip]
unsafe fn c_out_logos_blockchain_Spend_status_response_AR_Unavailable_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_blockchain_Spend_status_response_AR_Unavailable_t>() };
    loop { match f__.pc {
        0 => { let fv__ = f__.v.get("code").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.code = sdk__::convert::out_text(a__, fv__)?; f__.pc = 1; }
        1 => { let fv__ = f__.v.get("reason").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.reason = sdk__::convert::out_text(a__, fv__)?; f__.pc = 2; }
        2 => { let fv__ = f__.v.get("status").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.status = sdk__::convert::out_text(a__, fv__)?; f__.pc = 3; }
        _ => return ::core::result::Result::Ok(::core::option::Option::None),
    } }
}

#[rustfmt::skip]
unsafe fn c_in_logos_blockchain_Spend_status_response_AR_Withdrawn_t(f__: &mut sdk__::convert::InFrame, mut inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_blockchain_Spend_status_response_AR_Withdrawn_t>() };
    loop { match f__.pc {
        0 => { f__.entries.push((sdk__::cbor::Value::text("status"), unsafe { sdk__::arena::in_text(s__.status)? })); f__.pc = 1; }
        1 => { f__.pc = 2; return ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_blockchain_Hash_t, (&raw const s__.tx_hash).cast(), f__.depth + 1))); }
        2 => { f__.entries.push((sdk__::cbor::Value::text("tx_hash"), inc__.take().unwrap())); f__.pc = 3; }
        3 => { f__.entries.push((sdk__::cbor::Value::text("unlocks_at_epoch"), sdk__::cbor::Value::Uint(u64::from(s__.unlocks_at_epoch)))); f__.pc = 4; }
        _ => return ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::Map(::core::mem::take(&mut f__.entries)))),
    } }
}

#[rustfmt::skip]
unsafe fn c_out_logos_blockchain_Spend_status_response_AR_Withdrawn_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_blockchain_Spend_status_response_AR_Withdrawn_t>() };
    loop { match f__.pc {
        0 => { let fv__ = f__.v.get("status").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.status = sdk__::convert::out_text(a__, fv__)?; f__.pc = 1; }
        1 => { let fv__ = f__.v.get("tx_hash").ok_or_else(|| ::std::string::String::from("missing field"))?; f__.pc = 2; return ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_blockchain_Hash_t, fv__, (&raw mut d__.tx_hash).cast(), f__.depth + 1))); }
        2 => { let fv__ = f__.v.get("unlocks_at_epoch").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.unlocks_at_epoch = sdk__::convert::out_u32(fv__)?; f__.pc = 3; }
        _ => return ::core::result::Result::Ok(::core::option::Option::None),
    } }
}

#[rustfmt::skip]
unsafe fn c_in_logos_blockchain_Submit_signed_transaction_response_AR_Submitted_t(f__: &mut sdk__::convert::InFrame, mut inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_blockchain_Submit_signed_transaction_response_AR_Submitted_t>() };
    loop { match f__.pc {
        0 => { f__.entries.push((sdk__::cbor::Value::text("status"), unsafe { sdk__::arena::in_text(s__.status)? })); f__.pc = 1; }
        1 => { f__.pc = 2; return ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_blockchain_Hash_t, (&raw const s__.tx_hash).cast(), f__.depth + 1))); }
        2 => { f__.entries.push((sdk__::cbor::Value::text("tx_hash"), inc__.take().unwrap())); f__.pc = 3; }
        _ => return ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::Map(::core::mem::take(&mut f__.entries)))),
    } }
}

#[rustfmt::skip]
unsafe fn c_out_logos_blockchain_Submit_signed_transaction_response_AR_Submitted_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_blockchain_Submit_signed_transaction_response_AR_Submitted_t>() };
    loop { match f__.pc {
        0 => { let fv__ = f__.v.get("status").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.status = sdk__::convert::out_text(a__, fv__)?; f__.pc = 1; }
        1 => { let fv__ = f__.v.get("tx_hash").ok_or_else(|| ::std::string::String::from("missing field"))?; f__.pc = 2; return ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_blockchain_Hash_t, fv__, (&raw mut d__.tx_hash).cast(), f__.depth + 1))); }
        _ => return ::core::result::Result::Ok(::core::option::Option::None),
    } }
}

#[rustfmt::skip]
unsafe fn c_in_logos_blockchain_Submit_signed_transaction_response_AR_Unavailable_t(f__: &mut sdk__::convert::InFrame, mut inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_blockchain_Submit_signed_transaction_response_AR_Unavailable_t>() };
    loop { match f__.pc {
        0 => { f__.entries.push((sdk__::cbor::Value::text("code"), unsafe { sdk__::arena::in_text(s__.code)? })); f__.pc = 1; }
        1 => { f__.entries.push((sdk__::cbor::Value::text("reason"), unsafe { sdk__::arena::in_text(s__.reason)? })); f__.pc = 2; }
        2 => { f__.entries.push((sdk__::cbor::Value::text("status"), unsafe { sdk__::arena::in_text(s__.status)? })); f__.pc = 3; }
        _ => return ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::Map(::core::mem::take(&mut f__.entries)))),
    } }
}

#[rustfmt::skip]
unsafe fn c_out_logos_blockchain_Submit_signed_transaction_response_AR_Unavailable_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_blockchain_Submit_signed_transaction_response_AR_Unavailable_t>() };
    loop { match f__.pc {
        0 => { let fv__ = f__.v.get("code").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.code = sdk__::convert::out_text(a__, fv__)?; f__.pc = 1; }
        1 => { let fv__ = f__.v.get("reason").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.reason = sdk__::convert::out_text(a__, fv__)?; f__.pc = 2; }
        2 => { let fv__ = f__.v.get("status").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.status = sdk__::convert::out_text(a__, fv__)?; f__.pc = 3; }
        _ => return ::core::result::Result::Ok(::core::option::Option::None),
    } }
}

#[rustfmt::skip]
unsafe fn c_in_logos_blockchain_Time_info_response_AR_Ok_t(f__: &mut sdk__::convert::InFrame, mut inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_blockchain_Time_info_response_AR_Ok_t>() };
    loop { match f__.pc {
        0 => { f__.entries.push((sdk__::cbor::Value::text("current_epoch"), sdk__::cbor::Value::Uint(u64::from(s__.current_epoch)))); f__.pc = 1; }
        1 => { f__.entries.push((sdk__::cbor::Value::text("current_slot"), sdk__::cbor::Value::Uint(s__.current_slot))); f__.pc = 2; }
        2 => { let n__ = sdk__::arena::counted(s__.eras, s__.eras_count)?; if n__ == 0 { f__.entries.push((sdk__::cbor::Value::text("eras"), sdk__::cbor::Value::Array(::std::vec::Vec::new()))); f__.pc = 4; } else { f__.list = ::std::vec::Vec::with_capacity(n__); f__.i = 1; f__.pc = 3; return ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_blockchain_Era_timing_t, s__.eras.cast(), f__.depth + 2))); } }
        3 => { if let ::core::option::Option::Some(v__) = inc__.take() { f__.list.push(v__); } if f__.i < s__.eras_count { let idx__ = f__.i; f__.i += 1; return ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_blockchain_Era_timing_t, unsafe { s__.eras.add(idx__) }.cast(), f__.depth + 2))); } f__.entries.push((sdk__::cbor::Value::text("eras"), sdk__::cbor::Value::Array(::core::mem::take(&mut f__.list)))); f__.pc = 4; }
        4 => { f__.entries.push((sdk__::cbor::Value::text("genesis_time"), sdk__::convert::in_signed(s__.genesis_time))); f__.pc = 5; }
        5 => { f__.entries.push((sdk__::cbor::Value::text("status"), unsafe { sdk__::arena::in_text(s__.status)? })); f__.pc = 6; }
        _ => return ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::Map(::core::mem::take(&mut f__.entries)))),
    } }
}

#[rustfmt::skip]
unsafe fn c_out_logos_blockchain_Time_info_response_AR_Ok_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_blockchain_Time_info_response_AR_Ok_t>() };
    loop { match f__.pc {
        0 => { let fv__ = f__.v.get("current_epoch").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.current_epoch = sdk__::convert::out_u32(fv__)?; f__.pc = 1; }
        1 => { let fv__ = f__.v.get("current_slot").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.current_slot = sdk__::convert::out_u64(fv__)?; f__.pc = 2; }
        2 => { let fv__ = f__.v.get("eras").ok_or_else(|| ::std::string::String::from("missing field"))?; let xs__ = fv__.as_array().ok_or_else(|| ::std::string::String::from("expected list"))?; let buf__ = a__.list::<t__::C::logos_blockchain_Era_timing_t>(xs__.len())?; d__.eras = buf__.cast_const(); d__.eras_count = xs__.len(); if xs__.is_empty() { f__.pc = 4; } else { f__.list_dst = buf__.cast(); f__.i = 1; f__.pc = 3; return ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_blockchain_Era_timing_t, &xs__[0], buf__.cast(), f__.depth + 2))); } }
        3 => { let xs__ = f__.v.get("eras").and_then(sdk__::cbor::Value::as_array).ok_or_else(|| ::std::string::String::from("expected list"))?; if f__.i < xs__.len() { let idx__ = f__.i; f__.i += 1; let dst__ = unsafe { f__.list_dst.cast::<t__::C::logos_blockchain_Era_timing_t>().add(idx__) }; return ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_blockchain_Era_timing_t, &xs__[idx__], dst__.cast(), f__.depth + 2))); } f__.pc = 4; }
        4 => { let fv__ = f__.v.get("genesis_time").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.genesis_time = sdk__::convert::out_i64(fv__)?; f__.pc = 5; }
        5 => { let fv__ = f__.v.get("status").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.status = sdk__::convert::out_text(a__, fv__)?; f__.pc = 6; }
        _ => return ::core::result::Result::Ok(::core::option::Option::None),
    } }
}

#[rustfmt::skip]
unsafe fn c_in_logos_blockchain_Time_info_response_AR_Unavailable_t(f__: &mut sdk__::convert::InFrame, mut inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_blockchain_Time_info_response_AR_Unavailable_t>() };
    loop { match f__.pc {
        0 => { f__.entries.push((sdk__::cbor::Value::text("code"), unsafe { sdk__::arena::in_text(s__.code)? })); f__.pc = 1; }
        1 => { f__.entries.push((sdk__::cbor::Value::text("reason"), unsafe { sdk__::arena::in_text(s__.reason)? })); f__.pc = 2; }
        2 => { f__.entries.push((sdk__::cbor::Value::text("status"), unsafe { sdk__::arena::in_text(s__.status)? })); f__.pc = 3; }
        _ => return ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::Map(::core::mem::take(&mut f__.entries)))),
    } }
}

#[rustfmt::skip]
unsafe fn c_out_logos_blockchain_Time_info_response_AR_Unavailable_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_blockchain_Time_info_response_AR_Unavailable_t>() };
    loop { match f__.pc {
        0 => { let fv__ = f__.v.get("code").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.code = sdk__::convert::out_text(a__, fv__)?; f__.pc = 1; }
        1 => { let fv__ = f__.v.get("reason").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.reason = sdk__::convert::out_text(a__, fv__)?; f__.pc = 2; }
        2 => { let fv__ = f__.v.get("status").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.status = sdk__::convert::out_text(a__, fv__)?; f__.pc = 3; }
        _ => return ::core::result::Result::Ok(::core::option::Option::None),
    } }
}

#[rustfmt::skip]
unsafe fn c_in_logos_blockchain_Transaction_response_AR_Unavailable_t(f__: &mut sdk__::convert::InFrame, mut inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_blockchain_Transaction_response_AR_Unavailable_t>() };
    loop { match f__.pc {
        0 => { f__.entries.push((sdk__::cbor::Value::text("code"), unsafe { sdk__::arena::in_text(s__.code)? })); f__.pc = 1; }
        1 => { f__.entries.push((sdk__::cbor::Value::text("reason"), unsafe { sdk__::arena::in_text(s__.reason)? })); f__.pc = 2; }
        2 => { f__.entries.push((sdk__::cbor::Value::text("status"), unsafe { sdk__::arena::in_text(s__.status)? })); f__.pc = 3; }
        _ => return ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::Map(::core::mem::take(&mut f__.entries)))),
    } }
}

#[rustfmt::skip]
unsafe fn c_out_logos_blockchain_Transaction_response_AR_Unavailable_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_blockchain_Transaction_response_AR_Unavailable_t>() };
    loop { match f__.pc {
        0 => { let fv__ = f__.v.get("code").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.code = sdk__::convert::out_text(a__, fv__)?; f__.pc = 1; }
        1 => { let fv__ = f__.v.get("reason").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.reason = sdk__::convert::out_text(a__, fv__)?; f__.pc = 2; }
        2 => { let fv__ = f__.v.get("status").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.status = sdk__::convert::out_text(a__, fv__)?; f__.pc = 3; }
        _ => return ::core::result::Result::Ok(::core::option::Option::None),
    } }
}

#[rustfmt::skip]
unsafe fn c_in_logos_blockchain_Transfer_funds_response_AR_Submitted_t(f__: &mut sdk__::convert::InFrame, mut inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_blockchain_Transfer_funds_response_AR_Submitted_t>() };
    loop { match f__.pc {
        0 => { f__.entries.push((sdk__::cbor::Value::text("status"), unsafe { sdk__::arena::in_text(s__.status)? })); f__.pc = 1; }
        1 => { f__.pc = 2; return ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_blockchain_Hash_t, (&raw const s__.tx_hash).cast(), f__.depth + 1))); }
        2 => { f__.entries.push((sdk__::cbor::Value::text("tx_hash"), inc__.take().unwrap())); f__.pc = 3; }
        _ => return ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::Map(::core::mem::take(&mut f__.entries)))),
    } }
}

#[rustfmt::skip]
unsafe fn c_out_logos_blockchain_Transfer_funds_response_AR_Submitted_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_blockchain_Transfer_funds_response_AR_Submitted_t>() };
    loop { match f__.pc {
        0 => { let fv__ = f__.v.get("status").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.status = sdk__::convert::out_text(a__, fv__)?; f__.pc = 1; }
        1 => { let fv__ = f__.v.get("tx_hash").ok_or_else(|| ::std::string::String::from("missing field"))?; f__.pc = 2; return ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_blockchain_Hash_t, fv__, (&raw mut d__.tx_hash).cast(), f__.depth + 1))); }
        _ => return ::core::result::Result::Ok(::core::option::Option::None),
    } }
}

#[rustfmt::skip]
unsafe fn c_in_logos_blockchain_Transfer_funds_response_AR_Unavailable_t(f__: &mut sdk__::convert::InFrame, mut inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_blockchain_Transfer_funds_response_AR_Unavailable_t>() };
    loop { match f__.pc {
        0 => { f__.entries.push((sdk__::cbor::Value::text("code"), unsafe { sdk__::arena::in_text(s__.code)? })); f__.pc = 1; }
        1 => { f__.entries.push((sdk__::cbor::Value::text("reason"), unsafe { sdk__::arena::in_text(s__.reason)? })); f__.pc = 2; }
        2 => { f__.entries.push((sdk__::cbor::Value::text("status"), unsafe { sdk__::arena::in_text(s__.status)? })); f__.pc = 3; }
        _ => return ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::Map(::core::mem::take(&mut f__.entries)))),
    } }
}

#[rustfmt::skip]
unsafe fn c_out_logos_blockchain_Transfer_funds_response_AR_Unavailable_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_blockchain_Transfer_funds_response_AR_Unavailable_t>() };
    loop { match f__.pc {
        0 => { let fv__ = f__.v.get("code").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.code = sdk__::convert::out_text(a__, fv__)?; f__.pc = 1; }
        1 => { let fv__ = f__.v.get("reason").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.reason = sdk__::convert::out_text(a__, fv__)?; f__.pc = 2; }
        2 => { let fv__ = f__.v.get("status").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.status = sdk__::convert::out_text(a__, fv__)?; f__.pc = 3; }
        _ => return ::core::result::Result::Ok(::core::option::Option::None),
    } }
}

#[rustfmt::skip]
unsafe fn c_in_logos_blockchain_Wallet_fund_tx_response_AR_Unavailable_t(f__: &mut sdk__::convert::InFrame, mut inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_blockchain_Wallet_fund_tx_response_AR_Unavailable_t>() };
    loop { match f__.pc {
        0 => { f__.entries.push((sdk__::cbor::Value::text("code"), unsafe { sdk__::arena::in_text(s__.code)? })); f__.pc = 1; }
        1 => { f__.entries.push((sdk__::cbor::Value::text("reason"), unsafe { sdk__::arena::in_text(s__.reason)? })); f__.pc = 2; }
        2 => { f__.entries.push((sdk__::cbor::Value::text("status"), unsafe { sdk__::arena::in_text(s__.status)? })); f__.pc = 3; }
        _ => return ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::Map(::core::mem::take(&mut f__.entries)))),
    } }
}

#[rustfmt::skip]
unsafe fn c_out_logos_blockchain_Wallet_fund_tx_response_AR_Unavailable_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_blockchain_Wallet_fund_tx_response_AR_Unavailable_t>() };
    loop { match f__.pc {
        0 => { let fv__ = f__.v.get("code").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.code = sdk__::convert::out_text(a__, fv__)?; f__.pc = 1; }
        1 => { let fv__ = f__.v.get("reason").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.reason = sdk__::convert::out_text(a__, fv__)?; f__.pc = 2; }
        2 => { let fv__ = f__.v.get("status").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.status = sdk__::convert::out_text(a__, fv__)?; f__.pc = 3; }
        _ => return ::core::result::Result::Ok(::core::option::Option::None),
    } }
}

#[rustfmt::skip]
unsafe fn c_in_logos_blockchain_Wallet_note_t(f__: &mut sdk__::convert::InFrame, mut inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_blockchain_Wallet_note_t>() };
    loop { match f__.pc {
        0 => { f__.pc = 1; return ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_blockchain_Note_id_t, (&raw const s__.id).cast(), f__.depth + 1))); }
        1 => { f__.entries.push((sdk__::cbor::Value::text("id"), inc__.take().unwrap())); f__.pc = 2; }
        2 => { f__.entries.push((sdk__::cbor::Value::text("value"), sdk__::cbor::Value::Uint(s__.value))); f__.pc = 3; }
        _ => return ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::Map(::core::mem::take(&mut f__.entries)))),
    } }
}

#[rustfmt::skip]
unsafe fn c_out_logos_blockchain_Wallet_note_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_blockchain_Wallet_note_t>() };
    loop { match f__.pc {
        0 => { let fv__ = f__.v.get("id").ok_or_else(|| ::std::string::String::from("missing field"))?; f__.pc = 1; return ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_blockchain_Note_id_t, fv__, (&raw mut d__.id).cast(), f__.depth + 1))); }
        1 => { let fv__ = f__.v.get("value").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.value = sdk__::convert::out_u64(fv__)?; f__.pc = 2; }
        _ => return ::core::result::Result::Ok(::core::option::Option::None),
    } }
}

#[rustfmt::skip]
unsafe fn c_in_logos_blockchain_Wallet_notes_response_AR_Unavailable_t(f__: &mut sdk__::convert::InFrame, mut inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_blockchain_Wallet_notes_response_AR_Unavailable_t>() };
    loop { match f__.pc {
        0 => { f__.entries.push((sdk__::cbor::Value::text("code"), unsafe { sdk__::arena::in_text(s__.code)? })); f__.pc = 1; }
        1 => { f__.entries.push((sdk__::cbor::Value::text("reason"), unsafe { sdk__::arena::in_text(s__.reason)? })); f__.pc = 2; }
        2 => { f__.entries.push((sdk__::cbor::Value::text("status"), unsafe { sdk__::arena::in_text(s__.status)? })); f__.pc = 3; }
        _ => return ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::Map(::core::mem::take(&mut f__.entries)))),
    } }
}

#[rustfmt::skip]
unsafe fn c_out_logos_blockchain_Wallet_notes_response_AR_Unavailable_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_blockchain_Wallet_notes_response_AR_Unavailable_t>() };
    loop { match f__.pc {
        0 => { let fv__ = f__.v.get("code").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.code = sdk__::convert::out_text(a__, fv__)?; f__.pc = 1; }
        1 => { let fv__ = f__.v.get("reason").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.reason = sdk__::convert::out_text(a__, fv__)?; f__.pc = 2; }
        2 => { let fv__ = f__.v.get("status").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.status = sdk__::convert::out_text(a__, fv__)?; f__.pc = 3; }
        _ => return ::core::result::Result::Ok(::core::option::Option::None),
    } }
}

#[rustfmt::skip]
unsafe fn c_in_logos_blockchain_Zk_and_ed25519_proof_t(f__: &mut sdk__::convert::InFrame, mut inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_blockchain_Zk_and_ed25519_proof_t>() };
    loop { match f__.pc {
        0 => { f__.pc = 1; return ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_blockchain_Signature_t, (&raw const s__.ed25519_signature).cast(), f__.depth + 1))); }
        1 => { f__.entries.push((sdk__::cbor::Value::text("ed25519_signature"), inc__.take().unwrap())); f__.pc = 2; }
        2 => { f__.entries.push((sdk__::cbor::Value::text("kind"), unsafe { sdk__::arena::in_text(s__.kind)? })); f__.pc = 3; }
        3 => { f__.pc = 4; return ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_blockchain_Groth16_proof_t, (&raw const s__.zk_signature).cast(), f__.depth + 1))); }
        4 => { f__.entries.push((sdk__::cbor::Value::text("zk_signature"), inc__.take().unwrap())); f__.pc = 5; }
        _ => return ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::Map(::core::mem::take(&mut f__.entries)))),
    } }
}

#[rustfmt::skip]
unsafe fn c_out_logos_blockchain_Zk_and_ed25519_proof_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_blockchain_Zk_and_ed25519_proof_t>() };
    loop { match f__.pc {
        0 => { let fv__ = f__.v.get("ed25519_signature").ok_or_else(|| ::std::string::String::from("missing field"))?; f__.pc = 1; return ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_blockchain_Signature_t, fv__, (&raw mut d__.ed25519_signature).cast(), f__.depth + 1))); }
        1 => { let fv__ = f__.v.get("kind").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.kind = sdk__::convert::out_text(a__, fv__)?; f__.pc = 2; }
        2 => { let fv__ = f__.v.get("zk_signature").ok_or_else(|| ::std::string::String::from("missing field"))?; f__.pc = 3; return ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_blockchain_Groth16_proof_t, fv__, (&raw mut d__.zk_signature).cast(), f__.depth + 1))); }
        _ => return ::core::result::Result::Ok(::core::option::Option::None),
    } }
}

#[rustfmt::skip]
unsafe fn c_in_logos_blockchain_Zk_proof_t(f__: &mut sdk__::convert::InFrame, mut inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_blockchain_Zk_proof_t>() };
    loop { match f__.pc {
        0 => { f__.entries.push((sdk__::cbor::Value::text("kind"), unsafe { sdk__::arena::in_text(s__.kind)? })); f__.pc = 1; }
        1 => { f__.pc = 2; return ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_blockchain_Groth16_proof_t, (&raw const s__.signature).cast(), f__.depth + 1))); }
        2 => { f__.entries.push((sdk__::cbor::Value::text("signature"), inc__.take().unwrap())); f__.pc = 3; }
        _ => return ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::Map(::core::mem::take(&mut f__.entries)))),
    } }
}

#[rustfmt::skip]
unsafe fn c_out_logos_blockchain_Zk_proof_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_blockchain_Zk_proof_t>() };
    loop { match f__.pc {
        0 => { let fv__ = f__.v.get("kind").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.kind = sdk__::convert::out_text(a__, fv__)?; f__.pc = 1; }
        1 => { let fv__ = f__.v.get("signature").ok_or_else(|| ::std::string::String::from("missing field"))?; f__.pc = 2; return ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_blockchain_Groth16_proof_t, fv__, (&raw mut d__.signature).cast(), f__.depth + 1))); }
        _ => return ::core::result::Result::Ok(::core::option::Option::None),
    } }
}

#[rustfmt::skip]
unsafe fn c_in_logos_lcn_NS_metrics_source_Failure_t(f__: &mut sdk__::convert::InFrame, mut inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_lcn_NS_metrics_source_Failure_t>() };
    loop { match f__.pc {
        0 => { f__.pc = 1; return ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_lcn_NS_metrics_source_Failure_Code_t, (&raw const s__.code).cast(), f__.depth + 1))); }
        1 => { f__.entries.push((sdk__::cbor::Value::text("code"), inc__.take().unwrap())); f__.pc = 2; }
        2 => { if !s__.has_detail { f__.pc = 3; continue; } f__.entries.push((sdk__::cbor::Value::text("detail"), unsafe { sdk__::arena::in_text(s__.detail)? })); f__.pc = 3; }
        _ => return ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::Map(::core::mem::take(&mut f__.entries)))),
    } }
}

#[rustfmt::skip]
unsafe fn c_out_logos_lcn_NS_metrics_source_Failure_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_lcn_NS_metrics_source_Failure_t>() };
    loop { match f__.pc {
        0 => { let fv__ = f__.v.get("code").ok_or_else(|| ::std::string::String::from("missing field"))?; f__.pc = 1; return ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_lcn_NS_metrics_source_Failure_Code_t, fv__, (&raw mut d__.code).cast(), f__.depth + 1))); }
        1 => { let ::core::option::Option::Some(fv__) = f__.v.get("detail") else { d__.has_detail = false; f__.pc = 2; continue; }; d__.has_detail = true; d__.detail = sdk__::convert::out_text(a__, fv__)?; f__.pc = 2; }
        _ => return ::core::result::Result::Ok(::core::option::Option::None),
    } }
}

#[rustfmt::skip]
unsafe fn c_in_logos_lcn_NS_metrics_source_Metric_t(f__: &mut sdk__::convert::InFrame, mut inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_lcn_NS_metrics_source_Metric_t>() };
    loop { match f__.pc {
        0 => { f__.entries.push((sdk__::cbor::Value::text("help"), unsafe { sdk__::arena::in_text(s__.help)? })); f__.pc = 1; }
        1 => { f__.pc = 2; return ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_lcn_NS_metrics_source_Metric_kind_t, (&raw const s__.kind).cast(), f__.depth + 1))); }
        2 => { f__.entries.push((sdk__::cbor::Value::text("kind"), inc__.take().unwrap())); f__.pc = 3; }
        3 => { let n__ = sdk__::arena::counted(s__.labels, s__.labels_count)?; if n__ == 0 { f__.entries.push((sdk__::cbor::Value::text("labels"), sdk__::cbor::Value::Array(::std::vec::Vec::new()))); f__.pc = 5; } else { f__.list = ::std::vec::Vec::with_capacity(n__); f__.i = 1; f__.pc = 4; return ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_lcn_NS_metrics_source_Label_t, s__.labels.cast(), f__.depth + 2))); } }
        4 => { if let ::core::option::Option::Some(v__) = inc__.take() { f__.list.push(v__); } if f__.i < s__.labels_count { let idx__ = f__.i; f__.i += 1; return ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_lcn_NS_metrics_source_Label_t, unsafe { s__.labels.add(idx__) }.cast(), f__.depth + 2))); } f__.entries.push((sdk__::cbor::Value::text("labels"), sdk__::cbor::Value::Array(::core::mem::take(&mut f__.list)))); f__.pc = 5; }
        5 => { f__.entries.push((sdk__::cbor::Value::text("name"), unsafe { sdk__::arena::in_text(s__.name)? })); f__.pc = 6; }
        6 => { f__.entries.push((sdk__::cbor::Value::text("value"), unsafe { sdk__::arena::in_text(s__.value)? })); f__.pc = 7; }
        _ => return ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::Map(::core::mem::take(&mut f__.entries)))),
    } }
}

#[rustfmt::skip]
unsafe fn c_out_logos_lcn_NS_metrics_source_Metric_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_lcn_NS_metrics_source_Metric_t>() };
    loop { match f__.pc {
        0 => { let fv__ = f__.v.get("help").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.help = sdk__::convert::out_text(a__, fv__)?; f__.pc = 1; }
        1 => { let fv__ = f__.v.get("kind").ok_or_else(|| ::std::string::String::from("missing field"))?; f__.pc = 2; return ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_lcn_NS_metrics_source_Metric_kind_t, fv__, (&raw mut d__.kind).cast(), f__.depth + 1))); }
        2 => { let fv__ = f__.v.get("labels").ok_or_else(|| ::std::string::String::from("missing field"))?; let xs__ = fv__.as_array().ok_or_else(|| ::std::string::String::from("expected list"))?; let buf__ = a__.list::<t__::C::logos_lcn_NS_metrics_source_Label_t>(xs__.len())?; d__.labels = buf__.cast_const(); d__.labels_count = xs__.len(); if xs__.is_empty() { f__.pc = 4; } else { f__.list_dst = buf__.cast(); f__.i = 1; f__.pc = 3; return ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_lcn_NS_metrics_source_Label_t, &xs__[0], buf__.cast(), f__.depth + 2))); } }
        3 => { let xs__ = f__.v.get("labels").and_then(sdk__::cbor::Value::as_array).ok_or_else(|| ::std::string::String::from("expected list"))?; if f__.i < xs__.len() { let idx__ = f__.i; f__.i += 1; let dst__ = unsafe { f__.list_dst.cast::<t__::C::logos_lcn_NS_metrics_source_Label_t>().add(idx__) }; return ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_lcn_NS_metrics_source_Label_t, &xs__[idx__], dst__.cast(), f__.depth + 2))); } f__.pc = 4; }
        4 => { let fv__ = f__.v.get("name").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.name = sdk__::convert::out_text(a__, fv__)?; f__.pc = 5; }
        5 => { let fv__ = f__.v.get("value").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.value = sdk__::convert::out_text(a__, fv__)?; f__.pc = 6; }
        _ => return ::core::result::Result::Ok(::core::option::Option::None),
    } }
}

#[rustfmt::skip]
unsafe fn c_in_logos_blockchain_Add_placed_key_response_t(f__: &mut sdk__::convert::InFrame, inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    if f__.pc == 1 { return ::core::result::Result::Ok(sdk__::convert::InAction::Done(inc__.unwrap())); }
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_blockchain_Add_placed_key_response_t>() };
    match s__.kind {
        0 => { f__.pc = 1; ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_blockchain_Add_placed_key_response_AR_Next_start_ok_t, (unsafe { &raw const s__.value.arm_Next_start_ok }).cast(), f__.depth + 1))) }
        1 => { f__.pc = 1; ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_blockchain_Add_placed_key_response_AR_Unavailable_t, (unsafe { &raw const s__.value.arm_Unavailable }).cast(), f__.depth + 1))) }
        k__ => ::core::result::Result::Err(::std::format!("invalid discriminant {k__} for logos_blockchain_Add_placed_key_response_t")),
    }
}

#[rustfmt::skip]
unsafe fn c_out_logos_blockchain_Add_placed_key_response_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    if f__.pc == 1 { return ::core::result::Result::Ok(::core::option::Option::None); }
    f__.pc = 1;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_blockchain_Add_placed_key_response_t>() };
    let arm__ = sdk__::schema::select_arm(<t__::blockchain::AddPlacedKeyResponse as sdk__::typed::Typed>::schema(), f__.v).ok_or_else(|| ::std::string::String::from("no matching choice arm"))?;
    match arm__ {
        1 => { d__.kind = 0; ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_blockchain_Add_placed_key_response_AR_Next_start_ok_t, f__.v, (unsafe { &raw mut d__.value.arm_Next_start_ok }).cast(), f__.depth + 1))) }
        0 => { d__.kind = 1; ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_blockchain_Add_placed_key_response_AR_Unavailable_t, f__.v, (unsafe { &raw mut d__.value.arm_Unavailable }).cast(), f__.depth + 1))) }
        _ => ::core::result::Result::Err(::std::string::String::from("unexpected choice arm")),
    }
}

#[rustfmt::skip]
unsafe fn c_in_logos_blockchain_Balance_response_t(f__: &mut sdk__::convert::InFrame, inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    if f__.pc == 1 { return ::core::result::Result::Ok(sdk__::convert::InAction::Done(inc__.unwrap())); }
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_blockchain_Balance_response_t>() };
    match s__.kind {
        0 => { f__.pc = 1; ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_blockchain_Balance_response_AR_Not_found_t, (unsafe { &raw const s__.value.arm_Not_found }).cast(), f__.depth + 1))) }
        1 => { f__.pc = 1; ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_blockchain_Balance_response_AR_Ok_t, (unsafe { &raw const s__.value.arm_Ok }).cast(), f__.depth + 1))) }
        2 => { f__.pc = 1; ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_blockchain_Balance_response_AR_Unavailable_t, (unsafe { &raw const s__.value.arm_Unavailable }).cast(), f__.depth + 1))) }
        k__ => ::core::result::Result::Err(::std::format!("invalid discriminant {k__} for logos_blockchain_Balance_response_t")),
    }
}

#[rustfmt::skip]
unsafe fn c_out_logos_blockchain_Balance_response_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    if f__.pc == 1 { return ::core::result::Result::Ok(::core::option::Option::None); }
    f__.pc = 1;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_blockchain_Balance_response_t>() };
    let arm__ = sdk__::schema::select_arm(<t__::blockchain::BalanceResponse as sdk__::typed::Typed>::schema(), f__.v).ok_or_else(|| ::std::string::String::from("no matching choice arm"))?;
    match arm__ {
        0 => { d__.kind = 0; ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_blockchain_Balance_response_AR_Not_found_t, f__.v, (unsafe { &raw mut d__.value.arm_Not_found }).cast(), f__.depth + 1))) }
        2 => { d__.kind = 1; ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_blockchain_Balance_response_AR_Ok_t, f__.v, (unsafe { &raw mut d__.value.arm_Ok }).cast(), f__.depth + 1))) }
        1 => { d__.kind = 2; ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_blockchain_Balance_response_AR_Unavailable_t, f__.v, (unsafe { &raw mut d__.value.arm_Unavailable }).cast(), f__.depth + 1))) }
        _ => ::core::result::Result::Err(::std::string::String::from("unexpected choice arm")),
    }
}

#[rustfmt::skip]
unsafe fn c_in_logos_blockchain_Blend_core_info_t(f__: &mut sdk__::convert::InFrame, mut inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_blockchain_Blend_core_info_t>() };
    loop { match f__.pc {
        0 => { let n__ = sdk__::arena::counted(s__.current_epoch_peers, s__.current_epoch_peers_count)?; if n__ == 0 { f__.entries.push((sdk__::cbor::Value::text("current_epoch_peers"), sdk__::cbor::Value::Array(::std::vec::Vec::new()))); f__.pc = 2; } else { f__.list = ::std::vec::Vec::with_capacity(n__); f__.i = 1; f__.pc = 1; return ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_blockchain_Blend_peer_t, s__.current_epoch_peers.cast(), f__.depth + 2))); } }
        1 => { if let ::core::option::Option::Some(v__) = inc__.take() { f__.list.push(v__); } if f__.i < s__.current_epoch_peers_count { let idx__ = f__.i; f__.i += 1; return ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_blockchain_Blend_peer_t, unsafe { s__.current_epoch_peers.add(idx__) }.cast(), f__.depth + 2))); } f__.entries.push((sdk__::cbor::Value::text("current_epoch_peers"), sdk__::cbor::Value::Array(::core::mem::take(&mut f__.list)))); f__.pc = 2; }
        2 => { if !s__.has_old_epoch_peers { f__.pc = 3; continue; } let n__ = sdk__::arena::counted(s__.old_epoch_peers, s__.old_epoch_peers_count)?; let mut out__ = sdk__::convert::PartialArray::new(n__); for i__ in 0..n__ { let el__ = unsafe { *s__.old_epoch_peers.add(i__) }; out__.push(unsafe { sdk__::arena::in_text(el__)? }); } f__.entries.push((sdk__::cbor::Value::text("old_epoch_peers"), out__.finish())); f__.pc = 3; }
        _ => return ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::Map(::core::mem::take(&mut f__.entries)))),
    } }
}

#[rustfmt::skip]
unsafe fn c_out_logos_blockchain_Blend_core_info_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_blockchain_Blend_core_info_t>() };
    loop { match f__.pc {
        0 => { let fv__ = f__.v.get("current_epoch_peers").ok_or_else(|| ::std::string::String::from("missing field"))?; let xs__ = fv__.as_array().ok_or_else(|| ::std::string::String::from("expected list"))?; let buf__ = a__.list::<t__::C::logos_blockchain_Blend_peer_t>(xs__.len())?; d__.current_epoch_peers = buf__.cast_const(); d__.current_epoch_peers_count = xs__.len(); if xs__.is_empty() { f__.pc = 2; } else { f__.list_dst = buf__.cast(); f__.i = 1; f__.pc = 1; return ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_blockchain_Blend_peer_t, &xs__[0], buf__.cast(), f__.depth + 2))); } }
        1 => { let xs__ = f__.v.get("current_epoch_peers").and_then(sdk__::cbor::Value::as_array).ok_or_else(|| ::std::string::String::from("expected list"))?; if f__.i < xs__.len() { let idx__ = f__.i; f__.i += 1; let dst__ = unsafe { f__.list_dst.cast::<t__::C::logos_blockchain_Blend_peer_t>().add(idx__) }; return ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_blockchain_Blend_peer_t, &xs__[idx__], dst__.cast(), f__.depth + 2))); } f__.pc = 2; }
        2 => { let ::core::option::Option::Some(fv__) = f__.v.get("old_epoch_peers") else { d__.has_old_epoch_peers = false; f__.pc = 3; continue; }; d__.has_old_epoch_peers = true; let xs__ = fv__.as_array().ok_or_else(|| ::std::string::String::from("expected list"))?; let buf__ = a__.list::<t__::C::logos_blockchain_Peer_id_t>(xs__.len())?; for (i__, x__) in xs__.iter().enumerate() { unsafe { *buf__.add(i__) = sdk__::convert::out_text(a__, x__)?; } } d__.old_epoch_peers = buf__.cast_const(); d__.old_epoch_peers_count = xs__.len(); f__.pc = 3; }
        _ => return ::core::result::Result::Ok(::core::option::Option::None),
    } }
}

#[rustfmt::skip]
unsafe fn c_in_logos_blockchain_Blend_join_as_core_node_response_t(f__: &mut sdk__::convert::InFrame, inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    if f__.pc == 1 { return ::core::result::Result::Ok(sdk__::convert::InAction::Done(inc__.unwrap())); }
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_blockchain_Blend_join_as_core_node_response_t>() };
    match s__.kind {
        0 => { f__.pc = 1; ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_blockchain_Blend_join_as_core_node_response_AR_Declared_t, (unsafe { &raw const s__.value.arm_Declared }).cast(), f__.depth + 1))) }
        1 => { f__.pc = 1; ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_blockchain_Blend_join_as_core_node_response_AR_Unavailable_t, (unsafe { &raw const s__.value.arm_Unavailable }).cast(), f__.depth + 1))) }
        k__ => ::core::result::Result::Err(::std::format!("invalid discriminant {k__} for logos_blockchain_Blend_join_as_core_node_response_t")),
    }
}

#[rustfmt::skip]
unsafe fn c_out_logos_blockchain_Blend_join_as_core_node_response_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    if f__.pc == 1 { return ::core::result::Result::Ok(::core::option::Option::None); }
    f__.pc = 1;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_blockchain_Blend_join_as_core_node_response_t>() };
    let arm__ = sdk__::schema::select_arm(<t__::blockchain::BlendJoinAsCoreNodeResponse as sdk__::typed::Typed>::schema(), f__.v).ok_or_else(|| ::std::string::String::from("no matching choice arm"))?;
    match arm__ {
        0 => { d__.kind = 0; ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_blockchain_Blend_join_as_core_node_response_AR_Declared_t, f__.v, (unsafe { &raw mut d__.value.arm_Declared }).cast(), f__.depth + 1))) }
        1 => { d__.kind = 1; ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_blockchain_Blend_join_as_core_node_response_AR_Unavailable_t, f__.v, (unsafe { &raw mut d__.value.arm_Unavailable }).cast(), f__.depth + 1))) }
        _ => ::core::result::Result::Err(::std::string::String::from("unexpected choice arm")),
    }
}

#[rustfmt::skip]
unsafe fn c_in_logos_blockchain_Blend_requirements_response_t(f__: &mut sdk__::convert::InFrame, inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    if f__.pc == 1 { return ::core::result::Result::Ok(sdk__::convert::InAction::Done(inc__.unwrap())); }
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_blockchain_Blend_requirements_response_t>() };
    match s__.kind {
        0 => { f__.pc = 1; ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_blockchain_Blend_requirements_response_AR_Ok_t, (unsafe { &raw const s__.value.arm_Ok }).cast(), f__.depth + 1))) }
        1 => { f__.pc = 1; ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_blockchain_Blend_requirements_response_AR_Unavailable_t, (unsafe { &raw const s__.value.arm_Unavailable }).cast(), f__.depth + 1))) }
        k__ => ::core::result::Result::Err(::std::format!("invalid discriminant {k__} for logos_blockchain_Blend_requirements_response_t")),
    }
}

#[rustfmt::skip]
unsafe fn c_out_logos_blockchain_Blend_requirements_response_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    if f__.pc == 1 { return ::core::result::Result::Ok(::core::option::Option::None); }
    f__.pc = 1;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_blockchain_Blend_requirements_response_t>() };
    let arm__ = sdk__::schema::select_arm(<t__::blockchain::BlendRequirementsResponse as sdk__::typed::Typed>::schema(), f__.v).ok_or_else(|| ::std::string::String::from("no matching choice arm"))?;
    match arm__ {
        1 => { d__.kind = 0; ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_blockchain_Blend_requirements_response_AR_Ok_t, f__.v, (unsafe { &raw mut d__.value.arm_Ok }).cast(), f__.depth + 1))) }
        0 => { d__.kind = 1; ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_blockchain_Blend_requirements_response_AR_Unavailable_t, f__.v, (unsafe { &raw mut d__.value.arm_Unavailable }).cast(), f__.depth + 1))) }
        _ => ::core::result::Result::Err(::std::string::String::from("unexpected choice arm")),
    }
}

#[rustfmt::skip]
unsafe fn c_in_logos_blockchain_Blend_rewards_response_t(f__: &mut sdk__::convert::InFrame, inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    if f__.pc == 1 { return ::core::result::Result::Ok(sdk__::convert::InAction::Done(inc__.unwrap())); }
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_blockchain_Blend_rewards_response_t>() };
    match s__.kind {
        0 => { f__.pc = 1; ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_blockchain_Blend_rewards_response_AR_Ok_t, (unsafe { &raw const s__.value.arm_Ok }).cast(), f__.depth + 1))) }
        1 => { f__.pc = 1; ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_blockchain_Blend_rewards_response_AR_Unavailable_t, (unsafe { &raw const s__.value.arm_Unavailable }).cast(), f__.depth + 1))) }
        k__ => ::core::result::Result::Err(::std::format!("invalid discriminant {k__} for logos_blockchain_Blend_rewards_response_t")),
    }
}

#[rustfmt::skip]
unsafe fn c_out_logos_blockchain_Blend_rewards_response_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    if f__.pc == 1 { return ::core::result::Result::Ok(::core::option::Option::None); }
    f__.pc = 1;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_blockchain_Blend_rewards_response_t>() };
    let arm__ = sdk__::schema::select_arm(<t__::blockchain::BlendRewardsResponse as sdk__::typed::Typed>::schema(), f__.v).ok_or_else(|| ::std::string::String::from("no matching choice arm"))?;
    match arm__ {
        1 => { d__.kind = 0; ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_blockchain_Blend_rewards_response_AR_Ok_t, f__.v, (unsafe { &raw mut d__.value.arm_Ok }).cast(), f__.depth + 1))) }
        0 => { d__.kind = 1; ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_blockchain_Blend_rewards_response_AR_Unavailable_t, f__.v, (unsafe { &raw mut d__.value.arm_Unavailable }).cast(), f__.depth + 1))) }
        _ => ::core::result::Result::Err(::std::string::String::from("unexpected choice arm")),
    }
}

#[rustfmt::skip]
unsafe fn c_in_logos_blockchain_Blend_status_response_AR_Ok_t(f__: &mut sdk__::convert::InFrame, mut inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_blockchain_Blend_status_response_AR_Ok_t>() };
    loop { match f__.pc {
        0 => { if !s__.has_activity { f__.pc = 2; continue; } f__.pc = 1; return ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_blockchain_Blend_activity_t, (&raw const s__.activity).cast(), f__.depth + 1))); }
        1 => { f__.entries.push((sdk__::cbor::Value::text("activity"), inc__.take().unwrap())); f__.pc = 2; }
        2 => { if !s__.has_core { f__.pc = 4; continue; } f__.pc = 3; return ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_blockchain_Blend_core_t, (&raw const s__.core).cast(), f__.depth + 1))); }
        3 => { f__.entries.push((sdk__::cbor::Value::text("core"), inc__.take().unwrap())); f__.pc = 4; }
        4 => { f__.entries.push((sdk__::cbor::Value::text("current_epoch"), sdk__::cbor::Value::Uint(u64::from(s__.current_epoch)))); f__.pc = 5; }
        5 => { if !s__.has_declaration { f__.pc = 7; continue; } f__.pc = 6; return ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_blockchain_Blend_declaration_t, (&raw const s__.declaration).cast(), f__.depth + 1))); }
        6 => { f__.entries.push((sdk__::cbor::Value::text("declaration"), inc__.take().unwrap())); f__.pc = 7; }
        7 => { f__.pc = 8; return ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_blockchain_Declaration_state_t, (&raw const s__.declaration_state).cast(), f__.depth + 1))); }
        8 => { f__.entries.push((sdk__::cbor::Value::text("declaration_state"), inc__.take().unwrap())); f__.pc = 9; }
        9 => { f__.entries.push((sdk__::cbor::Value::text("status"), unsafe { sdk__::arena::in_text(s__.status)? })); f__.pc = 10; }
        _ => return ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::Map(::core::mem::take(&mut f__.entries)))),
    } }
}

#[rustfmt::skip]
unsafe fn c_out_logos_blockchain_Blend_status_response_AR_Ok_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_blockchain_Blend_status_response_AR_Ok_t>() };
    loop { match f__.pc {
        0 => { let ::core::option::Option::Some(fv__) = f__.v.get("activity") else { d__.has_activity = false; f__.pc = 1; continue; }; d__.has_activity = true; f__.pc = 1; return ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_blockchain_Blend_activity_t, fv__, (&raw mut d__.activity).cast(), f__.depth + 1))); }
        1 => { let ::core::option::Option::Some(fv__) = f__.v.get("core") else { d__.has_core = false; f__.pc = 2; continue; }; d__.has_core = true; f__.pc = 2; return ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_blockchain_Blend_core_t, fv__, (&raw mut d__.core).cast(), f__.depth + 1))); }
        2 => { let fv__ = f__.v.get("current_epoch").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.current_epoch = sdk__::convert::out_u32(fv__)?; f__.pc = 3; }
        3 => { let ::core::option::Option::Some(fv__) = f__.v.get("declaration") else { d__.has_declaration = false; f__.pc = 4; continue; }; d__.has_declaration = true; f__.pc = 4; return ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_blockchain_Blend_declaration_t, fv__, (&raw mut d__.declaration).cast(), f__.depth + 1))); }
        4 => { let fv__ = f__.v.get("declaration_state").ok_or_else(|| ::std::string::String::from("missing field"))?; f__.pc = 5; return ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_blockchain_Declaration_state_t, fv__, (&raw mut d__.declaration_state).cast(), f__.depth + 1))); }
        5 => { let fv__ = f__.v.get("status").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.status = sdk__::convert::out_text(a__, fv__)?; f__.pc = 6; }
        _ => return ::core::result::Result::Ok(::core::option::Option::None),
    } }
}

#[rustfmt::skip]
unsafe fn c_in_logos_blockchain_Blend_withdraw_response_t(f__: &mut sdk__::convert::InFrame, inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    if f__.pc == 1 { return ::core::result::Result::Ok(sdk__::convert::InAction::Done(inc__.unwrap())); }
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_blockchain_Blend_withdraw_response_t>() };
    match s__.kind {
        0 => { f__.pc = 1; ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_blockchain_Blend_withdraw_response_AR_Unavailable_t, (unsafe { &raw const s__.value.arm_Unavailable }).cast(), f__.depth + 1))) }
        1 => { f__.pc = 1; ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_blockchain_Blend_withdraw_response_AR_Withdrawn_t, (unsafe { &raw const s__.value.arm_Withdrawn }).cast(), f__.depth + 1))) }
        k__ => ::core::result::Result::Err(::std::format!("invalid discriminant {k__} for logos_blockchain_Blend_withdraw_response_t")),
    }
}

#[rustfmt::skip]
unsafe fn c_out_logos_blockchain_Blend_withdraw_response_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    if f__.pc == 1 { return ::core::result::Result::Ok(::core::option::Option::None); }
    f__.pc = 1;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_blockchain_Blend_withdraw_response_t>() };
    let arm__ = sdk__::schema::select_arm(<t__::blockchain::BlendWithdrawResponse as sdk__::typed::Typed>::schema(), f__.v).ok_or_else(|| ::std::string::String::from("no matching choice arm"))?;
    match arm__ {
        0 => { d__.kind = 0; ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_blockchain_Blend_withdraw_response_AR_Unavailable_t, f__.v, (unsafe { &raw mut d__.value.arm_Unavailable }).cast(), f__.depth + 1))) }
        1 => { d__.kind = 1; ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_blockchain_Blend_withdraw_response_AR_Withdrawn_t, f__.v, (unsafe { &raw mut d__.value.arm_Withdrawn }).cast(), f__.depth + 1))) }
        _ => ::core::result::Result::Err(::std::string::String::from("unexpected choice arm")),
    }
}

#[rustfmt::skip]
unsafe fn c_in_logos_blockchain_Channel_deposit_response_t(f__: &mut sdk__::convert::InFrame, inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    if f__.pc == 1 { return ::core::result::Result::Ok(sdk__::convert::InAction::Done(inc__.unwrap())); }
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_blockchain_Channel_deposit_response_t>() };
    match s__.kind {
        0 => { f__.pc = 1; ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_blockchain_Channel_deposit_response_AR_Submitted_t, (unsafe { &raw const s__.value.arm_Submitted }).cast(), f__.depth + 1))) }
        1 => { f__.pc = 1; ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_blockchain_Channel_deposit_response_AR_Unavailable_t, (unsafe { &raw const s__.value.arm_Unavailable }).cast(), f__.depth + 1))) }
        k__ => ::core::result::Result::Err(::std::format!("invalid discriminant {k__} for logos_blockchain_Channel_deposit_response_t")),
    }
}

#[rustfmt::skip]
unsafe fn c_out_logos_blockchain_Channel_deposit_response_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    if f__.pc == 1 { return ::core::result::Result::Ok(::core::option::Option::None); }
    f__.pc = 1;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_blockchain_Channel_deposit_response_t>() };
    let arm__ = sdk__::schema::select_arm(<t__::blockchain::ChannelDepositResponse as sdk__::typed::Typed>::schema(), f__.v).ok_or_else(|| ::std::string::String::from("no matching choice arm"))?;
    match arm__ {
        0 => { d__.kind = 0; ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_blockchain_Channel_deposit_response_AR_Submitted_t, f__.v, (unsafe { &raw mut d__.value.arm_Submitted }).cast(), f__.depth + 1))) }
        1 => { d__.kind = 1; ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_blockchain_Channel_deposit_response_AR_Unavailable_t, f__.v, (unsafe { &raw mut d__.value.arm_Unavailable }).cast(), f__.depth + 1))) }
        _ => ::core::result::Result::Err(::std::string::String::from("unexpected choice arm")),
    }
}

#[rustfmt::skip]
unsafe fn c_in_logos_blockchain_Channel_deposit_with_notes_response_t(f__: &mut sdk__::convert::InFrame, inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    if f__.pc == 1 { return ::core::result::Result::Ok(sdk__::convert::InAction::Done(inc__.unwrap())); }
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_blockchain_Channel_deposit_with_notes_response_t>() };
    match s__.kind {
        0 => { f__.pc = 1; ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_blockchain_Channel_deposit_with_notes_response_AR_Submitted_t, (unsafe { &raw const s__.value.arm_Submitted }).cast(), f__.depth + 1))) }
        1 => { f__.pc = 1; ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_blockchain_Channel_deposit_with_notes_response_AR_Unavailable_t, (unsafe { &raw const s__.value.arm_Unavailable }).cast(), f__.depth + 1))) }
        k__ => ::core::result::Result::Err(::std::format!("invalid discriminant {k__} for logos_blockchain_Channel_deposit_with_notes_response_t")),
    }
}

#[rustfmt::skip]
unsafe fn c_out_logos_blockchain_Channel_deposit_with_notes_response_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    if f__.pc == 1 { return ::core::result::Result::Ok(::core::option::Option::None); }
    f__.pc = 1;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_blockchain_Channel_deposit_with_notes_response_t>() };
    let arm__ = sdk__::schema::select_arm(<t__::blockchain::ChannelDepositWithNotesResponse as sdk__::typed::Typed>::schema(), f__.v).ok_or_else(|| ::std::string::String::from("no matching choice arm"))?;
    match arm__ {
        0 => { d__.kind = 0; ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_blockchain_Channel_deposit_with_notes_response_AR_Submitted_t, f__.v, (unsafe { &raw mut d__.value.arm_Submitted }).cast(), f__.depth + 1))) }
        1 => { d__.kind = 1; ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_blockchain_Channel_deposit_with_notes_response_AR_Unavailable_t, f__.v, (unsafe { &raw mut d__.value.arm_Unavailable }).cast(), f__.depth + 1))) }
        _ => ::core::result::Result::Err(::std::string::String::from("unexpected choice arm")),
    }
}

#[rustfmt::skip]
unsafe fn c_in_logos_blockchain_Channel_multi_sig_proof_t(f__: &mut sdk__::convert::InFrame, mut inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_blockchain_Channel_multi_sig_proof_t>() };
    loop { match f__.pc {
        0 => { f__.entries.push((sdk__::cbor::Value::text("kind"), unsafe { sdk__::arena::in_text(s__.kind)? })); f__.pc = 1; }
        1 => { let n__ = sdk__::arena::counted(s__.signatures, s__.signatures_count)?; if n__ == 0 { f__.entries.push((sdk__::cbor::Value::text("signatures"), sdk__::cbor::Value::Array(::std::vec::Vec::new()))); f__.pc = 3; } else { f__.list = ::std::vec::Vec::with_capacity(n__); f__.i = 1; f__.pc = 2; return ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_blockchain_Channel_signature_t, s__.signatures.cast(), f__.depth + 2))); } }
        2 => { if let ::core::option::Option::Some(v__) = inc__.take() { f__.list.push(v__); } if f__.i < s__.signatures_count { let idx__ = f__.i; f__.i += 1; return ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_blockchain_Channel_signature_t, unsafe { s__.signatures.add(idx__) }.cast(), f__.depth + 2))); } f__.entries.push((sdk__::cbor::Value::text("signatures"), sdk__::cbor::Value::Array(::core::mem::take(&mut f__.list)))); f__.pc = 3; }
        _ => return ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::Map(::core::mem::take(&mut f__.entries)))),
    } }
}

#[rustfmt::skip]
unsafe fn c_out_logos_blockchain_Channel_multi_sig_proof_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_blockchain_Channel_multi_sig_proof_t>() };
    loop { match f__.pc {
        0 => { let fv__ = f__.v.get("kind").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.kind = sdk__::convert::out_text(a__, fv__)?; f__.pc = 1; }
        1 => { let fv__ = f__.v.get("signatures").ok_or_else(|| ::std::string::String::from("missing field"))?; let xs__ = fv__.as_array().ok_or_else(|| ::std::string::String::from("expected list"))?; let buf__ = a__.list::<t__::C::logos_blockchain_Channel_signature_t>(xs__.len())?; d__.signatures = buf__.cast_const(); d__.signatures_count = xs__.len(); if xs__.is_empty() { f__.pc = 3; } else { f__.list_dst = buf__.cast(); f__.i = 1; f__.pc = 2; return ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_blockchain_Channel_signature_t, &xs__[0], buf__.cast(), f__.depth + 2))); } }
        2 => { let xs__ = f__.v.get("signatures").and_then(sdk__::cbor::Value::as_array).ok_or_else(|| ::std::string::String::from("expected list"))?; if f__.i < xs__.len() { let idx__ = f__.i; f__.i += 1; let dst__ = unsafe { f__.list_dst.cast::<t__::C::logos_blockchain_Channel_signature_t>().add(idx__) }; return ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_blockchain_Channel_signature_t, &xs__[idx__], dst__.cast(), f__.depth + 2))); } f__.pc = 3; }
        _ => return ::core::result::Result::Ok(::core::option::Option::None),
    } }
}

#[rustfmt::skip]
unsafe fn c_in_logos_blockchain_Channel_state_response_t(f__: &mut sdk__::convert::InFrame, inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    if f__.pc == 1 { return ::core::result::Result::Ok(sdk__::convert::InAction::Done(inc__.unwrap())); }
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_blockchain_Channel_state_response_t>() };
    match s__.kind {
        0 => { f__.pc = 1; ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_blockchain_Channel_state_response_AR_Not_found_t, (unsafe { &raw const s__.value.arm_Not_found }).cast(), f__.depth + 1))) }
        1 => { f__.pc = 1; ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_blockchain_Channel_state_response_AR_Ok_t, (unsafe { &raw const s__.value.arm_Ok }).cast(), f__.depth + 1))) }
        2 => { f__.pc = 1; ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_blockchain_Channel_state_response_AR_Unavailable_t, (unsafe { &raw const s__.value.arm_Unavailable }).cast(), f__.depth + 1))) }
        k__ => ::core::result::Result::Err(::std::format!("invalid discriminant {k__} for logos_blockchain_Channel_state_response_t")),
    }
}

#[rustfmt::skip]
unsafe fn c_out_logos_blockchain_Channel_state_response_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    if f__.pc == 1 { return ::core::result::Result::Ok(::core::option::Option::None); }
    f__.pc = 1;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_blockchain_Channel_state_response_t>() };
    let arm__ = sdk__::schema::select_arm(<t__::blockchain::ChannelStateResponse as sdk__::typed::Typed>::schema(), f__.v).ok_or_else(|| ::std::string::String::from("no matching choice arm"))?;
    match arm__ {
        0 => { d__.kind = 0; ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_blockchain_Channel_state_response_AR_Not_found_t, f__.v, (unsafe { &raw mut d__.value.arm_Not_found }).cast(), f__.depth + 1))) }
        2 => { d__.kind = 1; ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_blockchain_Channel_state_response_AR_Ok_t, f__.v, (unsafe { &raw mut d__.value.arm_Ok }).cast(), f__.depth + 1))) }
        1 => { d__.kind = 2; ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_blockchain_Channel_state_response_AR_Unavailable_t, f__.v, (unsafe { &raw mut d__.value.arm_Unavailable }).cast(), f__.depth + 1))) }
        _ => ::core::result::Result::Err(::std::string::String::from("unexpected choice arm")),
    }
}

#[rustfmt::skip]
unsafe fn c_in_logos_blockchain_Channel_transfer_op_t(f__: &mut sdk__::convert::InFrame, mut inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_blockchain_Channel_transfer_op_t>() };
    loop { match f__.pc {
        0 => { f__.pc = 1; return ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_blockchain_Hash_t, (&raw const s__.channel_id).cast(), f__.depth + 1))); }
        1 => { f__.entries.push((sdk__::cbor::Value::text("channel_id"), inc__.take().unwrap())); f__.pc = 2; }
        2 => { let n__ = sdk__::arena::counted(s__.inputs, s__.inputs_count)?; if n__ == 0 { f__.entries.push((sdk__::cbor::Value::text("inputs"), sdk__::cbor::Value::Array(::std::vec::Vec::new()))); f__.pc = 4; } else { f__.list = ::std::vec::Vec::with_capacity(n__); f__.i = 1; f__.pc = 3; return ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_blockchain_Note_id_t, s__.inputs.cast(), f__.depth + 2))); } }
        3 => { if let ::core::option::Option::Some(v__) = inc__.take() { f__.list.push(v__); } if f__.i < s__.inputs_count { let idx__ = f__.i; f__.i += 1; return ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_blockchain_Note_id_t, unsafe { s__.inputs.add(idx__) }.cast(), f__.depth + 2))); } f__.entries.push((sdk__::cbor::Value::text("inputs"), sdk__::cbor::Value::Array(::core::mem::take(&mut f__.list)))); f__.pc = 4; }
        4 => { f__.entries.push((sdk__::cbor::Value::text("kind"), unsafe { sdk__::arena::in_text(s__.kind)? })); f__.pc = 5; }
        5 => { let n__ = sdk__::arena::counted(s__.outputs, s__.outputs_count)?; if n__ == 0 { f__.entries.push((sdk__::cbor::Value::text("outputs"), sdk__::cbor::Value::Array(::std::vec::Vec::new()))); f__.pc = 7; } else { f__.list = ::std::vec::Vec::with_capacity(n__); f__.i = 1; f__.pc = 6; return ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_blockchain_Note_t, s__.outputs.cast(), f__.depth + 2))); } }
        6 => { if let ::core::option::Option::Some(v__) = inc__.take() { f__.list.push(v__); } if f__.i < s__.outputs_count { let idx__ = f__.i; f__.i += 1; return ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_blockchain_Note_t, unsafe { s__.outputs.add(idx__) }.cast(), f__.depth + 2))); } f__.entries.push((sdk__::cbor::Value::text("outputs"), sdk__::cbor::Value::Array(::core::mem::take(&mut f__.list)))); f__.pc = 7; }
        _ => return ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::Map(::core::mem::take(&mut f__.entries)))),
    } }
}

#[rustfmt::skip]
unsafe fn c_out_logos_blockchain_Channel_transfer_op_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_blockchain_Channel_transfer_op_t>() };
    loop { match f__.pc {
        0 => { let fv__ = f__.v.get("channel_id").ok_or_else(|| ::std::string::String::from("missing field"))?; f__.pc = 1; return ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_blockchain_Hash_t, fv__, (&raw mut d__.channel_id).cast(), f__.depth + 1))); }
        1 => { let fv__ = f__.v.get("inputs").ok_or_else(|| ::std::string::String::from("missing field"))?; let xs__ = fv__.as_array().ok_or_else(|| ::std::string::String::from("expected list"))?; let buf__ = a__.list::<t__::C::logos_blockchain_Note_id_t>(xs__.len())?; d__.inputs = buf__.cast_const(); d__.inputs_count = xs__.len(); if xs__.is_empty() { f__.pc = 3; } else { f__.list_dst = buf__.cast(); f__.i = 1; f__.pc = 2; return ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_blockchain_Note_id_t, &xs__[0], buf__.cast(), f__.depth + 2))); } }
        2 => { let xs__ = f__.v.get("inputs").and_then(sdk__::cbor::Value::as_array).ok_or_else(|| ::std::string::String::from("expected list"))?; if f__.i < xs__.len() { let idx__ = f__.i; f__.i += 1; let dst__ = unsafe { f__.list_dst.cast::<t__::C::logos_blockchain_Note_id_t>().add(idx__) }; return ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_blockchain_Note_id_t, &xs__[idx__], dst__.cast(), f__.depth + 2))); } f__.pc = 3; }
        3 => { let fv__ = f__.v.get("kind").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.kind = sdk__::convert::out_text(a__, fv__)?; f__.pc = 4; }
        4 => { let fv__ = f__.v.get("outputs").ok_or_else(|| ::std::string::String::from("missing field"))?; let xs__ = fv__.as_array().ok_or_else(|| ::std::string::String::from("expected list"))?; let buf__ = a__.list::<t__::C::logos_blockchain_Note_t>(xs__.len())?; d__.outputs = buf__.cast_const(); d__.outputs_count = xs__.len(); if xs__.is_empty() { f__.pc = 6; } else { f__.list_dst = buf__.cast(); f__.i = 1; f__.pc = 5; return ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_blockchain_Note_t, &xs__[0], buf__.cast(), f__.depth + 2))); } }
        5 => { let xs__ = f__.v.get("outputs").and_then(sdk__::cbor::Value::as_array).ok_or_else(|| ::std::string::String::from("expected list"))?; if f__.i < xs__.len() { let idx__ = f__.i; f__.i += 1; let dst__ = unsafe { f__.list_dst.cast::<t__::C::logos_blockchain_Note_t>().add(idx__) }; return ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_blockchain_Note_t, &xs__[idx__], dst__.cast(), f__.depth + 2))); } f__.pc = 6; }
        _ => return ::core::result::Result::Ok(::core::option::Option::None),
    } }
}

#[rustfmt::skip]
unsafe fn c_in_logos_blockchain_Claimable_vouchers_response_AR_Ok_t(f__: &mut sdk__::convert::InFrame, mut inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_blockchain_Claimable_vouchers_response_AR_Ok_t>() };
    loop { match f__.pc {
        0 => { f__.entries.push((sdk__::cbor::Value::text("reward_amount"), sdk__::cbor::Value::Uint(s__.reward_amount))); f__.pc = 1; }
        1 => { f__.entries.push((sdk__::cbor::Value::text("status"), unsafe { sdk__::arena::in_text(s__.status)? })); f__.pc = 2; }
        2 => { f__.pc = 3; return ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_blockchain_Header_id_t, (&raw const s__.tip).cast(), f__.depth + 1))); }
        3 => { f__.entries.push((sdk__::cbor::Value::text("tip"), inc__.take().unwrap())); f__.pc = 4; }
        4 => { f__.entries.push((sdk__::cbor::Value::text("total_claimable"), sdk__::cbor::Value::Uint(s__.total_claimable))); f__.pc = 5; }
        5 => { let n__ = sdk__::arena::counted(s__.vouchers, s__.vouchers_count)?; if n__ == 0 { f__.entries.push((sdk__::cbor::Value::text("vouchers"), sdk__::cbor::Value::Array(::std::vec::Vec::new()))); f__.pc = 7; } else { f__.list = ::std::vec::Vec::with_capacity(n__); f__.i = 1; f__.pc = 6; return ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_blockchain_Claimable_voucher_t, s__.vouchers.cast(), f__.depth + 2))); } }
        6 => { if let ::core::option::Option::Some(v__) = inc__.take() { f__.list.push(v__); } if f__.i < s__.vouchers_count { let idx__ = f__.i; f__.i += 1; return ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_blockchain_Claimable_voucher_t, unsafe { s__.vouchers.add(idx__) }.cast(), f__.depth + 2))); } f__.entries.push((sdk__::cbor::Value::text("vouchers"), sdk__::cbor::Value::Array(::core::mem::take(&mut f__.list)))); f__.pc = 7; }
        _ => return ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::Map(::core::mem::take(&mut f__.entries)))),
    } }
}

#[rustfmt::skip]
unsafe fn c_out_logos_blockchain_Claimable_vouchers_response_AR_Ok_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_blockchain_Claimable_vouchers_response_AR_Ok_t>() };
    loop { match f__.pc {
        0 => { let fv__ = f__.v.get("reward_amount").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.reward_amount = sdk__::convert::out_u64(fv__)?; f__.pc = 1; }
        1 => { let fv__ = f__.v.get("status").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.status = sdk__::convert::out_text(a__, fv__)?; f__.pc = 2; }
        2 => { let fv__ = f__.v.get("tip").ok_or_else(|| ::std::string::String::from("missing field"))?; f__.pc = 3; return ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_blockchain_Header_id_t, fv__, (&raw mut d__.tip).cast(), f__.depth + 1))); }
        3 => { let fv__ = f__.v.get("total_claimable").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.total_claimable = sdk__::convert::out_u64(fv__)?; f__.pc = 4; }
        4 => { let fv__ = f__.v.get("vouchers").ok_or_else(|| ::std::string::String::from("missing field"))?; let xs__ = fv__.as_array().ok_or_else(|| ::std::string::String::from("expected list"))?; let buf__ = a__.list::<t__::C::logos_blockchain_Claimable_voucher_t>(xs__.len())?; d__.vouchers = buf__.cast_const(); d__.vouchers_count = xs__.len(); if xs__.is_empty() { f__.pc = 6; } else { f__.list_dst = buf__.cast(); f__.i = 1; f__.pc = 5; return ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_blockchain_Claimable_voucher_t, &xs__[0], buf__.cast(), f__.depth + 2))); } }
        5 => { let xs__ = f__.v.get("vouchers").and_then(sdk__::cbor::Value::as_array).ok_or_else(|| ::std::string::String::from("expected list"))?; if f__.i < xs__.len() { let idx__ = f__.i; f__.i += 1; let dst__ = unsafe { f__.list_dst.cast::<t__::C::logos_blockchain_Claimable_voucher_t>().add(idx__) }; return ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_blockchain_Claimable_voucher_t, &xs__[idx__], dst__.cast(), f__.depth + 2))); } f__.pc = 6; }
        _ => return ::core::result::Result::Ok(::core::option::Option::None),
    } }
}

#[rustfmt::skip]
unsafe fn c_in_logos_blockchain_Cryptarchia_info_response_t(f__: &mut sdk__::convert::InFrame, inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    if f__.pc == 1 { return ::core::result::Result::Ok(sdk__::convert::InAction::Done(inc__.unwrap())); }
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_blockchain_Cryptarchia_info_response_t>() };
    match s__.kind {
        0 => { f__.pc = 1; ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_blockchain_Cryptarchia_info_response_AR_Ok_t, (unsafe { &raw const s__.value.arm_Ok }).cast(), f__.depth + 1))) }
        1 => { f__.pc = 1; ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_blockchain_Cryptarchia_info_response_AR_Unavailable_t, (unsafe { &raw const s__.value.arm_Unavailable }).cast(), f__.depth + 1))) }
        k__ => ::core::result::Result::Err(::std::format!("invalid discriminant {k__} for logos_blockchain_Cryptarchia_info_response_t")),
    }
}

#[rustfmt::skip]
unsafe fn c_out_logos_blockchain_Cryptarchia_info_response_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    if f__.pc == 1 { return ::core::result::Result::Ok(::core::option::Option::None); }
    f__.pc = 1;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_blockchain_Cryptarchia_info_response_t>() };
    let arm__ = sdk__::schema::select_arm(<t__::blockchain::CryptarchiaInfoResponse as sdk__::typed::Typed>::schema(), f__.v).ok_or_else(|| ::std::string::String::from("no matching choice arm"))?;
    match arm__ {
        1 => { d__.kind = 0; ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_blockchain_Cryptarchia_info_response_AR_Ok_t, f__.v, (unsafe { &raw mut d__.value.arm_Ok }).cast(), f__.depth + 1))) }
        0 => { d__.kind = 1; ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_blockchain_Cryptarchia_info_response_AR_Unavailable_t, f__.v, (unsafe { &raw mut d__.value.arm_Unavailable }).cast(), f__.depth + 1))) }
        _ => ::core::result::Result::Err(::std::string::String::from("unexpected choice arm")),
    }
}

#[rustfmt::skip]
unsafe fn c_in_logos_blockchain_Deployment_info_response_t(f__: &mut sdk__::convert::InFrame, inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    if f__.pc == 1 { return ::core::result::Result::Ok(sdk__::convert::InAction::Done(inc__.unwrap())); }
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_blockchain_Deployment_info_response_t>() };
    match s__.kind {
        0 => { f__.pc = 1; ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_blockchain_Deployment_info_response_AR_Ok_t, (unsafe { &raw const s__.value.arm_Ok }).cast(), f__.depth + 1))) }
        1 => { f__.pc = 1; ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_blockchain_Deployment_info_response_AR_Unavailable_t, (unsafe { &raw const s__.value.arm_Unavailable }).cast(), f__.depth + 1))) }
        k__ => ::core::result::Result::Err(::std::format!("invalid discriminant {k__} for logos_blockchain_Deployment_info_response_t")),
    }
}

#[rustfmt::skip]
unsafe fn c_out_logos_blockchain_Deployment_info_response_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    if f__.pc == 1 { return ::core::result::Result::Ok(::core::option::Option::None); }
    f__.pc = 1;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_blockchain_Deployment_info_response_t>() };
    let arm__ = sdk__::schema::select_arm(<t__::blockchain::DeploymentInfoResponse as sdk__::typed::Typed>::schema(), f__.v).ok_or_else(|| ::std::string::String::from("no matching choice arm"))?;
    match arm__ {
        1 => { d__.kind = 0; ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_blockchain_Deployment_info_response_AR_Ok_t, f__.v, (unsafe { &raw mut d__.value.arm_Ok }).cast(), f__.depth + 1))) }
        0 => { d__.kind = 1; ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_blockchain_Deployment_info_response_AR_Unavailable_t, f__.v, (unsafe { &raw mut d__.value.arm_Unavailable }).cast(), f__.depth + 1))) }
        _ => ::core::result::Result::Err(::std::string::String::from("unexpected choice arm")),
    }
}

#[rustfmt::skip]
unsafe fn c_in_logos_blockchain_Deposit_t(f__: &mut sdk__::convert::InFrame, mut inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_blockchain_Deposit_t>() };
    loop { match f__.pc {
        0 => { f__.entries.push((sdk__::cbor::Value::text("amount"), sdk__::cbor::Value::Uint(s__.amount))); f__.pc = 1; }
        1 => { f__.pc = 2; return ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_blockchain_Hash_t, (&raw const s__.channel_id).cast(), f__.depth + 1))); }
        2 => { f__.entries.push((sdk__::cbor::Value::text("channel_id"), inc__.take().unwrap())); f__.pc = 3; }
        3 => { f__.entries.push((sdk__::cbor::Value::text("kind"), unsafe { sdk__::arena::in_text(s__.kind)? })); f__.pc = 4; }
        4 => { let v__ = unsafe { sdk__::arena::in_bytes(s__.metadata, s__.metadata_len)? }; f__.entries.push((sdk__::cbor::Value::text("metadata"), v__)); f__.pc = 5; }
        5 => { let n__ = sdk__::arena::counted(s__.notes, s__.notes_count)?; if n__ == 0 { f__.entries.push((sdk__::cbor::Value::text("notes"), sdk__::cbor::Value::Array(::std::vec::Vec::new()))); f__.pc = 7; } else { f__.list = ::std::vec::Vec::with_capacity(n__); f__.i = 1; f__.pc = 6; return ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_blockchain_Deposit_note_t, s__.notes.cast(), f__.depth + 2))); } }
        6 => { if let ::core::option::Option::Some(v__) = inc__.take() { f__.list.push(v__); } if f__.i < s__.notes_count { let idx__ = f__.i; f__.i += 1; return ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_blockchain_Deposit_note_t, unsafe { s__.notes.add(idx__) }.cast(), f__.depth + 2))); } f__.entries.push((sdk__::cbor::Value::text("notes"), sdk__::cbor::Value::Array(::core::mem::take(&mut f__.list)))); f__.pc = 7; }
        7 => { f__.pc = 8; return ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_blockchain_Hash_t, (&raw const s__.op_id).cast(), f__.depth + 1))); }
        8 => { f__.entries.push((sdk__::cbor::Value::text("op_id"), inc__.take().unwrap())); f__.pc = 9; }
        9 => { f__.pc = 10; return ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_blockchain_Hash_t, (&raw const s__.tx_hash).cast(), f__.depth + 1))); }
        10 => { f__.entries.push((sdk__::cbor::Value::text("tx_hash"), inc__.take().unwrap())); f__.pc = 11; }
        _ => return ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::Map(::core::mem::take(&mut f__.entries)))),
    } }
}

#[rustfmt::skip]
unsafe fn c_out_logos_blockchain_Deposit_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_blockchain_Deposit_t>() };
    loop { match f__.pc {
        0 => { let fv__ = f__.v.get("amount").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.amount = sdk__::convert::out_u64(fv__)?; f__.pc = 1; }
        1 => { let fv__ = f__.v.get("channel_id").ok_or_else(|| ::std::string::String::from("missing field"))?; f__.pc = 2; return ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_blockchain_Hash_t, fv__, (&raw mut d__.channel_id).cast(), f__.depth + 1))); }
        2 => { let fv__ = f__.v.get("kind").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.kind = sdk__::convert::out_text(a__, fv__)?; f__.pc = 3; }
        3 => { let fv__ = f__.v.get("metadata").ok_or_else(|| ::std::string::String::from("missing field"))?; let (p__, n__) = sdk__::convert::out_bytes(a__, fv__)?; d__.metadata = p__; d__.metadata_len = n__; f__.pc = 4; }
        4 => { let fv__ = f__.v.get("notes").ok_or_else(|| ::std::string::String::from("missing field"))?; let xs__ = fv__.as_array().ok_or_else(|| ::std::string::String::from("expected list"))?; let buf__ = a__.list::<t__::C::logos_blockchain_Deposit_note_t>(xs__.len())?; d__.notes = buf__.cast_const(); d__.notes_count = xs__.len(); if xs__.is_empty() { f__.pc = 6; } else { f__.list_dst = buf__.cast(); f__.i = 1; f__.pc = 5; return ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_blockchain_Deposit_note_t, &xs__[0], buf__.cast(), f__.depth + 2))); } }
        5 => { let xs__ = f__.v.get("notes").and_then(sdk__::cbor::Value::as_array).ok_or_else(|| ::std::string::String::from("expected list"))?; if f__.i < xs__.len() { let idx__ = f__.i; f__.i += 1; let dst__ = unsafe { f__.list_dst.cast::<t__::C::logos_blockchain_Deposit_note_t>().add(idx__) }; return ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_blockchain_Deposit_note_t, &xs__[idx__], dst__.cast(), f__.depth + 2))); } f__.pc = 6; }
        6 => { let fv__ = f__.v.get("op_id").ok_or_else(|| ::std::string::String::from("missing field"))?; f__.pc = 7; return ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_blockchain_Hash_t, fv__, (&raw mut d__.op_id).cast(), f__.depth + 1))); }
        7 => { let fv__ = f__.v.get("tx_hash").ok_or_else(|| ::std::string::String::from("missing field"))?; f__.pc = 8; return ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_blockchain_Hash_t, fv__, (&raw mut d__.tx_hash).cast(), f__.depth + 1))); }
        _ => return ::core::result::Result::Ok(::core::option::Option::None),
    } }
}

#[rustfmt::skip]
unsafe fn c_in_logos_blockchain_Fork_digest_response_t(f__: &mut sdk__::convert::InFrame, inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    if f__.pc == 1 { return ::core::result::Result::Ok(sdk__::convert::InAction::Done(inc__.unwrap())); }
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_blockchain_Fork_digest_response_t>() };
    match s__.kind {
        0 => { f__.pc = 1; ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_blockchain_Fork_digest_response_AR_Ok_t, (unsafe { &raw const s__.value.arm_Ok }).cast(), f__.depth + 1))) }
        1 => { f__.pc = 1; ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_blockchain_Fork_digest_response_AR_Unavailable_t, (unsafe { &raw const s__.value.arm_Unavailable }).cast(), f__.depth + 1))) }
        k__ => ::core::result::Result::Err(::std::format!("invalid discriminant {k__} for logos_blockchain_Fork_digest_response_t")),
    }
}

#[rustfmt::skip]
unsafe fn c_out_logos_blockchain_Fork_digest_response_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    if f__.pc == 1 { return ::core::result::Result::Ok(::core::option::Option::None); }
    f__.pc = 1;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_blockchain_Fork_digest_response_t>() };
    let arm__ = sdk__::schema::select_arm(<t__::blockchain::ForkDigestResponse as sdk__::typed::Typed>::schema(), f__.v).ok_or_else(|| ::std::string::String::from("no matching choice arm"))?;
    match arm__ {
        0 => { d__.kind = 0; ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_blockchain_Fork_digest_response_AR_Ok_t, f__.v, (unsafe { &raw mut d__.value.arm_Ok }).cast(), f__.depth + 1))) }
        1 => { d__.kind = 1; ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_blockchain_Fork_digest_response_AR_Unavailable_t, f__.v, (unsafe { &raw mut d__.value.arm_Unavailable }).cast(), f__.depth + 1))) }
        _ => ::core::result::Result::Err(::std::string::String::from("unexpected choice arm")),
    }
}

#[rustfmt::skip]
unsafe fn c_in_logos_blockchain_Generate_key_response_t(f__: &mut sdk__::convert::InFrame, inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    if f__.pc == 1 { return ::core::result::Result::Ok(sdk__::convert::InAction::Done(inc__.unwrap())); }
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_blockchain_Generate_key_response_t>() };
    match s__.kind {
        0 => { f__.pc = 1; ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_blockchain_Generate_key_response_AR_Next_start_ok_t, (unsafe { &raw const s__.value.arm_Next_start_ok }).cast(), f__.depth + 1))) }
        1 => { f__.pc = 1; ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_blockchain_Generate_key_response_AR_Unavailable_t, (unsafe { &raw const s__.value.arm_Unavailable }).cast(), f__.depth + 1))) }
        k__ => ::core::result::Result::Err(::std::format!("invalid discriminant {k__} for logos_blockchain_Generate_key_response_t")),
    }
}

#[rustfmt::skip]
unsafe fn c_out_logos_blockchain_Generate_key_response_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    if f__.pc == 1 { return ::core::result::Result::Ok(::core::option::Option::None); }
    f__.pc = 1;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_blockchain_Generate_key_response_t>() };
    let arm__ = sdk__::schema::select_arm(<t__::blockchain::GenerateKeyResponse as sdk__::typed::Typed>::schema(), f__.v).ok_or_else(|| ::std::string::String::from("no matching choice arm"))?;
    match arm__ {
        1 => { d__.kind = 0; ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_blockchain_Generate_key_response_AR_Next_start_ok_t, f__.v, (unsafe { &raw mut d__.value.arm_Next_start_ok }).cast(), f__.depth + 1))) }
        0 => { d__.kind = 1; ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_blockchain_Generate_key_response_AR_Unavailable_t, f__.v, (unsafe { &raw mut d__.value.arm_Unavailable }).cast(), f__.depth + 1))) }
        _ => ::core::result::Result::Err(::std::string::String::from("unexpected choice arm")),
    }
}

#[rustfmt::skip]
unsafe fn c_in_logos_blockchain_Header_t(f__: &mut sdk__::convert::InFrame, mut inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_blockchain_Header_t>() };
    loop { match f__.pc {
        0 => { f__.pc = 1; return ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_blockchain_Hash_t, (&raw const s__.body_root).cast(), f__.depth + 1))); }
        1 => { f__.entries.push((sdk__::cbor::Value::text("body_root"), inc__.take().unwrap())); f__.pc = 2; }
        2 => { f__.pc = 3; return ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_blockchain_Leader_proof_t, (&raw const s__.leader_proof).cast(), f__.depth + 1))); }
        3 => { f__.entries.push((sdk__::cbor::Value::text("leader_proof"), inc__.take().unwrap())); f__.pc = 4; }
        4 => { f__.pc = 5; return ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_blockchain_Header_id_t, (&raw const s__.parent).cast(), f__.depth + 1))); }
        5 => { f__.entries.push((sdk__::cbor::Value::text("parent"), inc__.take().unwrap())); f__.pc = 6; }
        6 => { f__.entries.push((sdk__::cbor::Value::text("slot"), sdk__::cbor::Value::Uint(s__.slot))); f__.pc = 7; }
        _ => return ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::Map(::core::mem::take(&mut f__.entries)))),
    } }
}

#[rustfmt::skip]
unsafe fn c_out_logos_blockchain_Header_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_blockchain_Header_t>() };
    loop { match f__.pc {
        0 => { let fv__ = f__.v.get("body_root").ok_or_else(|| ::std::string::String::from("missing field"))?; f__.pc = 1; return ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_blockchain_Hash_t, fv__, (&raw mut d__.body_root).cast(), f__.depth + 1))); }
        1 => { let fv__ = f__.v.get("leader_proof").ok_or_else(|| ::std::string::String::from("missing field"))?; f__.pc = 2; return ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_blockchain_Leader_proof_t, fv__, (&raw mut d__.leader_proof).cast(), f__.depth + 1))); }
        2 => { let fv__ = f__.v.get("parent").ok_or_else(|| ::std::string::String::from("missing field"))?; f__.pc = 3; return ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_blockchain_Header_id_t, fv__, (&raw mut d__.parent).cast(), f__.depth + 1))); }
        3 => { let fv__ = f__.v.get("slot").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.slot = sdk__::convert::out_u64(fv__)?; f__.pc = 4; }
        _ => return ::core::result::Result::Ok(::core::option::Option::None),
    } }
}

#[rustfmt::skip]
unsafe fn c_in_logos_blockchain_Known_addresses_response_t(f__: &mut sdk__::convert::InFrame, inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    if f__.pc == 1 { return ::core::result::Result::Ok(sdk__::convert::InAction::Done(inc__.unwrap())); }
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_blockchain_Known_addresses_response_t>() };
    match s__.kind {
        0 => { f__.pc = 1; ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_blockchain_Known_addresses_response_AR_Ok_t, (unsafe { &raw const s__.value.arm_Ok }).cast(), f__.depth + 1))) }
        1 => { f__.pc = 1; ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_blockchain_Known_addresses_response_AR_Unavailable_t, (unsafe { &raw const s__.value.arm_Unavailable }).cast(), f__.depth + 1))) }
        k__ => ::core::result::Result::Err(::std::format!("invalid discriminant {k__} for logos_blockchain_Known_addresses_response_t")),
    }
}

#[rustfmt::skip]
unsafe fn c_out_logos_blockchain_Known_addresses_response_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    if f__.pc == 1 { return ::core::result::Result::Ok(::core::option::Option::None); }
    f__.pc = 1;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_blockchain_Known_addresses_response_t>() };
    let arm__ = sdk__::schema::select_arm(<t__::blockchain::KnownAddressesResponse as sdk__::typed::Typed>::schema(), f__.v).ok_or_else(|| ::std::string::String::from("no matching choice arm"))?;
    match arm__ {
        0 => { d__.kind = 0; ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_blockchain_Known_addresses_response_AR_Ok_t, f__.v, (unsafe { &raw mut d__.value.arm_Ok }).cast(), f__.depth + 1))) }
        1 => { d__.kind = 1; ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_blockchain_Known_addresses_response_AR_Unavailable_t, f__.v, (unsafe { &raw mut d__.value.arm_Unavailable }).cast(), f__.depth + 1))) }
        _ => ::core::result::Result::Err(::std::string::String::from("unexpected choice arm")),
    }
}

#[rustfmt::skip]
unsafe fn c_in_logos_blockchain_Leader_aged_notes_response_AR_Ok_t(f__: &mut sdk__::convert::InFrame, mut inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_blockchain_Leader_aged_notes_response_AR_Ok_t>() };
    loop { match f__.pc {
        0 => { let n__ = sdk__::arena::counted(s__.notes, s__.notes_count)?; if n__ == 0 { f__.entries.push((sdk__::cbor::Value::text("notes"), sdk__::cbor::Value::Array(::std::vec::Vec::new()))); f__.pc = 2; } else { f__.list = ::std::vec::Vec::with_capacity(n__); f__.i = 1; f__.pc = 1; return ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_blockchain_Leader_aged_note_t, s__.notes.cast(), f__.depth + 2))); } }
        1 => { if let ::core::option::Option::Some(v__) = inc__.take() { f__.list.push(v__); } if f__.i < s__.notes_count { let idx__ = f__.i; f__.i += 1; return ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_blockchain_Leader_aged_note_t, unsafe { s__.notes.add(idx__) }.cast(), f__.depth + 2))); } f__.entries.push((sdk__::cbor::Value::text("notes"), sdk__::cbor::Value::Array(::core::mem::take(&mut f__.list)))); f__.pc = 2; }
        2 => { f__.entries.push((sdk__::cbor::Value::text("status"), unsafe { sdk__::arena::in_text(s__.status)? })); f__.pc = 3; }
        3 => { f__.pc = 4; return ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_blockchain_Header_id_t, (&raw const s__.tip).cast(), f__.depth + 1))); }
        4 => { f__.entries.push((sdk__::cbor::Value::text("tip"), inc__.take().unwrap())); f__.pc = 5; }
        5 => { f__.entries.push((sdk__::cbor::Value::text("total_value"), sdk__::cbor::Value::Uint(s__.total_value))); f__.pc = 6; }
        _ => return ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::Map(::core::mem::take(&mut f__.entries)))),
    } }
}

#[rustfmt::skip]
unsafe fn c_out_logos_blockchain_Leader_aged_notes_response_AR_Ok_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_blockchain_Leader_aged_notes_response_AR_Ok_t>() };
    loop { match f__.pc {
        0 => { let fv__ = f__.v.get("notes").ok_or_else(|| ::std::string::String::from("missing field"))?; let xs__ = fv__.as_array().ok_or_else(|| ::std::string::String::from("expected list"))?; let buf__ = a__.list::<t__::C::logos_blockchain_Leader_aged_note_t>(xs__.len())?; d__.notes = buf__.cast_const(); d__.notes_count = xs__.len(); if xs__.is_empty() { f__.pc = 2; } else { f__.list_dst = buf__.cast(); f__.i = 1; f__.pc = 1; return ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_blockchain_Leader_aged_note_t, &xs__[0], buf__.cast(), f__.depth + 2))); } }
        1 => { let xs__ = f__.v.get("notes").and_then(sdk__::cbor::Value::as_array).ok_or_else(|| ::std::string::String::from("expected list"))?; if f__.i < xs__.len() { let idx__ = f__.i; f__.i += 1; let dst__ = unsafe { f__.list_dst.cast::<t__::C::logos_blockchain_Leader_aged_note_t>().add(idx__) }; return ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_blockchain_Leader_aged_note_t, &xs__[idx__], dst__.cast(), f__.depth + 2))); } f__.pc = 2; }
        2 => { let fv__ = f__.v.get("status").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.status = sdk__::convert::out_text(a__, fv__)?; f__.pc = 3; }
        3 => { let fv__ = f__.v.get("tip").ok_or_else(|| ::std::string::String::from("missing field"))?; f__.pc = 4; return ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_blockchain_Header_id_t, fv__, (&raw mut d__.tip).cast(), f__.depth + 1))); }
        4 => { let fv__ = f__.v.get("total_value").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.total_value = sdk__::convert::out_u64(fv__)?; f__.pc = 5; }
        _ => return ::core::result::Result::Ok(::core::option::Option::None),
    } }
}

#[rustfmt::skip]
unsafe fn c_in_logos_blockchain_Leader_claim_response_t(f__: &mut sdk__::convert::InFrame, inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    if f__.pc == 1 { return ::core::result::Result::Ok(sdk__::convert::InAction::Done(inc__.unwrap())); }
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_blockchain_Leader_claim_response_t>() };
    match s__.kind {
        0 => { f__.pc = 1; ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_blockchain_Leader_claim_response_AR_Submitted_t, (unsafe { &raw const s__.value.arm_Submitted }).cast(), f__.depth + 1))) }
        1 => { f__.pc = 1; ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_blockchain_Leader_claim_response_AR_Unavailable_t, (unsafe { &raw const s__.value.arm_Unavailable }).cast(), f__.depth + 1))) }
        k__ => ::core::result::Result::Err(::std::format!("invalid discriminant {k__} for logos_blockchain_Leader_claim_response_t")),
    }
}

#[rustfmt::skip]
unsafe fn c_out_logos_blockchain_Leader_claim_response_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    if f__.pc == 1 { return ::core::result::Result::Ok(::core::option::Option::None); }
    f__.pc = 1;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_blockchain_Leader_claim_response_t>() };
    let arm__ = sdk__::schema::select_arm(<t__::blockchain::LeaderClaimResponse as sdk__::typed::Typed>::schema(), f__.v).ok_or_else(|| ::std::string::String::from("no matching choice arm"))?;
    match arm__ {
        0 => { d__.kind = 0; ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_blockchain_Leader_claim_response_AR_Submitted_t, f__.v, (unsafe { &raw mut d__.value.arm_Submitted }).cast(), f__.depth + 1))) }
        1 => { d__.kind = 1; ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_blockchain_Leader_claim_response_AR_Unavailable_t, f__.v, (unsafe { &raw mut d__.value.arm_Unavailable }).cast(), f__.depth + 1))) }
        _ => ::core::result::Result::Err(::std::string::String::from("unexpected choice arm")),
    }
}

#[rustfmt::skip]
unsafe fn c_in_logos_blockchain_Network_info_response_t(f__: &mut sdk__::convert::InFrame, inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    if f__.pc == 1 { return ::core::result::Result::Ok(sdk__::convert::InAction::Done(inc__.unwrap())); }
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_blockchain_Network_info_response_t>() };
    match s__.kind {
        0 => { f__.pc = 1; ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_blockchain_Network_info_response_AR_Ok_t, (unsafe { &raw const s__.value.arm_Ok }).cast(), f__.depth + 1))) }
        1 => { f__.pc = 1; ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_blockchain_Network_info_response_AR_Unavailable_t, (unsafe { &raw const s__.value.arm_Unavailable }).cast(), f__.depth + 1))) }
        k__ => ::core::result::Result::Err(::std::format!("invalid discriminant {k__} for logos_blockchain_Network_info_response_t")),
    }
}

#[rustfmt::skip]
unsafe fn c_out_logos_blockchain_Network_info_response_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    if f__.pc == 1 { return ::core::result::Result::Ok(::core::option::Option::None); }
    f__.pc = 1;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_blockchain_Network_info_response_t>() };
    let arm__ = sdk__::schema::select_arm(<t__::blockchain::NetworkInfoResponse as sdk__::typed::Typed>::schema(), f__.v).ok_or_else(|| ::std::string::String::from("no matching choice arm"))?;
    match arm__ {
        1 => { d__.kind = 0; ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_blockchain_Network_info_response_AR_Ok_t, f__.v, (unsafe { &raw mut d__.value.arm_Ok }).cast(), f__.depth + 1))) }
        0 => { d__.kind = 1; ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_blockchain_Network_info_response_AR_Unavailable_t, f__.v, (unsafe { &raw mut d__.value.arm_Unavailable }).cast(), f__.depth + 1))) }
        _ => ::core::result::Result::Err(::std::string::String::from("unexpected choice arm")),
    }
}

#[rustfmt::skip]
unsafe fn c_in_logos_blockchain_Node_info_response_t(f__: &mut sdk__::convert::InFrame, inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    if f__.pc == 1 { return ::core::result::Result::Ok(sdk__::convert::InAction::Done(inc__.unwrap())); }
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_blockchain_Node_info_response_t>() };
    match s__.kind {
        0 => { f__.pc = 1; ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_blockchain_Node_info_response_AR_Ok_t, (unsafe { &raw const s__.value.arm_Ok }).cast(), f__.depth + 1))) }
        1 => { f__.pc = 1; ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_blockchain_Node_info_response_AR_Unavailable_t, (unsafe { &raw const s__.value.arm_Unavailable }).cast(), f__.depth + 1))) }
        k__ => ::core::result::Result::Err(::std::format!("invalid discriminant {k__} for logos_blockchain_Node_info_response_t")),
    }
}

#[rustfmt::skip]
unsafe fn c_out_logos_blockchain_Node_info_response_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    if f__.pc == 1 { return ::core::result::Result::Ok(::core::option::Option::None); }
    f__.pc = 1;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_blockchain_Node_info_response_t>() };
    let arm__ = sdk__::schema::select_arm(<t__::blockchain::NodeInfoResponse as sdk__::typed::Typed>::schema(), f__.v).ok_or_else(|| ::std::string::String::from("no matching choice arm"))?;
    match arm__ {
        1 => { d__.kind = 0; ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_blockchain_Node_info_response_AR_Ok_t, f__.v, (unsafe { &raw mut d__.value.arm_Ok }).cast(), f__.depth + 1))) }
        0 => { d__.kind = 1; ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_blockchain_Node_info_response_AR_Unavailable_t, f__.v, (unsafe { &raw mut d__.value.arm_Unavailable }).cast(), f__.depth + 1))) }
        _ => ::core::result::Result::Err(::std::string::String::from("unexpected choice arm")),
    }
}

#[rustfmt::skip]
unsafe fn c_in_logos_blockchain_Open_metrics_response_t(f__: &mut sdk__::convert::InFrame, inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    if f__.pc == 1 { return ::core::result::Result::Ok(sdk__::convert::InAction::Done(inc__.unwrap())); }
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_blockchain_Open_metrics_response_t>() };
    match s__.kind {
        0 => { f__.pc = 1; ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_blockchain_Open_metrics_response_AR_Ok_t, (unsafe { &raw const s__.value.arm_Ok }).cast(), f__.depth + 1))) }
        1 => { f__.pc = 1; ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_blockchain_Open_metrics_response_AR_Unavailable_t, (unsafe { &raw const s__.value.arm_Unavailable }).cast(), f__.depth + 1))) }
        k__ => ::core::result::Result::Err(::std::format!("invalid discriminant {k__} for logos_blockchain_Open_metrics_response_t")),
    }
}

#[rustfmt::skip]
unsafe fn c_out_logos_blockchain_Open_metrics_response_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    if f__.pc == 1 { return ::core::result::Result::Ok(::core::option::Option::None); }
    f__.pc = 1;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_blockchain_Open_metrics_response_t>() };
    let arm__ = sdk__::schema::select_arm(<t__::blockchain::OpenMetricsResponse as sdk__::typed::Typed>::schema(), f__.v).ok_or_else(|| ::std::string::String::from("no matching choice arm"))?;
    match arm__ {
        0 => { d__.kind = 0; ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_blockchain_Open_metrics_response_AR_Ok_t, f__.v, (unsafe { &raw mut d__.value.arm_Ok }).cast(), f__.depth + 1))) }
        1 => { d__.kind = 1; ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_blockchain_Open_metrics_response_AR_Unavailable_t, f__.v, (unsafe { &raw mut d__.value.arm_Unavailable }).cast(), f__.depth + 1))) }
        _ => ::core::result::Result::Err(::std::string::String::from("unexpected choice arm")),
    }
}

#[rustfmt::skip]
unsafe fn c_in_logos_blockchain_Participation_data_response_AR_Ok_t(f__: &mut sdk__::convert::InFrame, mut inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_blockchain_Participation_data_response_AR_Ok_t>() };
    loop { match f__.pc {
        0 => { if !s__.has_blend { f__.pc = 2; continue; } f__.pc = 1; return ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_blockchain_Blend_participation_t, (&raw const s__.blend).cast(), f__.depth + 1))); }
        1 => { f__.entries.push((sdk__::cbor::Value::text("blend"), inc__.take().unwrap())); f__.pc = 2; }
        2 => { f__.pc = 3; return ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_blockchain_Key_t, (&raw const s__.leader_funding_key).cast(), f__.depth + 1))); }
        3 => { f__.entries.push((sdk__::cbor::Value::text("leader_funding_key"), inc__.take().unwrap())); f__.pc = 4; }
        4 => { f__.pc = 5; return ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_blockchain_Key_t, (&raw const s__.sdp_funding_key).cast(), f__.depth + 1))); }
        5 => { f__.entries.push((sdk__::cbor::Value::text("sdp_funding_key"), inc__.take().unwrap())); f__.pc = 6; }
        6 => { f__.pc = 7; return ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_blockchain_Key_t, (&raw const s__.stake_key).cast(), f__.depth + 1))); }
        7 => { f__.entries.push((sdk__::cbor::Value::text("stake_key"), inc__.take().unwrap())); f__.pc = 8; }
        8 => { f__.entries.push((sdk__::cbor::Value::text("status"), unsafe { sdk__::arena::in_text(s__.status)? })); f__.pc = 9; }
        _ => return ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::Map(::core::mem::take(&mut f__.entries)))),
    } }
}

#[rustfmt::skip]
unsafe fn c_out_logos_blockchain_Participation_data_response_AR_Ok_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_blockchain_Participation_data_response_AR_Ok_t>() };
    loop { match f__.pc {
        0 => { let ::core::option::Option::Some(fv__) = f__.v.get("blend") else { d__.has_blend = false; f__.pc = 1; continue; }; d__.has_blend = true; f__.pc = 1; return ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_blockchain_Blend_participation_t, fv__, (&raw mut d__.blend).cast(), f__.depth + 1))); }
        1 => { let fv__ = f__.v.get("leader_funding_key").ok_or_else(|| ::std::string::String::from("missing field"))?; f__.pc = 2; return ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_blockchain_Key_t, fv__, (&raw mut d__.leader_funding_key).cast(), f__.depth + 1))); }
        2 => { let fv__ = f__.v.get("sdp_funding_key").ok_or_else(|| ::std::string::String::from("missing field"))?; f__.pc = 3; return ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_blockchain_Key_t, fv__, (&raw mut d__.sdp_funding_key).cast(), f__.depth + 1))); }
        3 => { let fv__ = f__.v.get("stake_key").ok_or_else(|| ::std::string::String::from("missing field"))?; f__.pc = 4; return ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_blockchain_Key_t, fv__, (&raw mut d__.stake_key).cast(), f__.depth + 1))); }
        4 => { let fv__ = f__.v.get("status").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.status = sdk__::convert::out_text(a__, fv__)?; f__.pc = 5; }
        _ => return ::core::result::Result::Ok(::core::option::Option::None),
    } }
}

#[rustfmt::skip]
unsafe fn c_in_logos_blockchain_Pow_auto_claim_t(f__: &mut sdk__::convert::InFrame, mut inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_blockchain_Pow_auto_claim_t>() };
    loop { match f__.pc {
        0 => { f__.entries.push((sdk__::cbor::Value::text("armed"), sdk__::cbor::Value::Bool(s__.armed))); f__.pc = 1; }
        1 => { let n__ = sdk__::arena::counted(s__.targets, s__.targets_count)?; if n__ == 0 { f__.entries.push((sdk__::cbor::Value::text("targets"), sdk__::cbor::Value::Array(::std::vec::Vec::new()))); f__.pc = 3; } else { f__.list = ::std::vec::Vec::with_capacity(n__); f__.i = 1; f__.pc = 2; return ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_blockchain_Pow_claim_target_t, s__.targets.cast(), f__.depth + 2))); } }
        2 => { if let ::core::option::Option::Some(v__) = inc__.take() { f__.list.push(v__); } if f__.i < s__.targets_count { let idx__ = f__.i; f__.i += 1; return ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_blockchain_Pow_claim_target_t, unsafe { s__.targets.add(idx__) }.cast(), f__.depth + 2))); } f__.entries.push((sdk__::cbor::Value::text("targets"), sdk__::cbor::Value::Array(::core::mem::take(&mut f__.list)))); f__.pc = 3; }
        3 => { f__.entries.push((sdk__::cbor::Value::text("tick"), sdk__::cbor::Value::Uint(s__.tick))); f__.pc = 4; }
        4 => { f__.pc = 5; return ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_blockchain_Tick_unit_t, (&raw const s__.tick_unit).cast(), f__.depth + 1))); }
        5 => { f__.entries.push((sdk__::cbor::Value::text("tick_unit"), inc__.take().unwrap())); f__.pc = 6; }
        _ => return ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::Map(::core::mem::take(&mut f__.entries)))),
    } }
}

#[rustfmt::skip]
unsafe fn c_out_logos_blockchain_Pow_auto_claim_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_blockchain_Pow_auto_claim_t>() };
    loop { match f__.pc {
        0 => { let fv__ = f__.v.get("armed").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.armed = sdk__::convert::out_bool(fv__)?; f__.pc = 1; }
        1 => { let fv__ = f__.v.get("targets").ok_or_else(|| ::std::string::String::from("missing field"))?; let xs__ = fv__.as_array().ok_or_else(|| ::std::string::String::from("expected list"))?; let buf__ = a__.list::<t__::C::logos_blockchain_Pow_claim_target_t>(xs__.len())?; d__.targets = buf__.cast_const(); d__.targets_count = xs__.len(); if xs__.is_empty() { f__.pc = 3; } else { f__.list_dst = buf__.cast(); f__.i = 1; f__.pc = 2; return ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_blockchain_Pow_claim_target_t, &xs__[0], buf__.cast(), f__.depth + 2))); } }
        2 => { let xs__ = f__.v.get("targets").and_then(sdk__::cbor::Value::as_array).ok_or_else(|| ::std::string::String::from("expected list"))?; if f__.i < xs__.len() { let idx__ = f__.i; f__.i += 1; let dst__ = unsafe { f__.list_dst.cast::<t__::C::logos_blockchain_Pow_claim_target_t>().add(idx__) }; return ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_blockchain_Pow_claim_target_t, &xs__[idx__], dst__.cast(), f__.depth + 2))); } f__.pc = 3; }
        3 => { let fv__ = f__.v.get("tick").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.tick = sdk__::convert::out_u64(fv__)?; f__.pc = 4; }
        4 => { let fv__ = f__.v.get("tick_unit").ok_or_else(|| ::std::string::String::from("missing field"))?; f__.pc = 5; return ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_blockchain_Tick_unit_t, fv__, (&raw mut d__.tick_unit).cast(), f__.depth + 1))); }
        _ => return ::core::result::Result::Ok(::core::option::Option::None),
    } }
}

#[rustfmt::skip]
unsafe fn c_in_logos_blockchain_Pow_claim_response_t(f__: &mut sdk__::convert::InFrame, inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    if f__.pc == 1 { return ::core::result::Result::Ok(sdk__::convert::InAction::Done(inc__.unwrap())); }
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_blockchain_Pow_claim_response_t>() };
    match s__.kind {
        0 => { f__.pc = 1; ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_blockchain_Pow_claim_response_AR_Submitted_t, (unsafe { &raw const s__.value.arm_Submitted }).cast(), f__.depth + 1))) }
        1 => { f__.pc = 1; ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_blockchain_Pow_claim_response_AR_Unavailable_t, (unsafe { &raw const s__.value.arm_Unavailable }).cast(), f__.depth + 1))) }
        k__ => ::core::result::Result::Err(::std::format!("invalid discriminant {k__} for logos_blockchain_Pow_claim_response_t")),
    }
}

#[rustfmt::skip]
unsafe fn c_out_logos_blockchain_Pow_claim_response_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    if f__.pc == 1 { return ::core::result::Result::Ok(::core::option::Option::None); }
    f__.pc = 1;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_blockchain_Pow_claim_response_t>() };
    let arm__ = sdk__::schema::select_arm(<t__::blockchain::PowClaimResponse as sdk__::typed::Typed>::schema(), f__.v).ok_or_else(|| ::std::string::String::from("no matching choice arm"))?;
    match arm__ {
        0 => { d__.kind = 0; ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_blockchain_Pow_claim_response_AR_Submitted_t, f__.v, (unsafe { &raw mut d__.value.arm_Submitted }).cast(), f__.depth + 1))) }
        1 => { d__.kind = 1; ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_blockchain_Pow_claim_response_AR_Unavailable_t, f__.v, (unsafe { &raw mut d__.value.arm_Unavailable }).cast(), f__.depth + 1))) }
        _ => ::core::result::Result::Err(::std::string::String::from("unexpected choice arm")),
    }
}

#[rustfmt::skip]
unsafe fn c_in_logos_blockchain_Pow_claimable_rewards_response_t(f__: &mut sdk__::convert::InFrame, inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    if f__.pc == 1 { return ::core::result::Result::Ok(sdk__::convert::InAction::Done(inc__.unwrap())); }
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_blockchain_Pow_claimable_rewards_response_t>() };
    match s__.kind {
        0 => { f__.pc = 1; ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_blockchain_Pow_claimable_rewards_response_AR_Ok_t, (unsafe { &raw const s__.value.arm_Ok }).cast(), f__.depth + 1))) }
        1 => { f__.pc = 1; ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_blockchain_Pow_claimable_rewards_response_AR_Unavailable_t, (unsafe { &raw const s__.value.arm_Unavailable }).cast(), f__.depth + 1))) }
        k__ => ::core::result::Result::Err(::std::format!("invalid discriminant {k__} for logos_blockchain_Pow_claimable_rewards_response_t")),
    }
}

#[rustfmt::skip]
unsafe fn c_out_logos_blockchain_Pow_claimable_rewards_response_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    if f__.pc == 1 { return ::core::result::Result::Ok(::core::option::Option::None); }
    f__.pc = 1;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_blockchain_Pow_claimable_rewards_response_t>() };
    let arm__ = sdk__::schema::select_arm(<t__::blockchain::PowClaimableRewardsResponse as sdk__::typed::Typed>::schema(), f__.v).ok_or_else(|| ::std::string::String::from("no matching choice arm"))?;
    match arm__ {
        1 => { d__.kind = 0; ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_blockchain_Pow_claimable_rewards_response_AR_Ok_t, f__.v, (unsafe { &raw mut d__.value.arm_Ok }).cast(), f__.depth + 1))) }
        0 => { d__.kind = 1; ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_blockchain_Pow_claimable_rewards_response_AR_Unavailable_t, f__.v, (unsafe { &raw mut d__.value.arm_Unavailable }).cast(), f__.depth + 1))) }
        _ => ::core::result::Result::Err(::std::string::String::from("unexpected choice arm")),
    }
}

#[rustfmt::skip]
unsafe fn c_in_logos_blockchain_Pow_start_mining_response_t(f__: &mut sdk__::convert::InFrame, inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    if f__.pc == 1 { return ::core::result::Result::Ok(sdk__::convert::InAction::Done(inc__.unwrap())); }
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_blockchain_Pow_start_mining_response_t>() };
    match s__.kind {
        0 => { f__.pc = 1; ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_blockchain_Pow_start_mining_response_AR_Ok_t, (unsafe { &raw const s__.value.arm_Ok }).cast(), f__.depth + 1))) }
        1 => { f__.pc = 1; ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_blockchain_Pow_start_mining_response_AR_Unavailable_t, (unsafe { &raw const s__.value.arm_Unavailable }).cast(), f__.depth + 1))) }
        k__ => ::core::result::Result::Err(::std::format!("invalid discriminant {k__} for logos_blockchain_Pow_start_mining_response_t")),
    }
}

#[rustfmt::skip]
unsafe fn c_out_logos_blockchain_Pow_start_mining_response_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    if f__.pc == 1 { return ::core::result::Result::Ok(::core::option::Option::None); }
    f__.pc = 1;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_blockchain_Pow_start_mining_response_t>() };
    let arm__ = sdk__::schema::select_arm(<t__::blockchain::PowStartMiningResponse as sdk__::typed::Typed>::schema(), f__.v).ok_or_else(|| ::std::string::String::from("no matching choice arm"))?;
    match arm__ {
        0 => { d__.kind = 0; ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_blockchain_Pow_start_mining_response_AR_Ok_t, f__.v, (unsafe { &raw mut d__.value.arm_Ok }).cast(), f__.depth + 1))) }
        1 => { d__.kind = 1; ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_blockchain_Pow_start_mining_response_AR_Unavailable_t, f__.v, (unsafe { &raw mut d__.value.arm_Unavailable }).cast(), f__.depth + 1))) }
        _ => ::core::result::Result::Err(::std::string::String::from("unexpected choice arm")),
    }
}

#[rustfmt::skip]
unsafe fn c_in_logos_blockchain_Pow_stop_mining_response_t(f__: &mut sdk__::convert::InFrame, inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    if f__.pc == 1 { return ::core::result::Result::Ok(sdk__::convert::InAction::Done(inc__.unwrap())); }
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_blockchain_Pow_stop_mining_response_t>() };
    match s__.kind {
        0 => { f__.pc = 1; ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_blockchain_Pow_stop_mining_response_AR_Ok_t, (unsafe { &raw const s__.value.arm_Ok }).cast(), f__.depth + 1))) }
        1 => { f__.pc = 1; ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_blockchain_Pow_stop_mining_response_AR_Unavailable_t, (unsafe { &raw const s__.value.arm_Unavailable }).cast(), f__.depth + 1))) }
        k__ => ::core::result::Result::Err(::std::format!("invalid discriminant {k__} for logos_blockchain_Pow_stop_mining_response_t")),
    }
}

#[rustfmt::skip]
unsafe fn c_out_logos_blockchain_Pow_stop_mining_response_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    if f__.pc == 1 { return ::core::result::Result::Ok(::core::option::Option::None); }
    f__.pc = 1;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_blockchain_Pow_stop_mining_response_t>() };
    let arm__ = sdk__::schema::select_arm(<t__::blockchain::PowStopMiningResponse as sdk__::typed::Typed>::schema(), f__.v).ok_or_else(|| ::std::string::String::from("no matching choice arm"))?;
    match arm__ {
        0 => { d__.kind = 0; ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_blockchain_Pow_stop_mining_response_AR_Ok_t, f__.v, (unsafe { &raw mut d__.value.arm_Ok }).cast(), f__.depth + 1))) }
        1 => { d__.kind = 1; ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_blockchain_Pow_stop_mining_response_AR_Unavailable_t, f__.v, (unsafe { &raw mut d__.value.arm_Unavailable }).cast(), f__.depth + 1))) }
        _ => ::core::result::Result::Err(::std::string::String::from("unexpected choice arm")),
    }
}

#[rustfmt::skip]
unsafe fn c_in_logos_blockchain_Sdp_active_op_t(f__: &mut sdk__::convert::InFrame, mut inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_blockchain_Sdp_active_op_t>() };
    loop { match f__.pc {
        0 => { f__.pc = 1; return ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_blockchain_Blend_activity_proof_t, (&raw const s__.activity).cast(), f__.depth + 1))); }
        1 => { f__.entries.push((sdk__::cbor::Value::text("activity"), inc__.take().unwrap())); f__.pc = 2; }
        2 => { f__.pc = 3; return ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_blockchain_Hash_t, (&raw const s__.declaration_id).cast(), f__.depth + 1))); }
        3 => { f__.entries.push((sdk__::cbor::Value::text("declaration_id"), inc__.take().unwrap())); f__.pc = 4; }
        4 => { f__.entries.push((sdk__::cbor::Value::text("kind"), unsafe { sdk__::arena::in_text(s__.kind)? })); f__.pc = 5; }
        5 => { f__.entries.push((sdk__::cbor::Value::text("nonce"), sdk__::cbor::Value::Uint(s__.nonce))); f__.pc = 6; }
        _ => return ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::Map(::core::mem::take(&mut f__.entries)))),
    } }
}

#[rustfmt::skip]
unsafe fn c_out_logos_blockchain_Sdp_active_op_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_blockchain_Sdp_active_op_t>() };
    loop { match f__.pc {
        0 => { let fv__ = f__.v.get("activity").ok_or_else(|| ::std::string::String::from("missing field"))?; f__.pc = 1; return ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_blockchain_Blend_activity_proof_t, fv__, (&raw mut d__.activity).cast(), f__.depth + 1))); }
        1 => { let fv__ = f__.v.get("declaration_id").ok_or_else(|| ::std::string::String::from("missing field"))?; f__.pc = 2; return ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_blockchain_Hash_t, fv__, (&raw mut d__.declaration_id).cast(), f__.depth + 1))); }
        2 => { let fv__ = f__.v.get("kind").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.kind = sdk__::convert::out_text(a__, fv__)?; f__.pc = 3; }
        3 => { let fv__ = f__.v.get("nonce").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.nonce = sdk__::convert::out_u64(fv__)?; f__.pc = 4; }
        _ => return ::core::result::Result::Ok(::core::option::Option::None),
    } }
}

#[rustfmt::skip]
unsafe fn c_in_logos_blockchain_Spend_status_response_t(f__: &mut sdk__::convert::InFrame, inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    if f__.pc == 1 { return ::core::result::Result::Ok(sdk__::convert::InAction::Done(inc__.unwrap())); }
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_blockchain_Spend_status_response_t>() };
    match s__.kind {
        0 => { f__.pc = 1; ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_blockchain_Spend_status_response_AR_Declared_t, (unsafe { &raw const s__.value.arm_Declared }).cast(), f__.depth + 1))) }
        1 => { f__.pc = 1; ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_blockchain_Spend_status_response_AR_Failed_t, (unsafe { &raw const s__.value.arm_Failed }).cast(), f__.depth + 1))) }
        2 => { f__.pc = 1; ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_blockchain_Spend_status_response_AR_Included_t, (unsafe { &raw const s__.value.arm_Included }).cast(), f__.depth + 1))) }
        3 => { f__.pc = 1; ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_blockchain_Spend_status_response_AR_Interrupted_t, (unsafe { &raw const s__.value.arm_Interrupted }).cast(), f__.depth + 1))) }
        4 => { f__.pc = 1; ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_blockchain_Spend_status_response_AR_Running_t, (unsafe { &raw const s__.value.arm_Running }).cast(), f__.depth + 1))) }
        5 => { f__.pc = 1; ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_blockchain_Spend_status_response_AR_Submitted_t, (unsafe { &raw const s__.value.arm_Submitted }).cast(), f__.depth + 1))) }
        6 => { f__.pc = 1; ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_blockchain_Spend_status_response_AR_Unavailable_t, (unsafe { &raw const s__.value.arm_Unavailable }).cast(), f__.depth + 1))) }
        7 => { f__.pc = 1; ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_blockchain_Spend_status_response_AR_Unknown_t, (unsafe { &raw const s__.value.arm_Unknown }).cast(), f__.depth + 1))) }
        8 => { f__.pc = 1; ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_blockchain_Spend_status_response_AR_Withdrawn_t, (unsafe { &raw const s__.value.arm_Withdrawn }).cast(), f__.depth + 1))) }
        k__ => ::core::result::Result::Err(::std::format!("invalid discriminant {k__} for logos_blockchain_Spend_status_response_t")),
    }
}

#[rustfmt::skip]
unsafe fn c_out_logos_blockchain_Spend_status_response_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    if f__.pc == 1 { return ::core::result::Result::Ok(::core::option::Option::None); }
    f__.pc = 1;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_blockchain_Spend_status_response_t>() };
    let arm__ = sdk__::schema::select_arm(<t__::blockchain::SpendStatusResponse as sdk__::typed::Typed>::schema(), f__.v).ok_or_else(|| ::std::string::String::from("no matching choice arm"))?;
    match arm__ {
        5 => { d__.kind = 0; ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_blockchain_Spend_status_response_AR_Declared_t, f__.v, (unsafe { &raw mut d__.value.arm_Declared }).cast(), f__.depth + 1))) }
        3 => { d__.kind = 1; ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_blockchain_Spend_status_response_AR_Failed_t, f__.v, (unsafe { &raw mut d__.value.arm_Failed }).cast(), f__.depth + 1))) }
        8 => { d__.kind = 2; ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_blockchain_Spend_status_response_AR_Included_t, f__.v, (unsafe { &raw mut d__.value.arm_Included }).cast(), f__.depth + 1))) }
        2 => { d__.kind = 3; ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_blockchain_Spend_status_response_AR_Interrupted_t, f__.v, (unsafe { &raw mut d__.value.arm_Interrupted }).cast(), f__.depth + 1))) }
        0 => { d__.kind = 4; ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_blockchain_Spend_status_response_AR_Running_t, f__.v, (unsafe { &raw mut d__.value.arm_Running }).cast(), f__.depth + 1))) }
        4 => { d__.kind = 5; ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_blockchain_Spend_status_response_AR_Submitted_t, f__.v, (unsafe { &raw mut d__.value.arm_Submitted }).cast(), f__.depth + 1))) }
        6 => { d__.kind = 6; ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_blockchain_Spend_status_response_AR_Unavailable_t, f__.v, (unsafe { &raw mut d__.value.arm_Unavailable }).cast(), f__.depth + 1))) }
        1 => { d__.kind = 7; ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_blockchain_Spend_status_response_AR_Unknown_t, f__.v, (unsafe { &raw mut d__.value.arm_Unknown }).cast(), f__.depth + 1))) }
        7 => { d__.kind = 8; ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_blockchain_Spend_status_response_AR_Withdrawn_t, f__.v, (unsafe { &raw mut d__.value.arm_Withdrawn }).cast(), f__.depth + 1))) }
        _ => ::core::result::Result::Err(::std::string::String::from("unexpected choice arm")),
    }
}

#[rustfmt::skip]
unsafe fn c_in_logos_blockchain_Submit_signed_transaction_response_t(f__: &mut sdk__::convert::InFrame, inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    if f__.pc == 1 { return ::core::result::Result::Ok(sdk__::convert::InAction::Done(inc__.unwrap())); }
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_blockchain_Submit_signed_transaction_response_t>() };
    match s__.kind {
        0 => { f__.pc = 1; ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_blockchain_Submit_signed_transaction_response_AR_Submitted_t, (unsafe { &raw const s__.value.arm_Submitted }).cast(), f__.depth + 1))) }
        1 => { f__.pc = 1; ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_blockchain_Submit_signed_transaction_response_AR_Unavailable_t, (unsafe { &raw const s__.value.arm_Unavailable }).cast(), f__.depth + 1))) }
        k__ => ::core::result::Result::Err(::std::format!("invalid discriminant {k__} for logos_blockchain_Submit_signed_transaction_response_t")),
    }
}

#[rustfmt::skip]
unsafe fn c_out_logos_blockchain_Submit_signed_transaction_response_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    if f__.pc == 1 { return ::core::result::Result::Ok(::core::option::Option::None); }
    f__.pc = 1;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_blockchain_Submit_signed_transaction_response_t>() };
    let arm__ = sdk__::schema::select_arm(<t__::blockchain::SubmitSignedTransactionResponse as sdk__::typed::Typed>::schema(), f__.v).ok_or_else(|| ::std::string::String::from("no matching choice arm"))?;
    match arm__ {
        0 => { d__.kind = 0; ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_blockchain_Submit_signed_transaction_response_AR_Submitted_t, f__.v, (unsafe { &raw mut d__.value.arm_Submitted }).cast(), f__.depth + 1))) }
        1 => { d__.kind = 1; ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_blockchain_Submit_signed_transaction_response_AR_Unavailable_t, f__.v, (unsafe { &raw mut d__.value.arm_Unavailable }).cast(), f__.depth + 1))) }
        _ => ::core::result::Result::Err(::std::string::String::from("unexpected choice arm")),
    }
}

#[rustfmt::skip]
unsafe fn c_in_logos_blockchain_Time_info_response_t(f__: &mut sdk__::convert::InFrame, inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    if f__.pc == 1 { return ::core::result::Result::Ok(sdk__::convert::InAction::Done(inc__.unwrap())); }
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_blockchain_Time_info_response_t>() };
    match s__.kind {
        0 => { f__.pc = 1; ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_blockchain_Time_info_response_AR_Ok_t, (unsafe { &raw const s__.value.arm_Ok }).cast(), f__.depth + 1))) }
        1 => { f__.pc = 1; ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_blockchain_Time_info_response_AR_Unavailable_t, (unsafe { &raw const s__.value.arm_Unavailable }).cast(), f__.depth + 1))) }
        k__ => ::core::result::Result::Err(::std::format!("invalid discriminant {k__} for logos_blockchain_Time_info_response_t")),
    }
}

#[rustfmt::skip]
unsafe fn c_out_logos_blockchain_Time_info_response_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    if f__.pc == 1 { return ::core::result::Result::Ok(::core::option::Option::None); }
    f__.pc = 1;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_blockchain_Time_info_response_t>() };
    let arm__ = sdk__::schema::select_arm(<t__::blockchain::TimeInfoResponse as sdk__::typed::Typed>::schema(), f__.v).ok_or_else(|| ::std::string::String::from("no matching choice arm"))?;
    match arm__ {
        1 => { d__.kind = 0; ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_blockchain_Time_info_response_AR_Ok_t, f__.v, (unsafe { &raw mut d__.value.arm_Ok }).cast(), f__.depth + 1))) }
        0 => { d__.kind = 1; ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_blockchain_Time_info_response_AR_Unavailable_t, f__.v, (unsafe { &raw mut d__.value.arm_Unavailable }).cast(), f__.depth + 1))) }
        _ => ::core::result::Result::Err(::std::string::String::from("unexpected choice arm")),
    }
}

#[rustfmt::skip]
unsafe fn c_in_logos_blockchain_Transfer_funds_response_t(f__: &mut sdk__::convert::InFrame, inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    if f__.pc == 1 { return ::core::result::Result::Ok(sdk__::convert::InAction::Done(inc__.unwrap())); }
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_blockchain_Transfer_funds_response_t>() };
    match s__.kind {
        0 => { f__.pc = 1; ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_blockchain_Transfer_funds_response_AR_Submitted_t, (unsafe { &raw const s__.value.arm_Submitted }).cast(), f__.depth + 1))) }
        1 => { f__.pc = 1; ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_blockchain_Transfer_funds_response_AR_Unavailable_t, (unsafe { &raw const s__.value.arm_Unavailable }).cast(), f__.depth + 1))) }
        k__ => ::core::result::Result::Err(::std::format!("invalid discriminant {k__} for logos_blockchain_Transfer_funds_response_t")),
    }
}

#[rustfmt::skip]
unsafe fn c_out_logos_blockchain_Transfer_funds_response_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    if f__.pc == 1 { return ::core::result::Result::Ok(::core::option::Option::None); }
    f__.pc = 1;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_blockchain_Transfer_funds_response_t>() };
    let arm__ = sdk__::schema::select_arm(<t__::blockchain::TransferFundsResponse as sdk__::typed::Typed>::schema(), f__.v).ok_or_else(|| ::std::string::String::from("no matching choice arm"))?;
    match arm__ {
        0 => { d__.kind = 0; ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_blockchain_Transfer_funds_response_AR_Submitted_t, f__.v, (unsafe { &raw mut d__.value.arm_Submitted }).cast(), f__.depth + 1))) }
        1 => { d__.kind = 1; ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_blockchain_Transfer_funds_response_AR_Unavailable_t, f__.v, (unsafe { &raw mut d__.value.arm_Unavailable }).cast(), f__.depth + 1))) }
        _ => ::core::result::Result::Err(::std::string::String::from("unexpected choice arm")),
    }
}

#[rustfmt::skip]
unsafe fn c_in_logos_blockchain_Transfer_op_t(f__: &mut sdk__::convert::InFrame, mut inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_blockchain_Transfer_op_t>() };
    loop { match f__.pc {
        0 => { let n__ = sdk__::arena::counted(s__.inputs, s__.inputs_count)?; if n__ == 0 { f__.entries.push((sdk__::cbor::Value::text("inputs"), sdk__::cbor::Value::Array(::std::vec::Vec::new()))); f__.pc = 2; } else { f__.list = ::std::vec::Vec::with_capacity(n__); f__.i = 1; f__.pc = 1; return ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_blockchain_Note_id_t, s__.inputs.cast(), f__.depth + 2))); } }
        1 => { if let ::core::option::Option::Some(v__) = inc__.take() { f__.list.push(v__); } if f__.i < s__.inputs_count { let idx__ = f__.i; f__.i += 1; return ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_blockchain_Note_id_t, unsafe { s__.inputs.add(idx__) }.cast(), f__.depth + 2))); } f__.entries.push((sdk__::cbor::Value::text("inputs"), sdk__::cbor::Value::Array(::core::mem::take(&mut f__.list)))); f__.pc = 2; }
        2 => { f__.entries.push((sdk__::cbor::Value::text("kind"), unsafe { sdk__::arena::in_text(s__.kind)? })); f__.pc = 3; }
        3 => { let n__ = sdk__::arena::counted(s__.outputs, s__.outputs_count)?; if n__ == 0 { f__.entries.push((sdk__::cbor::Value::text("outputs"), sdk__::cbor::Value::Array(::std::vec::Vec::new()))); f__.pc = 5; } else { f__.list = ::std::vec::Vec::with_capacity(n__); f__.i = 1; f__.pc = 4; return ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_blockchain_Note_t, s__.outputs.cast(), f__.depth + 2))); } }
        4 => { if let ::core::option::Option::Some(v__) = inc__.take() { f__.list.push(v__); } if f__.i < s__.outputs_count { let idx__ = f__.i; f__.i += 1; return ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_blockchain_Note_t, unsafe { s__.outputs.add(idx__) }.cast(), f__.depth + 2))); } f__.entries.push((sdk__::cbor::Value::text("outputs"), sdk__::cbor::Value::Array(::core::mem::take(&mut f__.list)))); f__.pc = 5; }
        _ => return ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::Map(::core::mem::take(&mut f__.entries)))),
    } }
}

#[rustfmt::skip]
unsafe fn c_out_logos_blockchain_Transfer_op_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_blockchain_Transfer_op_t>() };
    loop { match f__.pc {
        0 => { let fv__ = f__.v.get("inputs").ok_or_else(|| ::std::string::String::from("missing field"))?; let xs__ = fv__.as_array().ok_or_else(|| ::std::string::String::from("expected list"))?; let buf__ = a__.list::<t__::C::logos_blockchain_Note_id_t>(xs__.len())?; d__.inputs = buf__.cast_const(); d__.inputs_count = xs__.len(); if xs__.is_empty() { f__.pc = 2; } else { f__.list_dst = buf__.cast(); f__.i = 1; f__.pc = 1; return ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_blockchain_Note_id_t, &xs__[0], buf__.cast(), f__.depth + 2))); } }
        1 => { let xs__ = f__.v.get("inputs").and_then(sdk__::cbor::Value::as_array).ok_or_else(|| ::std::string::String::from("expected list"))?; if f__.i < xs__.len() { let idx__ = f__.i; f__.i += 1; let dst__ = unsafe { f__.list_dst.cast::<t__::C::logos_blockchain_Note_id_t>().add(idx__) }; return ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_blockchain_Note_id_t, &xs__[idx__], dst__.cast(), f__.depth + 2))); } f__.pc = 2; }
        2 => { let fv__ = f__.v.get("kind").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.kind = sdk__::convert::out_text(a__, fv__)?; f__.pc = 3; }
        3 => { let fv__ = f__.v.get("outputs").ok_or_else(|| ::std::string::String::from("missing field"))?; let xs__ = fv__.as_array().ok_or_else(|| ::std::string::String::from("expected list"))?; let buf__ = a__.list::<t__::C::logos_blockchain_Note_t>(xs__.len())?; d__.outputs = buf__.cast_const(); d__.outputs_count = xs__.len(); if xs__.is_empty() { f__.pc = 5; } else { f__.list_dst = buf__.cast(); f__.i = 1; f__.pc = 4; return ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_blockchain_Note_t, &xs__[0], buf__.cast(), f__.depth + 2))); } }
        4 => { let xs__ = f__.v.get("outputs").and_then(sdk__::cbor::Value::as_array).ok_or_else(|| ::std::string::String::from("expected list"))?; if f__.i < xs__.len() { let idx__ = f__.i; f__.i += 1; let dst__ = unsafe { f__.list_dst.cast::<t__::C::logos_blockchain_Note_t>().add(idx__) }; return ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_blockchain_Note_t, &xs__[idx__], dst__.cast(), f__.depth + 2))); } f__.pc = 5; }
        _ => return ::core::result::Result::Ok(::core::option::Option::None),
    } }
}

#[rustfmt::skip]
unsafe fn c_in_logos_blockchain_Utxo_t(f__: &mut sdk__::convert::InFrame, mut inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_blockchain_Utxo_t>() };
    loop { match f__.pc {
        0 => { f__.pc = 1; return ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_blockchain_Note_t, (&raw const s__.note).cast(), f__.depth + 1))); }
        1 => { f__.entries.push((sdk__::cbor::Value::text("note"), inc__.take().unwrap())); f__.pc = 2; }
        2 => { f__.pc = 3; return ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_blockchain_Hash_t, (&raw const s__.op_id).cast(), f__.depth + 1))); }
        3 => { f__.entries.push((sdk__::cbor::Value::text("op_id"), inc__.take().unwrap())); f__.pc = 4; }
        4 => { f__.entries.push((sdk__::cbor::Value::text("output_index"), sdk__::cbor::Value::Uint(s__.output_index))); f__.pc = 5; }
        _ => return ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::Map(::core::mem::take(&mut f__.entries)))),
    } }
}

#[rustfmt::skip]
unsafe fn c_out_logos_blockchain_Utxo_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_blockchain_Utxo_t>() };
    loop { match f__.pc {
        0 => { let fv__ = f__.v.get("note").ok_or_else(|| ::std::string::String::from("missing field"))?; f__.pc = 1; return ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_blockchain_Note_t, fv__, (&raw mut d__.note).cast(), f__.depth + 1))); }
        1 => { let fv__ = f__.v.get("op_id").ok_or_else(|| ::std::string::String::from("missing field"))?; f__.pc = 2; return ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_blockchain_Hash_t, fv__, (&raw mut d__.op_id).cast(), f__.depth + 1))); }
        2 => { let fv__ = f__.v.get("output_index").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.output_index = sdk__::convert::out_u64(fv__)?; f__.pc = 3; }
        _ => return ::core::result::Result::Ok(::core::option::Option::None),
    } }
}

#[rustfmt::skip]
unsafe fn c_in_logos_blockchain_Wallet_notes_response_AR_Ok_t(f__: &mut sdk__::convert::InFrame, mut inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_blockchain_Wallet_notes_response_AR_Ok_t>() };
    loop { match f__.pc {
        0 => { let n__ = sdk__::arena::counted(s__.notes, s__.notes_count)?; if n__ == 0 { f__.entries.push((sdk__::cbor::Value::text("notes"), sdk__::cbor::Value::Array(::std::vec::Vec::new()))); f__.pc = 2; } else { f__.list = ::std::vec::Vec::with_capacity(n__); f__.i = 1; f__.pc = 1; return ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_blockchain_Wallet_note_t, s__.notes.cast(), f__.depth + 2))); } }
        1 => { if let ::core::option::Option::Some(v__) = inc__.take() { f__.list.push(v__); } if f__.i < s__.notes_count { let idx__ = f__.i; f__.i += 1; return ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_blockchain_Wallet_note_t, unsafe { s__.notes.add(idx__) }.cast(), f__.depth + 2))); } f__.entries.push((sdk__::cbor::Value::text("notes"), sdk__::cbor::Value::Array(::core::mem::take(&mut f__.list)))); f__.pc = 2; }
        2 => { f__.entries.push((sdk__::cbor::Value::text("status"), unsafe { sdk__::arena::in_text(s__.status)? })); f__.pc = 3; }
        3 => { f__.pc = 4; return ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_blockchain_Header_id_t, (&raw const s__.tip).cast(), f__.depth + 1))); }
        4 => { f__.entries.push((sdk__::cbor::Value::text("tip"), inc__.take().unwrap())); f__.pc = 5; }
        _ => return ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::Map(::core::mem::take(&mut f__.entries)))),
    } }
}

#[rustfmt::skip]
unsafe fn c_out_logos_blockchain_Wallet_notes_response_AR_Ok_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_blockchain_Wallet_notes_response_AR_Ok_t>() };
    loop { match f__.pc {
        0 => { let fv__ = f__.v.get("notes").ok_or_else(|| ::std::string::String::from("missing field"))?; let xs__ = fv__.as_array().ok_or_else(|| ::std::string::String::from("expected list"))?; let buf__ = a__.list::<t__::C::logos_blockchain_Wallet_note_t>(xs__.len())?; d__.notes = buf__.cast_const(); d__.notes_count = xs__.len(); if xs__.is_empty() { f__.pc = 2; } else { f__.list_dst = buf__.cast(); f__.i = 1; f__.pc = 1; return ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_blockchain_Wallet_note_t, &xs__[0], buf__.cast(), f__.depth + 2))); } }
        1 => { let xs__ = f__.v.get("notes").and_then(sdk__::cbor::Value::as_array).ok_or_else(|| ::std::string::String::from("expected list"))?; if f__.i < xs__.len() { let idx__ = f__.i; f__.i += 1; let dst__ = unsafe { f__.list_dst.cast::<t__::C::logos_blockchain_Wallet_note_t>().add(idx__) }; return ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_blockchain_Wallet_note_t, &xs__[idx__], dst__.cast(), f__.depth + 2))); } f__.pc = 2; }
        2 => { let fv__ = f__.v.get("status").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.status = sdk__::convert::out_text(a__, fv__)?; f__.pc = 3; }
        3 => { let fv__ = f__.v.get("tip").ok_or_else(|| ::std::string::String::from("missing field"))?; f__.pc = 4; return ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_blockchain_Header_id_t, fv__, (&raw mut d__.tip).cast(), f__.depth + 1))); }
        _ => return ::core::result::Result::Ok(::core::option::Option::None),
    } }
}

#[rustfmt::skip]
unsafe fn c_in_logos_lcn_NS_metrics_source_Collect_metrics_response_AR_Map_failure_t(f__: &mut sdk__::convert::InFrame, mut inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_lcn_NS_metrics_source_Collect_metrics_response_AR_Map_failure_t>() };
    loop { match f__.pc {
        0 => { f__.pc = 1; return ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_lcn_NS_metrics_source_Failure_t, (&raw const s__.failure).cast(), f__.depth + 1))); }
        1 => { f__.entries.push((sdk__::cbor::Value::text("failure"), inc__.take().unwrap())); f__.pc = 2; }
        _ => return ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::Map(::core::mem::take(&mut f__.entries)))),
    } }
}

#[rustfmt::skip]
unsafe fn c_out_logos_lcn_NS_metrics_source_Collect_metrics_response_AR_Map_failure_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_lcn_NS_metrics_source_Collect_metrics_response_AR_Map_failure_t>() };
    loop { match f__.pc {
        0 => { let fv__ = f__.v.get("failure").ok_or_else(|| ::std::string::String::from("missing field"))?; f__.pc = 1; return ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_lcn_NS_metrics_source_Failure_t, fv__, (&raw mut d__.failure).cast(), f__.depth + 1))); }
        _ => return ::core::result::Result::Ok(::core::option::Option::None),
    } }
}

#[rustfmt::skip]
unsafe fn c_in_logos_lcn_NS_metrics_source_Collect_metrics_response_AR_Map_metrics_t(f__: &mut sdk__::convert::InFrame, mut inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_lcn_NS_metrics_source_Collect_metrics_response_AR_Map_metrics_t>() };
    loop { match f__.pc {
        0 => { let n__ = sdk__::arena::counted(s__.metrics, s__.metrics_count)?; if n__ == 0 { f__.entries.push((sdk__::cbor::Value::text("metrics"), sdk__::cbor::Value::Array(::std::vec::Vec::new()))); f__.pc = 2; } else { f__.list = ::std::vec::Vec::with_capacity(n__); f__.i = 1; f__.pc = 1; return ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_lcn_NS_metrics_source_Metric_t, s__.metrics.cast(), f__.depth + 2))); } }
        1 => { if let ::core::option::Option::Some(v__) = inc__.take() { f__.list.push(v__); } if f__.i < s__.metrics_count { let idx__ = f__.i; f__.i += 1; return ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_lcn_NS_metrics_source_Metric_t, unsafe { s__.metrics.add(idx__) }.cast(), f__.depth + 2))); } f__.entries.push((sdk__::cbor::Value::text("metrics"), sdk__::cbor::Value::Array(::core::mem::take(&mut f__.list)))); f__.pc = 2; }
        _ => return ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::Map(::core::mem::take(&mut f__.entries)))),
    } }
}

#[rustfmt::skip]
unsafe fn c_out_logos_lcn_NS_metrics_source_Collect_metrics_response_AR_Map_metrics_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_lcn_NS_metrics_source_Collect_metrics_response_AR_Map_metrics_t>() };
    loop { match f__.pc {
        0 => { let fv__ = f__.v.get("metrics").ok_or_else(|| ::std::string::String::from("missing field"))?; let xs__ = fv__.as_array().ok_or_else(|| ::std::string::String::from("expected list"))?; let buf__ = a__.list::<t__::C::logos_lcn_NS_metrics_source_Metric_t>(xs__.len())?; d__.metrics = buf__.cast_const(); d__.metrics_count = xs__.len(); if xs__.is_empty() { f__.pc = 2; } else { f__.list_dst = buf__.cast(); f__.i = 1; f__.pc = 1; return ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_lcn_NS_metrics_source_Metric_t, &xs__[0], buf__.cast(), f__.depth + 2))); } }
        1 => { let xs__ = f__.v.get("metrics").and_then(sdk__::cbor::Value::as_array).ok_or_else(|| ::std::string::String::from("expected list"))?; if f__.i < xs__.len() { let idx__ = f__.i; f__.i += 1; let dst__ = unsafe { f__.list_dst.cast::<t__::C::logos_lcn_NS_metrics_source_Metric_t>().add(idx__) }; return ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_lcn_NS_metrics_source_Metric_t, &xs__[idx__], dst__.cast(), f__.depth + 2))); } f__.pc = 2; }
        _ => return ::core::result::Result::Ok(::core::option::Option::None),
    } }
}

#[rustfmt::skip]
unsafe fn c_in_logos_lcn_NS_metrics_source_Collect_open_metrics_text_response_AR_Map_failure_t(f__: &mut sdk__::convert::InFrame, mut inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_lcn_NS_metrics_source_Collect_open_metrics_text_response_AR_Map_failure_t>() };
    loop { match f__.pc {
        0 => { f__.pc = 1; return ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_lcn_NS_metrics_source_Failure_t, (&raw const s__.failure).cast(), f__.depth + 1))); }
        1 => { f__.entries.push((sdk__::cbor::Value::text("failure"), inc__.take().unwrap())); f__.pc = 2; }
        _ => return ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::Map(::core::mem::take(&mut f__.entries)))),
    } }
}

#[rustfmt::skip]
unsafe fn c_out_logos_lcn_NS_metrics_source_Collect_open_metrics_text_response_AR_Map_failure_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_lcn_NS_metrics_source_Collect_open_metrics_text_response_AR_Map_failure_t>() };
    loop { match f__.pc {
        0 => { let fv__ = f__.v.get("failure").ok_or_else(|| ::std::string::String::from("missing field"))?; f__.pc = 1; return ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_lcn_NS_metrics_source_Failure_t, fv__, (&raw mut d__.failure).cast(), f__.depth + 1))); }
        _ => return ::core::result::Result::Ok(::core::option::Option::None),
    } }
}

#[rustfmt::skip]
unsafe fn c_in_logos_blockchain_Blend_info_response_AR_Ok_t(f__: &mut sdk__::convert::InFrame, mut inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_blockchain_Blend_info_response_AR_Ok_t>() };
    loop { match f__.pc {
        0 => { if !s__.has_core { f__.pc = 2; continue; } f__.pc = 1; return ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_blockchain_Blend_core_info_t, (&raw const s__.core).cast(), f__.depth + 1))); }
        1 => { f__.entries.push((sdk__::cbor::Value::text("core"), inc__.take().unwrap())); f__.pc = 2; }
        2 => { f__.entries.push((sdk__::cbor::Value::text("node_id"), unsafe { sdk__::arena::in_text(s__.node_id)? })); f__.pc = 3; }
        3 => { f__.entries.push((sdk__::cbor::Value::text("status"), unsafe { sdk__::arena::in_text(s__.status)? })); f__.pc = 4; }
        _ => return ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::Map(::core::mem::take(&mut f__.entries)))),
    } }
}

#[rustfmt::skip]
unsafe fn c_out_logos_blockchain_Blend_info_response_AR_Ok_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_blockchain_Blend_info_response_AR_Ok_t>() };
    loop { match f__.pc {
        0 => { let ::core::option::Option::Some(fv__) = f__.v.get("core") else { d__.has_core = false; f__.pc = 1; continue; }; d__.has_core = true; f__.pc = 1; return ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_blockchain_Blend_core_info_t, fv__, (&raw mut d__.core).cast(), f__.depth + 1))); }
        1 => { let fv__ = f__.v.get("node_id").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.node_id = sdk__::convert::out_text(a__, fv__)?; f__.pc = 2; }
        2 => { let fv__ = f__.v.get("status").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.status = sdk__::convert::out_text(a__, fv__)?; f__.pc = 3; }
        _ => return ::core::result::Result::Ok(::core::option::Option::None),
    } }
}

#[rustfmt::skip]
unsafe fn c_in_logos_blockchain_Blend_status_response_t(f__: &mut sdk__::convert::InFrame, inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    if f__.pc == 1 { return ::core::result::Result::Ok(sdk__::convert::InAction::Done(inc__.unwrap())); }
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_blockchain_Blend_status_response_t>() };
    match s__.kind {
        0 => { f__.pc = 1; ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_blockchain_Blend_status_response_AR_Ok_t, (unsafe { &raw const s__.value.arm_Ok }).cast(), f__.depth + 1))) }
        1 => { f__.pc = 1; ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_blockchain_Blend_status_response_AR_Unavailable_t, (unsafe { &raw const s__.value.arm_Unavailable }).cast(), f__.depth + 1))) }
        k__ => ::core::result::Result::Err(::std::format!("invalid discriminant {k__} for logos_blockchain_Blend_status_response_t")),
    }
}

#[rustfmt::skip]
unsafe fn c_out_logos_blockchain_Blend_status_response_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    if f__.pc == 1 { return ::core::result::Result::Ok(::core::option::Option::None); }
    f__.pc = 1;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_blockchain_Blend_status_response_t>() };
    let arm__ = sdk__::schema::select_arm(<t__::blockchain::BlendStatusResponse as sdk__::typed::Typed>::schema(), f__.v).ok_or_else(|| ::std::string::String::from("no matching choice arm"))?;
    match arm__ {
        1 => { d__.kind = 0; ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_blockchain_Blend_status_response_AR_Ok_t, f__.v, (unsafe { &raw mut d__.value.arm_Ok }).cast(), f__.depth + 1))) }
        0 => { d__.kind = 1; ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_blockchain_Blend_status_response_AR_Unavailable_t, f__.v, (unsafe { &raw mut d__.value.arm_Unavailable }).cast(), f__.depth + 1))) }
        _ => ::core::result::Result::Err(::std::string::String::from("unexpected choice arm")),
    }
}

#[rustfmt::skip]
unsafe fn c_in_logos_blockchain_Claimable_vouchers_response_t(f__: &mut sdk__::convert::InFrame, inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    if f__.pc == 1 { return ::core::result::Result::Ok(sdk__::convert::InAction::Done(inc__.unwrap())); }
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_blockchain_Claimable_vouchers_response_t>() };
    match s__.kind {
        0 => { f__.pc = 1; ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_blockchain_Claimable_vouchers_response_AR_Ok_t, (unsafe { &raw const s__.value.arm_Ok }).cast(), f__.depth + 1))) }
        1 => { f__.pc = 1; ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_blockchain_Claimable_vouchers_response_AR_Unavailable_t, (unsafe { &raw const s__.value.arm_Unavailable }).cast(), f__.depth + 1))) }
        k__ => ::core::result::Result::Err(::std::format!("invalid discriminant {k__} for logos_blockchain_Claimable_vouchers_response_t")),
    }
}

#[rustfmt::skip]
unsafe fn c_out_logos_blockchain_Claimable_vouchers_response_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    if f__.pc == 1 { return ::core::result::Result::Ok(::core::option::Option::None); }
    f__.pc = 1;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_blockchain_Claimable_vouchers_response_t>() };
    let arm__ = sdk__::schema::select_arm(<t__::blockchain::ClaimableVouchersResponse as sdk__::typed::Typed>::schema(), f__.v).ok_or_else(|| ::std::string::String::from("no matching choice arm"))?;
    match arm__ {
        1 => { d__.kind = 0; ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_blockchain_Claimable_vouchers_response_AR_Ok_t, f__.v, (unsafe { &raw mut d__.value.arm_Ok }).cast(), f__.depth + 1))) }
        0 => { d__.kind = 1; ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_blockchain_Claimable_vouchers_response_AR_Unavailable_t, f__.v, (unsafe { &raw mut d__.value.arm_Unavailable }).cast(), f__.depth + 1))) }
        _ => ::core::result::Result::Err(::std::string::String::from("unexpected choice arm")),
    }
}

#[rustfmt::skip]
unsafe fn c_in_logos_blockchain_Leader_aged_notes_response_t(f__: &mut sdk__::convert::InFrame, inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    if f__.pc == 1 { return ::core::result::Result::Ok(sdk__::convert::InAction::Done(inc__.unwrap())); }
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_blockchain_Leader_aged_notes_response_t>() };
    match s__.kind {
        0 => { f__.pc = 1; ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_blockchain_Leader_aged_notes_response_AR_Ok_t, (unsafe { &raw const s__.value.arm_Ok }).cast(), f__.depth + 1))) }
        1 => { f__.pc = 1; ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_blockchain_Leader_aged_notes_response_AR_Unavailable_t, (unsafe { &raw const s__.value.arm_Unavailable }).cast(), f__.depth + 1))) }
        k__ => ::core::result::Result::Err(::std::format!("invalid discriminant {k__} for logos_blockchain_Leader_aged_notes_response_t")),
    }
}

#[rustfmt::skip]
unsafe fn c_out_logos_blockchain_Leader_aged_notes_response_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    if f__.pc == 1 { return ::core::result::Result::Ok(::core::option::Option::None); }
    f__.pc = 1;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_blockchain_Leader_aged_notes_response_t>() };
    let arm__ = sdk__::schema::select_arm(<t__::blockchain::LeaderAgedNotesResponse as sdk__::typed::Typed>::schema(), f__.v).ok_or_else(|| ::std::string::String::from("no matching choice arm"))?;
    match arm__ {
        1 => { d__.kind = 0; ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_blockchain_Leader_aged_notes_response_AR_Ok_t, f__.v, (unsafe { &raw mut d__.value.arm_Ok }).cast(), f__.depth + 1))) }
        0 => { d__.kind = 1; ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_blockchain_Leader_aged_notes_response_AR_Unavailable_t, f__.v, (unsafe { &raw mut d__.value.arm_Unavailable }).cast(), f__.depth + 1))) }
        _ => ::core::result::Result::Err(::std::string::String::from("unexpected choice arm")),
    }
}

#[rustfmt::skip]
unsafe fn c_in_logos_blockchain_Leader_reward_claimed_t(f__: &mut sdk__::convert::InFrame, mut inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_blockchain_Leader_reward_claimed_t>() };
    loop { match f__.pc {
        0 => { f__.entries.push((sdk__::cbor::Value::text("kind"), unsafe { sdk__::arena::in_text(s__.kind)? })); f__.pc = 1; }
        1 => { f__.pc = 2; return ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_blockchain_Hash_t, (&raw const s__.op_id).cast(), f__.depth + 1))); }
        2 => { f__.entries.push((sdk__::cbor::Value::text("op_id"), inc__.take().unwrap())); f__.pc = 3; }
        3 => { f__.pc = 4; return ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_blockchain_Hash_t, (&raw const s__.tx_hash).cast(), f__.depth + 1))); }
        4 => { f__.entries.push((sdk__::cbor::Value::text("tx_hash"), inc__.take().unwrap())); f__.pc = 5; }
        5 => { f__.pc = 6; return ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_blockchain_Utxo_t, (&raw const s__.utxo).cast(), f__.depth + 1))); }
        6 => { f__.entries.push((sdk__::cbor::Value::text("utxo"), inc__.take().unwrap())); f__.pc = 7; }
        7 => { f__.pc = 8; return ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_blockchain_Hash_t, (&raw const s__.voucher_nullifier).cast(), f__.depth + 1))); }
        8 => { f__.entries.push((sdk__::cbor::Value::text("voucher_nullifier"), inc__.take().unwrap())); f__.pc = 9; }
        _ => return ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::Map(::core::mem::take(&mut f__.entries)))),
    } }
}

#[rustfmt::skip]
unsafe fn c_out_logos_blockchain_Leader_reward_claimed_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_blockchain_Leader_reward_claimed_t>() };
    loop { match f__.pc {
        0 => { let fv__ = f__.v.get("kind").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.kind = sdk__::convert::out_text(a__, fv__)?; f__.pc = 1; }
        1 => { let fv__ = f__.v.get("op_id").ok_or_else(|| ::std::string::String::from("missing field"))?; f__.pc = 2; return ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_blockchain_Hash_t, fv__, (&raw mut d__.op_id).cast(), f__.depth + 1))); }
        2 => { let fv__ = f__.v.get("tx_hash").ok_or_else(|| ::std::string::String::from("missing field"))?; f__.pc = 3; return ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_blockchain_Hash_t, fv__, (&raw mut d__.tx_hash).cast(), f__.depth + 1))); }
        3 => { let fv__ = f__.v.get("utxo").ok_or_else(|| ::std::string::String::from("missing field"))?; f__.pc = 4; return ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_blockchain_Utxo_t, fv__, (&raw mut d__.utxo).cast(), f__.depth + 1))); }
        4 => { let fv__ = f__.v.get("voucher_nullifier").ok_or_else(|| ::std::string::String::from("missing field"))?; f__.pc = 5; return ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_blockchain_Hash_t, fv__, (&raw mut d__.voucher_nullifier).cast(), f__.depth + 1))); }
        _ => return ::core::result::Result::Ok(::core::option::Option::None),
    } }
}

#[rustfmt::skip]
unsafe fn c_in_logos_blockchain_Op_t(f__: &mut sdk__::convert::InFrame, inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    if f__.pc == 1 { return ::core::result::Result::Ok(sdk__::convert::InAction::Done(inc__.unwrap())); }
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_blockchain_Op_t>() };
    match s__.kind {
        0 => { f__.pc = 1; ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_blockchain_Channel_config_op_t, (unsafe { &raw const s__.value.arm_blockchain_Channel_config_op }).cast(), f__.depth + 1))) }
        1 => { f__.pc = 1; ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_blockchain_Channel_deposit_op_t, (unsafe { &raw const s__.value.arm_blockchain_Channel_deposit_op }).cast(), f__.depth + 1))) }
        2 => { f__.pc = 1; ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_blockchain_Channel_inscribe_op_t, (unsafe { &raw const s__.value.arm_blockchain_Channel_inscribe_op }).cast(), f__.depth + 1))) }
        3 => { f__.pc = 1; ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_blockchain_Channel_transfer_op_t, (unsafe { &raw const s__.value.arm_blockchain_Channel_transfer_op }).cast(), f__.depth + 1))) }
        4 => { f__.pc = 1; ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_blockchain_Channel_withdraw_op_t, (unsafe { &raw const s__.value.arm_blockchain_Channel_withdraw_op }).cast(), f__.depth + 1))) }
        5 => { f__.pc = 1; ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_blockchain_Leader_claim_op_t, (unsafe { &raw const s__.value.arm_blockchain_Leader_claim_op }).cast(), f__.depth + 1))) }
        6 => { f__.pc = 1; ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_blockchain_Pow_claim_op_t, (unsafe { &raw const s__.value.arm_blockchain_Pow_claim_op }).cast(), f__.depth + 1))) }
        7 => { f__.pc = 1; ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_blockchain_Sdp_active_op_t, (unsafe { &raw const s__.value.arm_blockchain_Sdp_active_op }).cast(), f__.depth + 1))) }
        8 => { f__.pc = 1; ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_blockchain_Sdp_declare_op_t, (unsafe { &raw const s__.value.arm_blockchain_Sdp_declare_op }).cast(), f__.depth + 1))) }
        9 => { f__.pc = 1; ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_blockchain_Sdp_withdraw_op_t, (unsafe { &raw const s__.value.arm_blockchain_Sdp_withdraw_op }).cast(), f__.depth + 1))) }
        10 => { f__.pc = 1; ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_blockchain_Transfer_op_t, (unsafe { &raw const s__.value.arm_blockchain_Transfer_op }).cast(), f__.depth + 1))) }
        k__ => ::core::result::Result::Err(::std::format!("invalid discriminant {k__} for logos_blockchain_Op_t")),
    }
}

#[rustfmt::skip]
unsafe fn c_out_logos_blockchain_Op_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    if f__.pc == 1 { return ::core::result::Result::Ok(::core::option::Option::None); }
    f__.pc = 1;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_blockchain_Op_t>() };
    let arm__ = sdk__::schema::select_arm(<t__::blockchain::Op as sdk__::typed::Typed>::schema(), f__.v).ok_or_else(|| ::std::string::String::from("no matching choice arm"))?;
    match arm__ {
        6 => { d__.kind = 0; ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_blockchain_Channel_config_op_t, f__.v, (unsafe { &raw mut d__.value.arm_blockchain_Channel_config_op }).cast(), f__.depth + 1))) }
        7 => { d__.kind = 1; ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_blockchain_Channel_deposit_op_t, f__.v, (unsafe { &raw mut d__.value.arm_blockchain_Channel_deposit_op }).cast(), f__.depth + 1))) }
        8 => { d__.kind = 2; ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_blockchain_Channel_inscribe_op_t, f__.v, (unsafe { &raw mut d__.value.arm_blockchain_Channel_inscribe_op }).cast(), f__.depth + 1))) }
        9 => { d__.kind = 3; ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_blockchain_Channel_transfer_op_t, f__.v, (unsafe { &raw mut d__.value.arm_blockchain_Channel_transfer_op }).cast(), f__.depth + 1))) }
        10 => { d__.kind = 4; ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_blockchain_Channel_withdraw_op_t, f__.v, (unsafe { &raw mut d__.value.arm_blockchain_Channel_withdraw_op }).cast(), f__.depth + 1))) }
        4 => { d__.kind = 5; ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_blockchain_Leader_claim_op_t, f__.v, (unsafe { &raw mut d__.value.arm_blockchain_Leader_claim_op }).cast(), f__.depth + 1))) }
        1 => { d__.kind = 6; ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_blockchain_Pow_claim_op_t, f__.v, (unsafe { &raw mut d__.value.arm_blockchain_Pow_claim_op }).cast(), f__.depth + 1))) }
        2 => { d__.kind = 7; ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_blockchain_Sdp_active_op_t, f__.v, (unsafe { &raw mut d__.value.arm_blockchain_Sdp_active_op }).cast(), f__.depth + 1))) }
        3 => { d__.kind = 8; ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_blockchain_Sdp_declare_op_t, f__.v, (unsafe { &raw mut d__.value.arm_blockchain_Sdp_declare_op }).cast(), f__.depth + 1))) }
        5 => { d__.kind = 9; ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_blockchain_Sdp_withdraw_op_t, f__.v, (unsafe { &raw mut d__.value.arm_blockchain_Sdp_withdraw_op }).cast(), f__.depth + 1))) }
        0 => { d__.kind = 10; ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_blockchain_Transfer_op_t, f__.v, (unsafe { &raw mut d__.value.arm_blockchain_Transfer_op }).cast(), f__.depth + 1))) }
        _ => ::core::result::Result::Err(::std::string::String::from("unexpected choice arm")),
    }
}

#[rustfmt::skip]
unsafe fn c_in_logos_blockchain_Op_proof_t(f__: &mut sdk__::convert::InFrame, inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    if f__.pc == 1 { return ::core::result::Result::Ok(sdk__::convert::InAction::Done(inc__.unwrap())); }
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_blockchain_Op_proof_t>() };
    match s__.kind {
        0 => { f__.pc = 1; ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_blockchain_Channel_multi_sig_proof_t, (unsafe { &raw const s__.value.arm_blockchain_Channel_multi_sig_proof }).cast(), f__.depth + 1))) }
        1 => { f__.pc = 1; ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_blockchain_Ed25519_proof_t, (unsafe { &raw const s__.value.arm_blockchain_Ed25519_proof }).cast(), f__.depth + 1))) }
        2 => { f__.pc = 1; ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_blockchain_Leader_claim_proof_t, (unsafe { &raw const s__.value.arm_blockchain_Leader_claim_proof }).cast(), f__.depth + 1))) }
        3 => { f__.pc = 1; ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_blockchain_No_proof_t, (unsafe { &raw const s__.value.arm_blockchain_No_proof }).cast(), f__.depth + 1))) }
        4 => { f__.pc = 1; ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_blockchain_Zk_and_ed25519_proof_t, (unsafe { &raw const s__.value.arm_blockchain_Zk_and_ed25519_proof }).cast(), f__.depth + 1))) }
        5 => { f__.pc = 1; ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_blockchain_Zk_proof_t, (unsafe { &raw const s__.value.arm_blockchain_Zk_proof }).cast(), f__.depth + 1))) }
        k__ => ::core::result::Result::Err(::std::format!("invalid discriminant {k__} for logos_blockchain_Op_proof_t")),
    }
}

#[rustfmt::skip]
unsafe fn c_out_logos_blockchain_Op_proof_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    if f__.pc == 1 { return ::core::result::Result::Ok(::core::option::Option::None); }
    f__.pc = 1;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_blockchain_Op_proof_t>() };
    let arm__ = sdk__::schema::select_arm(<t__::blockchain::OpProof as sdk__::typed::Typed>::schema(), f__.v).ok_or_else(|| ::std::string::String::from("no matching choice arm"))?;
    match arm__ {
        5 => { d__.kind = 0; ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_blockchain_Channel_multi_sig_proof_t, f__.v, (unsafe { &raw mut d__.value.arm_blockchain_Channel_multi_sig_proof }).cast(), f__.depth + 1))) }
        2 => { d__.kind = 1; ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_blockchain_Ed25519_proof_t, f__.v, (unsafe { &raw mut d__.value.arm_blockchain_Ed25519_proof }).cast(), f__.depth + 1))) }
        3 => { d__.kind = 2; ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_blockchain_Leader_claim_proof_t, f__.v, (unsafe { &raw mut d__.value.arm_blockchain_Leader_claim_proof }).cast(), f__.depth + 1))) }
        0 => { d__.kind = 3; ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_blockchain_No_proof_t, f__.v, (unsafe { &raw mut d__.value.arm_blockchain_No_proof }).cast(), f__.depth + 1))) }
        4 => { d__.kind = 4; ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_blockchain_Zk_and_ed25519_proof_t, f__.v, (unsafe { &raw mut d__.value.arm_blockchain_Zk_and_ed25519_proof }).cast(), f__.depth + 1))) }
        1 => { d__.kind = 5; ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_blockchain_Zk_proof_t, f__.v, (unsafe { &raw mut d__.value.arm_blockchain_Zk_proof }).cast(), f__.depth + 1))) }
        _ => ::core::result::Result::Err(::std::string::String::from("unexpected choice arm")),
    }
}

#[rustfmt::skip]
unsafe fn c_in_logos_blockchain_Participation_data_response_t(f__: &mut sdk__::convert::InFrame, inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    if f__.pc == 1 { return ::core::result::Result::Ok(sdk__::convert::InAction::Done(inc__.unwrap())); }
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_blockchain_Participation_data_response_t>() };
    match s__.kind {
        0 => { f__.pc = 1; ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_blockchain_Participation_data_response_AR_Ok_t, (unsafe { &raw const s__.value.arm_Ok }).cast(), f__.depth + 1))) }
        1 => { f__.pc = 1; ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_blockchain_Participation_data_response_AR_Unavailable_t, (unsafe { &raw const s__.value.arm_Unavailable }).cast(), f__.depth + 1))) }
        k__ => ::core::result::Result::Err(::std::format!("invalid discriminant {k__} for logos_blockchain_Participation_data_response_t")),
    }
}

#[rustfmt::skip]
unsafe fn c_out_logos_blockchain_Participation_data_response_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    if f__.pc == 1 { return ::core::result::Result::Ok(::core::option::Option::None); }
    f__.pc = 1;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_blockchain_Participation_data_response_t>() };
    let arm__ = sdk__::schema::select_arm(<t__::blockchain::ParticipationDataResponse as sdk__::typed::Typed>::schema(), f__.v).ok_or_else(|| ::std::string::String::from("no matching choice arm"))?;
    match arm__ {
        1 => { d__.kind = 0; ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_blockchain_Participation_data_response_AR_Ok_t, f__.v, (unsafe { &raw mut d__.value.arm_Ok }).cast(), f__.depth + 1))) }
        0 => { d__.kind = 1; ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_blockchain_Participation_data_response_AR_Unavailable_t, f__.v, (unsafe { &raw mut d__.value.arm_Unavailable }).cast(), f__.depth + 1))) }
        _ => ::core::result::Result::Err(::std::string::String::from("unexpected choice arm")),
    }
}

#[rustfmt::skip]
unsafe fn c_in_logos_blockchain_Pow_reward_claimed_t(f__: &mut sdk__::convert::InFrame, mut inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_blockchain_Pow_reward_claimed_t>() };
    loop { match f__.pc {
        0 => { f__.entries.push((sdk__::cbor::Value::text("kind"), unsafe { sdk__::arena::in_text(s__.kind)? })); f__.pc = 1; }
        1 => { f__.pc = 2; return ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_blockchain_Hash_t, (&raw const s__.op_id).cast(), f__.depth + 1))); }
        2 => { f__.entries.push((sdk__::cbor::Value::text("op_id"), inc__.take().unwrap())); f__.pc = 3; }
        3 => { f__.pc = 4; return ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_blockchain_Hash_t, (&raw const s__.pow_nullifier).cast(), f__.depth + 1))); }
        4 => { f__.entries.push((sdk__::cbor::Value::text("pow_nullifier"), inc__.take().unwrap())); f__.pc = 5; }
        5 => { f__.pc = 6; return ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_blockchain_Hash_t, (&raw const s__.tx_hash).cast(), f__.depth + 1))); }
        6 => { f__.entries.push((sdk__::cbor::Value::text("tx_hash"), inc__.take().unwrap())); f__.pc = 7; }
        7 => { f__.pc = 8; return ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_blockchain_Utxo_t, (&raw const s__.utxo).cast(), f__.depth + 1))); }
        8 => { f__.entries.push((sdk__::cbor::Value::text("utxo"), inc__.take().unwrap())); f__.pc = 9; }
        _ => return ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::Map(::core::mem::take(&mut f__.entries)))),
    } }
}

#[rustfmt::skip]
unsafe fn c_out_logos_blockchain_Pow_reward_claimed_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_blockchain_Pow_reward_claimed_t>() };
    loop { match f__.pc {
        0 => { let fv__ = f__.v.get("kind").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.kind = sdk__::convert::out_text(a__, fv__)?; f__.pc = 1; }
        1 => { let fv__ = f__.v.get("op_id").ok_or_else(|| ::std::string::String::from("missing field"))?; f__.pc = 2; return ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_blockchain_Hash_t, fv__, (&raw mut d__.op_id).cast(), f__.depth + 1))); }
        2 => { let fv__ = f__.v.get("pow_nullifier").ok_or_else(|| ::std::string::String::from("missing field"))?; f__.pc = 3; return ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_blockchain_Hash_t, fv__, (&raw mut d__.pow_nullifier).cast(), f__.depth + 1))); }
        3 => { let fv__ = f__.v.get("tx_hash").ok_or_else(|| ::std::string::String::from("missing field"))?; f__.pc = 4; return ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_blockchain_Hash_t, fv__, (&raw mut d__.tx_hash).cast(), f__.depth + 1))); }
        4 => { let fv__ = f__.v.get("utxo").ok_or_else(|| ::std::string::String::from("missing field"))?; f__.pc = 5; return ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_blockchain_Utxo_t, fv__, (&raw mut d__.utxo).cast(), f__.depth + 1))); }
        _ => return ::core::result::Result::Ok(::core::option::Option::None),
    } }
}

#[rustfmt::skip]
unsafe fn c_in_logos_blockchain_Pow_status_response_AR_Ok_t(f__: &mut sdk__::convert::InFrame, mut inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_blockchain_Pow_status_response_AR_Ok_t>() };
    loop { match f__.pc {
        0 => { f__.pc = 1; return ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_blockchain_Pow_auto_claim_t, (&raw const s__.auto_claim).cast(), f__.depth + 1))); }
        1 => { f__.entries.push((sdk__::cbor::Value::text("auto_claim"), inc__.take().unwrap())); f__.pc = 2; }
        2 => { f__.entries.push((sdk__::cbor::Value::text("mining"), sdk__::cbor::Value::Bool(s__.mining))); f__.pc = 3; }
        3 => { f__.entries.push((sdk__::cbor::Value::text("rewards_enabled"), sdk__::cbor::Value::Bool(s__.rewards_enabled))); f__.pc = 4; }
        4 => { f__.entries.push((sdk__::cbor::Value::text("status"), unsafe { sdk__::arena::in_text(s__.status)? })); f__.pc = 5; }
        _ => return ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::Map(::core::mem::take(&mut f__.entries)))),
    } }
}

#[rustfmt::skip]
unsafe fn c_out_logos_blockchain_Pow_status_response_AR_Ok_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_blockchain_Pow_status_response_AR_Ok_t>() };
    loop { match f__.pc {
        0 => { let fv__ = f__.v.get("auto_claim").ok_or_else(|| ::std::string::String::from("missing field"))?; f__.pc = 1; return ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_blockchain_Pow_auto_claim_t, fv__, (&raw mut d__.auto_claim).cast(), f__.depth + 1))); }
        1 => { let fv__ = f__.v.get("mining").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.mining = sdk__::convert::out_bool(fv__)?; f__.pc = 2; }
        2 => { let fv__ = f__.v.get("rewards_enabled").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.rewards_enabled = sdk__::convert::out_bool(fv__)?; f__.pc = 3; }
        3 => { let fv__ = f__.v.get("status").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.status = sdk__::convert::out_text(a__, fv__)?; f__.pc = 4; }
        _ => return ::core::result::Result::Ok(::core::option::Option::None),
    } }
}

#[rustfmt::skip]
unsafe fn c_in_logos_blockchain_Sdp_reward_distributed_t(f__: &mut sdk__::convert::InFrame, mut inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_blockchain_Sdp_reward_distributed_t>() };
    loop { match f__.pc {
        0 => { f__.entries.push((sdk__::cbor::Value::text("kind"), unsafe { sdk__::arena::in_text(s__.kind)? })); f__.pc = 1; }
        1 => { f__.entries.push((sdk__::cbor::Value::text("service_type"), unsafe { sdk__::arena::in_text(s__.service_type)? })); f__.pc = 2; }
        2 => { f__.pc = 3; return ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_blockchain_Utxo_t, (&raw const s__.utxo).cast(), f__.depth + 1))); }
        3 => { f__.entries.push((sdk__::cbor::Value::text("utxo"), inc__.take().unwrap())); f__.pc = 4; }
        _ => return ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::Map(::core::mem::take(&mut f__.entries)))),
    } }
}

#[rustfmt::skip]
unsafe fn c_out_logos_blockchain_Sdp_reward_distributed_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_blockchain_Sdp_reward_distributed_t>() };
    loop { match f__.pc {
        0 => { let fv__ = f__.v.get("kind").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.kind = sdk__::convert::out_text(a__, fv__)?; f__.pc = 1; }
        1 => { let fv__ = f__.v.get("service_type").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.service_type = sdk__::convert::out_text(a__, fv__)?; f__.pc = 2; }
        2 => { let fv__ = f__.v.get("utxo").ok_or_else(|| ::std::string::String::from("missing field"))?; f__.pc = 3; return ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_blockchain_Utxo_t, fv__, (&raw mut d__.utxo).cast(), f__.depth + 1))); }
        _ => return ::core::result::Result::Ok(::core::option::Option::None),
    } }
}

#[rustfmt::skip]
unsafe fn c_in_logos_blockchain_Uncle_t(f__: &mut sdk__::convert::InFrame, mut inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_blockchain_Uncle_t>() };
    loop { match f__.pc {
        0 => { f__.pc = 1; return ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_blockchain_Header_t, (&raw const s__.header).cast(), f__.depth + 1))); }
        1 => { f__.entries.push((sdk__::cbor::Value::text("header"), inc__.take().unwrap())); f__.pc = 2; }
        2 => { f__.pc = 3; return ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_blockchain_Signature_t, (&raw const s__.signature).cast(), f__.depth + 1))); }
        3 => { f__.entries.push((sdk__::cbor::Value::text("signature"), inc__.take().unwrap())); f__.pc = 4; }
        _ => return ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::Map(::core::mem::take(&mut f__.entries)))),
    } }
}

#[rustfmt::skip]
unsafe fn c_out_logos_blockchain_Uncle_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_blockchain_Uncle_t>() };
    loop { match f__.pc {
        0 => { let fv__ = f__.v.get("header").ok_or_else(|| ::std::string::String::from("missing field"))?; f__.pc = 1; return ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_blockchain_Header_t, fv__, (&raw mut d__.header).cast(), f__.depth + 1))); }
        1 => { let fv__ = f__.v.get("signature").ok_or_else(|| ::std::string::String::from("missing field"))?; f__.pc = 2; return ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_blockchain_Signature_t, fv__, (&raw mut d__.signature).cast(), f__.depth + 1))); }
        _ => return ::core::result::Result::Ok(::core::option::Option::None),
    } }
}

#[rustfmt::skip]
unsafe fn c_in_logos_blockchain_Wallet_notes_response_t(f__: &mut sdk__::convert::InFrame, inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    if f__.pc == 1 { return ::core::result::Result::Ok(sdk__::convert::InAction::Done(inc__.unwrap())); }
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_blockchain_Wallet_notes_response_t>() };
    match s__.kind {
        0 => { f__.pc = 1; ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_blockchain_Wallet_notes_response_AR_Not_found_t, (unsafe { &raw const s__.value.arm_Not_found }).cast(), f__.depth + 1))) }
        1 => { f__.pc = 1; ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_blockchain_Wallet_notes_response_AR_Ok_t, (unsafe { &raw const s__.value.arm_Ok }).cast(), f__.depth + 1))) }
        2 => { f__.pc = 1; ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_blockchain_Wallet_notes_response_AR_Unavailable_t, (unsafe { &raw const s__.value.arm_Unavailable }).cast(), f__.depth + 1))) }
        k__ => ::core::result::Result::Err(::std::format!("invalid discriminant {k__} for logos_blockchain_Wallet_notes_response_t")),
    }
}

#[rustfmt::skip]
unsafe fn c_out_logos_blockchain_Wallet_notes_response_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    if f__.pc == 1 { return ::core::result::Result::Ok(::core::option::Option::None); }
    f__.pc = 1;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_blockchain_Wallet_notes_response_t>() };
    let arm__ = sdk__::schema::select_arm(<t__::blockchain::WalletNotesResponse as sdk__::typed::Typed>::schema(), f__.v).ok_or_else(|| ::std::string::String::from("no matching choice arm"))?;
    match arm__ {
        0 => { d__.kind = 0; ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_blockchain_Wallet_notes_response_AR_Not_found_t, f__.v, (unsafe { &raw mut d__.value.arm_Not_found }).cast(), f__.depth + 1))) }
        2 => { d__.kind = 1; ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_blockchain_Wallet_notes_response_AR_Ok_t, f__.v, (unsafe { &raw mut d__.value.arm_Ok }).cast(), f__.depth + 1))) }
        1 => { d__.kind = 2; ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_blockchain_Wallet_notes_response_AR_Unavailable_t, f__.v, (unsafe { &raw mut d__.value.arm_Unavailable }).cast(), f__.depth + 1))) }
        _ => ::core::result::Result::Err(::std::string::String::from("unexpected choice arm")),
    }
}

#[rustfmt::skip]
unsafe fn c_in_logos_lcn_NS_metrics_source_Collect_metrics_response_t(f__: &mut sdk__::convert::InFrame, inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    if f__.pc == 1 { return ::core::result::Result::Ok(sdk__::convert::InAction::Done(inc__.unwrap())); }
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_lcn_NS_metrics_source_Collect_metrics_response_t>() };
    match s__.kind {
        0 => { f__.pc = 1; ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_lcn_NS_metrics_source_Collect_metrics_response_AR_Map_failure_t, (unsafe { &raw const s__.value.arm_Map_failure }).cast(), f__.depth + 1))) }
        1 => { f__.pc = 1; ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_lcn_NS_metrics_source_Collect_metrics_response_AR_Map_metrics_t, (unsafe { &raw const s__.value.arm_Map_metrics }).cast(), f__.depth + 1))) }
        k__ => ::core::result::Result::Err(::std::format!("invalid discriminant {k__} for logos_lcn_NS_metrics_source_Collect_metrics_response_t")),
    }
}

#[rustfmt::skip]
unsafe fn c_out_logos_lcn_NS_metrics_source_Collect_metrics_response_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    if f__.pc == 1 { return ::core::result::Result::Ok(::core::option::Option::None); }
    f__.pc = 1;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_lcn_NS_metrics_source_Collect_metrics_response_t>() };
    let arm__ = sdk__::schema::select_arm(<t__::lcn::metrics_source::CollectMetricsResponse as sdk__::typed::Typed>::schema(), f__.v).ok_or_else(|| ::std::string::String::from("no matching choice arm"))?;
    match arm__ {
        0 => { d__.kind = 0; ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_lcn_NS_metrics_source_Collect_metrics_response_AR_Map_failure_t, f__.v, (unsafe { &raw mut d__.value.arm_Map_failure }).cast(), f__.depth + 1))) }
        1 => { d__.kind = 1; ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_lcn_NS_metrics_source_Collect_metrics_response_AR_Map_metrics_t, f__.v, (unsafe { &raw mut d__.value.arm_Map_metrics }).cast(), f__.depth + 1))) }
        _ => ::core::result::Result::Err(::std::string::String::from("unexpected choice arm")),
    }
}

#[rustfmt::skip]
unsafe fn c_in_logos_lcn_NS_metrics_source_Collect_open_metrics_text_response_t(f__: &mut sdk__::convert::InFrame, inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    if f__.pc == 1 { return ::core::result::Result::Ok(sdk__::convert::InAction::Done(inc__.unwrap())); }
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_lcn_NS_metrics_source_Collect_open_metrics_text_response_t>() };
    match s__.kind {
        0 => { f__.pc = 1; ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_lcn_NS_metrics_source_Collect_open_metrics_text_response_AR_Map_failure_t, (unsafe { &raw const s__.value.arm_Map_failure }).cast(), f__.depth + 1))) }
        1 => { f__.pc = 1; ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_lcn_NS_metrics_source_Collect_open_metrics_text_response_AR_Map_text_t, (unsafe { &raw const s__.value.arm_Map_text }).cast(), f__.depth + 1))) }
        k__ => ::core::result::Result::Err(::std::format!("invalid discriminant {k__} for logos_lcn_NS_metrics_source_Collect_open_metrics_text_response_t")),
    }
}

#[rustfmt::skip]
unsafe fn c_out_logos_lcn_NS_metrics_source_Collect_open_metrics_text_response_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    if f__.pc == 1 { return ::core::result::Result::Ok(::core::option::Option::None); }
    f__.pc = 1;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_lcn_NS_metrics_source_Collect_open_metrics_text_response_t>() };
    let arm__ = sdk__::schema::select_arm(<t__::lcn::metrics_source::CollectOpenMetricsTextResponse as sdk__::typed::Typed>::schema(), f__.v).ok_or_else(|| ::std::string::String::from("no matching choice arm"))?;
    match arm__ {
        1 => { d__.kind = 0; ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_lcn_NS_metrics_source_Collect_open_metrics_text_response_AR_Map_failure_t, f__.v, (unsafe { &raw mut d__.value.arm_Map_failure }).cast(), f__.depth + 1))) }
        0 => { d__.kind = 1; ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_lcn_NS_metrics_source_Collect_open_metrics_text_response_AR_Map_text_t, f__.v, (unsafe { &raw mut d__.value.arm_Map_text }).cast(), f__.depth + 1))) }
        _ => ::core::result::Result::Err(::std::string::String::from("unexpected choice arm")),
    }
}

#[rustfmt::skip]
unsafe fn c_in_logos_blockchain_Blend_info_response_t(f__: &mut sdk__::convert::InFrame, inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    if f__.pc == 1 { return ::core::result::Result::Ok(sdk__::convert::InAction::Done(inc__.unwrap())); }
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_blockchain_Blend_info_response_t>() };
    match s__.kind {
        0 => { f__.pc = 1; ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_blockchain_Blend_info_response_AR_Ok_t, (unsafe { &raw const s__.value.arm_Ok }).cast(), f__.depth + 1))) }
        1 => { f__.pc = 1; ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_blockchain_Blend_info_response_AR_Unavailable_t, (unsafe { &raw const s__.value.arm_Unavailable }).cast(), f__.depth + 1))) }
        k__ => ::core::result::Result::Err(::std::format!("invalid discriminant {k__} for logos_blockchain_Blend_info_response_t")),
    }
}

#[rustfmt::skip]
unsafe fn c_out_logos_blockchain_Blend_info_response_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    if f__.pc == 1 { return ::core::result::Result::Ok(::core::option::Option::None); }
    f__.pc = 1;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_blockchain_Blend_info_response_t>() };
    let arm__ = sdk__::schema::select_arm(<t__::blockchain::BlendInfoResponse as sdk__::typed::Typed>::schema(), f__.v).ok_or_else(|| ::std::string::String::from("no matching choice arm"))?;
    match arm__ {
        1 => { d__.kind = 0; ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_blockchain_Blend_info_response_AR_Ok_t, f__.v, (unsafe { &raw mut d__.value.arm_Ok }).cast(), f__.depth + 1))) }
        0 => { d__.kind = 1; ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_blockchain_Blend_info_response_AR_Unavailable_t, f__.v, (unsafe { &raw mut d__.value.arm_Unavailable }).cast(), f__.depth + 1))) }
        _ => ::core::result::Result::Err(::std::string::String::from("unexpected choice arm")),
    }
}

#[rustfmt::skip]
unsafe fn c_in_logos_blockchain_Block_event_item_t(f__: &mut sdk__::convert::InFrame, inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    if f__.pc == 1 { return ::core::result::Result::Ok(sdk__::convert::InAction::Done(inc__.unwrap())); }
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_blockchain_Block_event_item_t>() };
    match s__.kind {
        0 => { f__.pc = 1; ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_blockchain_Deposit_t, (unsafe { &raw const s__.value.arm_blockchain_Deposit }).cast(), f__.depth + 1))) }
        1 => { f__.pc = 1; ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_blockchain_Leader_reward_claimed_t, (unsafe { &raw const s__.value.arm_blockchain_Leader_reward_claimed }).cast(), f__.depth + 1))) }
        2 => { f__.pc = 1; ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_blockchain_Pow_reward_claimed_t, (unsafe { &raw const s__.value.arm_blockchain_Pow_reward_claimed }).cast(), f__.depth + 1))) }
        3 => { f__.pc = 1; ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_blockchain_Sdp_note_unlocked_t, (unsafe { &raw const s__.value.arm_blockchain_Sdp_note_unlocked }).cast(), f__.depth + 1))) }
        4 => { f__.pc = 1; ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_blockchain_Sdp_reward_distributed_t, (unsafe { &raw const s__.value.arm_blockchain_Sdp_reward_distributed }).cast(), f__.depth + 1))) }
        k__ => ::core::result::Result::Err(::std::format!("invalid discriminant {k__} for logos_blockchain_Block_event_item_t")),
    }
}

#[rustfmt::skip]
unsafe fn c_out_logos_blockchain_Block_event_item_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    if f__.pc == 1 { return ::core::result::Result::Ok(::core::option::Option::None); }
    f__.pc = 1;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_blockchain_Block_event_item_t>() };
    let arm__ = sdk__::schema::select_arm(<t__::blockchain::BlockEventItem as sdk__::typed::Typed>::schema(), f__.v).ok_or_else(|| ::std::string::String::from("no matching choice arm"))?;
    match arm__ {
        0 => { d__.kind = 0; ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_blockchain_Deposit_t, f__.v, (unsafe { &raw mut d__.value.arm_blockchain_Deposit }).cast(), f__.depth + 1))) }
        3 => { d__.kind = 1; ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_blockchain_Leader_reward_claimed_t, f__.v, (unsafe { &raw mut d__.value.arm_blockchain_Leader_reward_claimed }).cast(), f__.depth + 1))) }
        2 => { d__.kind = 2; ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_blockchain_Pow_reward_claimed_t, f__.v, (unsafe { &raw mut d__.value.arm_blockchain_Pow_reward_claimed }).cast(), f__.depth + 1))) }
        1 => { d__.kind = 3; ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_blockchain_Sdp_note_unlocked_t, f__.v, (unsafe { &raw mut d__.value.arm_blockchain_Sdp_note_unlocked }).cast(), f__.depth + 1))) }
        4 => { d__.kind = 4; ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_blockchain_Sdp_reward_distributed_t, f__.v, (unsafe { &raw mut d__.value.arm_blockchain_Sdp_reward_distributed }).cast(), f__.depth + 1))) }
        _ => ::core::result::Result::Err(::std::string::String::from("unexpected choice arm")),
    }
}

#[rustfmt::skip]
unsafe fn c_in_logos_blockchain_Pow_status_response_t(f__: &mut sdk__::convert::InFrame, inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    if f__.pc == 1 { return ::core::result::Result::Ok(sdk__::convert::InAction::Done(inc__.unwrap())); }
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_blockchain_Pow_status_response_t>() };
    match s__.kind {
        0 => { f__.pc = 1; ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_blockchain_Pow_status_response_AR_Ok_t, (unsafe { &raw const s__.value.arm_Ok }).cast(), f__.depth + 1))) }
        1 => { f__.pc = 1; ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_blockchain_Pow_status_response_AR_Unavailable_t, (unsafe { &raw const s__.value.arm_Unavailable }).cast(), f__.depth + 1))) }
        k__ => ::core::result::Result::Err(::std::format!("invalid discriminant {k__} for logos_blockchain_Pow_status_response_t")),
    }
}

#[rustfmt::skip]
unsafe fn c_out_logos_blockchain_Pow_status_response_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    if f__.pc == 1 { return ::core::result::Result::Ok(::core::option::Option::None); }
    f__.pc = 1;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_blockchain_Pow_status_response_t>() };
    let arm__ = sdk__::schema::select_arm(<t__::blockchain::PowStatusResponse as sdk__::typed::Typed>::schema(), f__.v).ok_or_else(|| ::std::string::String::from("no matching choice arm"))?;
    match arm__ {
        1 => { d__.kind = 0; ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_blockchain_Pow_status_response_AR_Ok_t, f__.v, (unsafe { &raw mut d__.value.arm_Ok }).cast(), f__.depth + 1))) }
        0 => { d__.kind = 1; ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_blockchain_Pow_status_response_AR_Unavailable_t, f__.v, (unsafe { &raw mut d__.value.arm_Unavailable }).cast(), f__.depth + 1))) }
        _ => ::core::result::Result::Err(::std::string::String::from("unexpected choice arm")),
    }
}

#[rustfmt::skip]
unsafe fn c_in_logos_blockchain_Signed_op_t(f__: &mut sdk__::convert::InFrame, mut inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_blockchain_Signed_op_t>() };
    loop { match f__.pc {
        0 => { f__.pc = 1; return ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_blockchain_Op_t, (&raw const s__.op).cast(), f__.depth + 1))); }
        1 => { f__.entries.push((sdk__::cbor::Value::text("op"), inc__.take().unwrap())); f__.pc = 2; }
        2 => { f__.pc = 3; return ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_blockchain_Op_proof_t, (&raw const s__.proof).cast(), f__.depth + 1))); }
        3 => { f__.entries.push((sdk__::cbor::Value::text("proof"), inc__.take().unwrap())); f__.pc = 4; }
        _ => return ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::Map(::core::mem::take(&mut f__.entries)))),
    } }
}

#[rustfmt::skip]
unsafe fn c_out_logos_blockchain_Signed_op_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_blockchain_Signed_op_t>() };
    loop { match f__.pc {
        0 => { let fv__ = f__.v.get("op").ok_or_else(|| ::std::string::String::from("missing field"))?; f__.pc = 1; return ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_blockchain_Op_t, fv__, (&raw mut d__.op).cast(), f__.depth + 1))); }
        1 => { let fv__ = f__.v.get("proof").ok_or_else(|| ::std::string::String::from("missing field"))?; f__.pc = 2; return ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_blockchain_Op_proof_t, fv__, (&raw mut d__.proof).cast(), f__.depth + 1))); }
        _ => return ::core::result::Result::Ok(::core::option::Option::None),
    } }
}

#[rustfmt::skip]
unsafe fn c_in_logos_blockchain_Wallet_fund_tx_response_AR_Ok_t(f__: &mut sdk__::convert::InFrame, mut inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_blockchain_Wallet_fund_tx_response_AR_Ok_t>() };
    loop { match f__.pc {
        0 => { f__.entries.push((sdk__::cbor::Value::text("fork_digest"), sdk__::cbor::Value::Bytes(s__.fork_digest[..32].to_vec()))); f__.pc = 1; }
        1 => { let n__ = sdk__::arena::counted(s__.ops, s__.ops_count)?; if n__ == 0 { f__.entries.push((sdk__::cbor::Value::text("ops"), sdk__::cbor::Value::Array(::std::vec::Vec::new()))); f__.pc = 3; } else { f__.list = ::std::vec::Vec::with_capacity(n__); f__.i = 1; f__.pc = 2; return ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_blockchain_Op_t, s__.ops.cast(), f__.depth + 2))); } }
        2 => { if let ::core::option::Option::Some(v__) = inc__.take() { f__.list.push(v__); } if f__.i < s__.ops_count { let idx__ = f__.i; f__.i += 1; return ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_blockchain_Op_t, unsafe { s__.ops.add(idx__) }.cast(), f__.depth + 2))); } f__.entries.push((sdk__::cbor::Value::text("ops"), sdk__::cbor::Value::Array(::core::mem::take(&mut f__.list)))); f__.pc = 3; }
        3 => { f__.entries.push((sdk__::cbor::Value::text("status"), unsafe { sdk__::arena::in_text(s__.status)? })); f__.pc = 4; }
        4 => { f__.pc = 5; return ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_blockchain_Header_id_t, (&raw const s__.tip).cast(), f__.depth + 1))); }
        5 => { f__.entries.push((sdk__::cbor::Value::text("tip"), inc__.take().unwrap())); f__.pc = 6; }
        6 => { if !s__.has_transfer_proof { f__.pc = 8; continue; } f__.pc = 7; return ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_blockchain_Op_proof_t, (&raw const s__.transfer_proof).cast(), f__.depth + 1))); }
        7 => { f__.entries.push((sdk__::cbor::Value::text("transfer_proof"), inc__.take().unwrap())); f__.pc = 8; }
        _ => return ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::Map(::core::mem::take(&mut f__.entries)))),
    } }
}

#[rustfmt::skip]
unsafe fn c_out_logos_blockchain_Wallet_fund_tx_response_AR_Ok_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_blockchain_Wallet_fund_tx_response_AR_Ok_t>() };
    loop { match f__.pc {
        0 => { let fv__ = f__.v.get("fork_digest").ok_or_else(|| ::std::string::String::from("missing field"))?; sdk__::convert::out_exact_bytes(fv__, &mut d__.fork_digest)?; f__.pc = 1; }
        1 => { let fv__ = f__.v.get("ops").ok_or_else(|| ::std::string::String::from("missing field"))?; let xs__ = fv__.as_array().ok_or_else(|| ::std::string::String::from("expected list"))?; let buf__ = a__.list::<t__::C::logos_blockchain_Op_t>(xs__.len())?; d__.ops = buf__.cast_const(); d__.ops_count = xs__.len(); if xs__.is_empty() { f__.pc = 3; } else { f__.list_dst = buf__.cast(); f__.i = 1; f__.pc = 2; return ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_blockchain_Op_t, &xs__[0], buf__.cast(), f__.depth + 2))); } }
        2 => { let xs__ = f__.v.get("ops").and_then(sdk__::cbor::Value::as_array).ok_or_else(|| ::std::string::String::from("expected list"))?; if f__.i < xs__.len() { let idx__ = f__.i; f__.i += 1; let dst__ = unsafe { f__.list_dst.cast::<t__::C::logos_blockchain_Op_t>().add(idx__) }; return ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_blockchain_Op_t, &xs__[idx__], dst__.cast(), f__.depth + 2))); } f__.pc = 3; }
        3 => { let fv__ = f__.v.get("status").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.status = sdk__::convert::out_text(a__, fv__)?; f__.pc = 4; }
        4 => { let fv__ = f__.v.get("tip").ok_or_else(|| ::std::string::String::from("missing field"))?; f__.pc = 5; return ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_blockchain_Header_id_t, fv__, (&raw mut d__.tip).cast(), f__.depth + 1))); }
        5 => { let ::core::option::Option::Some(fv__) = f__.v.get("transfer_proof") else { d__.has_transfer_proof = false; f__.pc = 6; continue; }; d__.has_transfer_proof = true; f__.pc = 6; return ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_blockchain_Op_proof_t, fv__, (&raw mut d__.transfer_proof).cast(), f__.depth + 1))); }
        _ => return ::core::result::Result::Ok(::core::option::Option::None),
    } }
}

#[rustfmt::skip]
unsafe fn c_in_logos_blockchain_Block_events_response_AR_Ok_t(f__: &mut sdk__::convert::InFrame, mut inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_blockchain_Block_events_response_AR_Ok_t>() };
    loop { match f__.pc {
        0 => { let n__ = sdk__::arena::counted(s__.events, s__.events_count)?; if n__ == 0 { f__.entries.push((sdk__::cbor::Value::text("events"), sdk__::cbor::Value::Array(::std::vec::Vec::new()))); f__.pc = 2; } else { f__.list = ::std::vec::Vec::with_capacity(n__); f__.i = 1; f__.pc = 1; return ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_blockchain_Block_event_item_t, s__.events.cast(), f__.depth + 2))); } }
        1 => { if let ::core::option::Option::Some(v__) = inc__.take() { f__.list.push(v__); } if f__.i < s__.events_count { let idx__ = f__.i; f__.i += 1; return ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_blockchain_Block_event_item_t, unsafe { s__.events.add(idx__) }.cast(), f__.depth + 2))); } f__.entries.push((sdk__::cbor::Value::text("events"), sdk__::cbor::Value::Array(::core::mem::take(&mut f__.list)))); f__.pc = 2; }
        2 => { f__.entries.push((sdk__::cbor::Value::text("status"), unsafe { sdk__::arena::in_text(s__.status)? })); f__.pc = 3; }
        _ => return ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::Map(::core::mem::take(&mut f__.entries)))),
    } }
}

#[rustfmt::skip]
unsafe fn c_out_logos_blockchain_Block_events_response_AR_Ok_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_blockchain_Block_events_response_AR_Ok_t>() };
    loop { match f__.pc {
        0 => { let fv__ = f__.v.get("events").ok_or_else(|| ::std::string::String::from("missing field"))?; let xs__ = fv__.as_array().ok_or_else(|| ::std::string::String::from("expected list"))?; let buf__ = a__.list::<t__::C::logos_blockchain_Block_event_item_t>(xs__.len())?; d__.events = buf__.cast_const(); d__.events_count = xs__.len(); if xs__.is_empty() { f__.pc = 2; } else { f__.list_dst = buf__.cast(); f__.i = 1; f__.pc = 1; return ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_blockchain_Block_event_item_t, &xs__[0], buf__.cast(), f__.depth + 2))); } }
        1 => { let xs__ = f__.v.get("events").and_then(sdk__::cbor::Value::as_array).ok_or_else(|| ::std::string::String::from("expected list"))?; if f__.i < xs__.len() { let idx__ = f__.i; f__.i += 1; let dst__ = unsafe { f__.list_dst.cast::<t__::C::logos_blockchain_Block_event_item_t>().add(idx__) }; return ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_blockchain_Block_event_item_t, &xs__[idx__], dst__.cast(), f__.depth + 2))); } f__.pc = 2; }
        2 => { let fv__ = f__.v.get("status").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.status = sdk__::convert::out_text(a__, fv__)?; f__.pc = 3; }
        _ => return ::core::result::Result::Ok(::core::option::Option::None),
    } }
}

#[rustfmt::skip]
unsafe fn c_in_logos_blockchain_Transaction_data_t(f__: &mut sdk__::convert::InFrame, mut inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_blockchain_Transaction_data_t>() };
    loop { match f__.pc {
        0 => { f__.entries.push((sdk__::cbor::Value::text("fork_digest"), sdk__::cbor::Value::Bytes(s__.fork_digest[..32].to_vec()))); f__.pc = 1; }
        1 => { let n__ = sdk__::arena::counted(s__.ops, s__.ops_count)?; if n__ == 0 { f__.entries.push((sdk__::cbor::Value::text("ops"), sdk__::cbor::Value::Array(::std::vec::Vec::new()))); f__.pc = 3; } else { f__.list = ::std::vec::Vec::with_capacity(n__); f__.i = 1; f__.pc = 2; return ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_blockchain_Signed_op_t, s__.ops.cast(), f__.depth + 2))); } }
        2 => { if let ::core::option::Option::Some(v__) = inc__.take() { f__.list.push(v__); } if f__.i < s__.ops_count { let idx__ = f__.i; f__.i += 1; return ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_blockchain_Signed_op_t, unsafe { s__.ops.add(idx__) }.cast(), f__.depth + 2))); } f__.entries.push((sdk__::cbor::Value::text("ops"), sdk__::cbor::Value::Array(::core::mem::take(&mut f__.list)))); f__.pc = 3; }
        _ => return ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::Map(::core::mem::take(&mut f__.entries)))),
    } }
}

#[rustfmt::skip]
unsafe fn c_out_logos_blockchain_Transaction_data_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_blockchain_Transaction_data_t>() };
    loop { match f__.pc {
        0 => { let fv__ = f__.v.get("fork_digest").ok_or_else(|| ::std::string::String::from("missing field"))?; sdk__::convert::out_exact_bytes(fv__, &mut d__.fork_digest)?; f__.pc = 1; }
        1 => { let fv__ = f__.v.get("ops").ok_or_else(|| ::std::string::String::from("missing field"))?; let xs__ = fv__.as_array().ok_or_else(|| ::std::string::String::from("expected list"))?; let buf__ = a__.list::<t__::C::logos_blockchain_Signed_op_t>(xs__.len())?; d__.ops = buf__.cast_const(); d__.ops_count = xs__.len(); if xs__.is_empty() { f__.pc = 3; } else { f__.list_dst = buf__.cast(); f__.i = 1; f__.pc = 2; return ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_blockchain_Signed_op_t, &xs__[0], buf__.cast(), f__.depth + 2))); } }
        2 => { let xs__ = f__.v.get("ops").and_then(sdk__::cbor::Value::as_array).ok_or_else(|| ::std::string::String::from("expected list"))?; if f__.i < xs__.len() { let idx__ = f__.i; f__.i += 1; let dst__ = unsafe { f__.list_dst.cast::<t__::C::logos_blockchain_Signed_op_t>().add(idx__) }; return ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_blockchain_Signed_op_t, &xs__[idx__], dst__.cast(), f__.depth + 2))); } f__.pc = 3; }
        _ => return ::core::result::Result::Ok(::core::option::Option::None),
    } }
}

#[rustfmt::skip]
unsafe fn c_in_logos_blockchain_Wallet_fund_tx_response_t(f__: &mut sdk__::convert::InFrame, inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    if f__.pc == 1 { return ::core::result::Result::Ok(sdk__::convert::InAction::Done(inc__.unwrap())); }
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_blockchain_Wallet_fund_tx_response_t>() };
    match s__.kind {
        0 => { f__.pc = 1; ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_blockchain_Wallet_fund_tx_response_AR_Ok_t, (unsafe { &raw const s__.value.arm_Ok }).cast(), f__.depth + 1))) }
        1 => { f__.pc = 1; ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_blockchain_Wallet_fund_tx_response_AR_Unavailable_t, (unsafe { &raw const s__.value.arm_Unavailable }).cast(), f__.depth + 1))) }
        k__ => ::core::result::Result::Err(::std::format!("invalid discriminant {k__} for logos_blockchain_Wallet_fund_tx_response_t")),
    }
}

#[rustfmt::skip]
unsafe fn c_out_logos_blockchain_Wallet_fund_tx_response_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    if f__.pc == 1 { return ::core::result::Result::Ok(::core::option::Option::None); }
    f__.pc = 1;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_blockchain_Wallet_fund_tx_response_t>() };
    let arm__ = sdk__::schema::select_arm(<t__::blockchain::WalletFundTxResponse as sdk__::typed::Typed>::schema(), f__.v).ok_or_else(|| ::std::string::String::from("no matching choice arm"))?;
    match arm__ {
        1 => { d__.kind = 0; ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_blockchain_Wallet_fund_tx_response_AR_Ok_t, f__.v, (unsafe { &raw mut d__.value.arm_Ok }).cast(), f__.depth + 1))) }
        0 => { d__.kind = 1; ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_blockchain_Wallet_fund_tx_response_AR_Unavailable_t, f__.v, (unsafe { &raw mut d__.value.arm_Unavailable }).cast(), f__.depth + 1))) }
        _ => ::core::result::Result::Err(::std::string::String::from("unexpected choice arm")),
    }
}

#[rustfmt::skip]
unsafe fn c_in_logos_blockchain_Block_data_t(f__: &mut sdk__::convert::InFrame, mut inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_blockchain_Block_data_t>() };
    loop { match f__.pc {
        0 => { f__.pc = 1; return ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_blockchain_Header_t, (&raw const s__.header).cast(), f__.depth + 1))); }
        1 => { f__.entries.push((sdk__::cbor::Value::text("header"), inc__.take().unwrap())); f__.pc = 2; }
        2 => { f__.pc = 3; return ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_blockchain_Signature_t, (&raw const s__.signature).cast(), f__.depth + 1))); }
        3 => { f__.entries.push((sdk__::cbor::Value::text("signature"), inc__.take().unwrap())); f__.pc = 4; }
        4 => { let n__ = sdk__::arena::counted(s__.transactions, s__.transactions_count)?; if n__ == 0 { f__.entries.push((sdk__::cbor::Value::text("transactions"), sdk__::cbor::Value::Array(::std::vec::Vec::new()))); f__.pc = 6; } else { f__.list = ::std::vec::Vec::with_capacity(n__); f__.i = 1; f__.pc = 5; return ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_blockchain_Transaction_data_t, s__.transactions.cast(), f__.depth + 2))); } }
        5 => { if let ::core::option::Option::Some(v__) = inc__.take() { f__.list.push(v__); } if f__.i < s__.transactions_count { let idx__ = f__.i; f__.i += 1; return ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_blockchain_Transaction_data_t, unsafe { s__.transactions.add(idx__) }.cast(), f__.depth + 2))); } f__.entries.push((sdk__::cbor::Value::text("transactions"), sdk__::cbor::Value::Array(::core::mem::take(&mut f__.list)))); f__.pc = 6; }
        6 => { let n__ = sdk__::arena::counted(s__.uncles, s__.uncles_count)?; if n__ == 0 { f__.entries.push((sdk__::cbor::Value::text("uncles"), sdk__::cbor::Value::Array(::std::vec::Vec::new()))); f__.pc = 8; } else { f__.list = ::std::vec::Vec::with_capacity(n__); f__.i = 1; f__.pc = 7; return ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_blockchain_Uncle_t, s__.uncles.cast(), f__.depth + 2))); } }
        7 => { if let ::core::option::Option::Some(v__) = inc__.take() { f__.list.push(v__); } if f__.i < s__.uncles_count { let idx__ = f__.i; f__.i += 1; return ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_blockchain_Uncle_t, unsafe { s__.uncles.add(idx__) }.cast(), f__.depth + 2))); } f__.entries.push((sdk__::cbor::Value::text("uncles"), sdk__::cbor::Value::Array(::core::mem::take(&mut f__.list)))); f__.pc = 8; }
        _ => return ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::Map(::core::mem::take(&mut f__.entries)))),
    } }
}

#[rustfmt::skip]
unsafe fn c_out_logos_blockchain_Block_data_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_blockchain_Block_data_t>() };
    loop { match f__.pc {
        0 => { let fv__ = f__.v.get("header").ok_or_else(|| ::std::string::String::from("missing field"))?; f__.pc = 1; return ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_blockchain_Header_t, fv__, (&raw mut d__.header).cast(), f__.depth + 1))); }
        1 => { let fv__ = f__.v.get("signature").ok_or_else(|| ::std::string::String::from("missing field"))?; f__.pc = 2; return ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_blockchain_Signature_t, fv__, (&raw mut d__.signature).cast(), f__.depth + 1))); }
        2 => { let fv__ = f__.v.get("transactions").ok_or_else(|| ::std::string::String::from("missing field"))?; let xs__ = fv__.as_array().ok_or_else(|| ::std::string::String::from("expected list"))?; let buf__ = a__.list::<t__::C::logos_blockchain_Transaction_data_t>(xs__.len())?; d__.transactions = buf__.cast_const(); d__.transactions_count = xs__.len(); if xs__.is_empty() { f__.pc = 4; } else { f__.list_dst = buf__.cast(); f__.i = 1; f__.pc = 3; return ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_blockchain_Transaction_data_t, &xs__[0], buf__.cast(), f__.depth + 2))); } }
        3 => { let xs__ = f__.v.get("transactions").and_then(sdk__::cbor::Value::as_array).ok_or_else(|| ::std::string::String::from("expected list"))?; if f__.i < xs__.len() { let idx__ = f__.i; f__.i += 1; let dst__ = unsafe { f__.list_dst.cast::<t__::C::logos_blockchain_Transaction_data_t>().add(idx__) }; return ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_blockchain_Transaction_data_t, &xs__[idx__], dst__.cast(), f__.depth + 2))); } f__.pc = 4; }
        4 => { let fv__ = f__.v.get("uncles").ok_or_else(|| ::std::string::String::from("missing field"))?; let xs__ = fv__.as_array().ok_or_else(|| ::std::string::String::from("expected list"))?; let buf__ = a__.list::<t__::C::logos_blockchain_Uncle_t>(xs__.len())?; d__.uncles = buf__.cast_const(); d__.uncles_count = xs__.len(); if xs__.is_empty() { f__.pc = 6; } else { f__.list_dst = buf__.cast(); f__.i = 1; f__.pc = 5; return ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_blockchain_Uncle_t, &xs__[0], buf__.cast(), f__.depth + 2))); } }
        5 => { let xs__ = f__.v.get("uncles").and_then(sdk__::cbor::Value::as_array).ok_or_else(|| ::std::string::String::from("expected list"))?; if f__.i < xs__.len() { let idx__ = f__.i; f__.i += 1; let dst__ = unsafe { f__.list_dst.cast::<t__::C::logos_blockchain_Uncle_t>().add(idx__) }; return ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_blockchain_Uncle_t, &xs__[idx__], dst__.cast(), f__.depth + 2))); } f__.pc = 6; }
        _ => return ::core::result::Result::Ok(::core::option::Option::None),
    } }
}

#[rustfmt::skip]
unsafe fn c_in_logos_blockchain_Block_events_response_t(f__: &mut sdk__::convert::InFrame, inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    if f__.pc == 1 { return ::core::result::Result::Ok(sdk__::convert::InAction::Done(inc__.unwrap())); }
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_blockchain_Block_events_response_t>() };
    match s__.kind {
        0 => { f__.pc = 1; ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_blockchain_Block_events_response_AR_Not_found_t, (unsafe { &raw const s__.value.arm_Not_found }).cast(), f__.depth + 1))) }
        1 => { f__.pc = 1; ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_blockchain_Block_events_response_AR_Ok_t, (unsafe { &raw const s__.value.arm_Ok }).cast(), f__.depth + 1))) }
        2 => { f__.pc = 1; ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_blockchain_Block_events_response_AR_Unavailable_t, (unsafe { &raw const s__.value.arm_Unavailable }).cast(), f__.depth + 1))) }
        k__ => ::core::result::Result::Err(::std::format!("invalid discriminant {k__} for logos_blockchain_Block_events_response_t")),
    }
}

#[rustfmt::skip]
unsafe fn c_out_logos_blockchain_Block_events_response_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    if f__.pc == 1 { return ::core::result::Result::Ok(::core::option::Option::None); }
    f__.pc = 1;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_blockchain_Block_events_response_t>() };
    let arm__ = sdk__::schema::select_arm(<t__::blockchain::BlockEventsResponse as sdk__::typed::Typed>::schema(), f__.v).ok_or_else(|| ::std::string::String::from("no matching choice arm"))?;
    match arm__ {
        0 => { d__.kind = 0; ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_blockchain_Block_events_response_AR_Not_found_t, f__.v, (unsafe { &raw mut d__.value.arm_Not_found }).cast(), f__.depth + 1))) }
        1 => { d__.kind = 1; ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_blockchain_Block_events_response_AR_Ok_t, f__.v, (unsafe { &raw mut d__.value.arm_Ok }).cast(), f__.depth + 1))) }
        2 => { d__.kind = 2; ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_blockchain_Block_events_response_AR_Unavailable_t, f__.v, (unsafe { &raw mut d__.value.arm_Unavailable }).cast(), f__.depth + 1))) }
        _ => ::core::result::Result::Err(::std::string::String::from("unexpected choice arm")),
    }
}

#[rustfmt::skip]
unsafe fn c_in_logos_blockchain_Transaction_response_AR_Ok_t(f__: &mut sdk__::convert::InFrame, mut inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_blockchain_Transaction_response_AR_Ok_t>() };
    loop { match f__.pc {
        0 => { f__.entries.push((sdk__::cbor::Value::text("status"), unsafe { sdk__::arena::in_text(s__.status)? })); f__.pc = 1; }
        1 => { f__.pc = 2; return ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_blockchain_Transaction_data_t, (&raw const s__.transaction).cast(), f__.depth + 1))); }
        2 => { f__.entries.push((sdk__::cbor::Value::text("transaction"), inc__.take().unwrap())); f__.pc = 3; }
        _ => return ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::Map(::core::mem::take(&mut f__.entries)))),
    } }
}

#[rustfmt::skip]
unsafe fn c_out_logos_blockchain_Transaction_response_AR_Ok_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_blockchain_Transaction_response_AR_Ok_t>() };
    loop { match f__.pc {
        0 => { let fv__ = f__.v.get("status").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.status = sdk__::convert::out_text(a__, fv__)?; f__.pc = 1; }
        1 => { let fv__ = f__.v.get("transaction").ok_or_else(|| ::std::string::String::from("missing field"))?; f__.pc = 2; return ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_blockchain_Transaction_data_t, fv__, (&raw mut d__.transaction).cast(), f__.depth + 1))); }
        _ => return ::core::result::Result::Ok(::core::option::Option::None),
    } }
}

#[rustfmt::skip]
unsafe fn c_in_logos_blockchain_Block_response_AR_Ok_t(f__: &mut sdk__::convert::InFrame, mut inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_blockchain_Block_response_AR_Ok_t>() };
    loop { match f__.pc {
        0 => { f__.pc = 1; return ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_blockchain_Block_data_t, (&raw const s__.block).cast(), f__.depth + 1))); }
        1 => { f__.entries.push((sdk__::cbor::Value::text("block"), inc__.take().unwrap())); f__.pc = 2; }
        2 => { f__.entries.push((sdk__::cbor::Value::text("status"), unsafe { sdk__::arena::in_text(s__.status)? })); f__.pc = 3; }
        _ => return ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::Map(::core::mem::take(&mut f__.entries)))),
    } }
}

#[rustfmt::skip]
unsafe fn c_out_logos_blockchain_Block_response_AR_Ok_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_blockchain_Block_response_AR_Ok_t>() };
    loop { match f__.pc {
        0 => { let fv__ = f__.v.get("block").ok_or_else(|| ::std::string::String::from("missing field"))?; f__.pc = 1; return ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_blockchain_Block_data_t, fv__, (&raw mut d__.block).cast(), f__.depth + 1))); }
        1 => { let fv__ = f__.v.get("status").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.status = sdk__::convert::out_text(a__, fv__)?; f__.pc = 2; }
        _ => return ::core::result::Result::Ok(::core::option::Option::None),
    } }
}

#[rustfmt::skip]
unsafe fn c_in_logos_blockchain_Blocks_entry_AR_Block_t(f__: &mut sdk__::convert::InFrame, mut inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_blockchain_Blocks_entry_AR_Block_t>() };
    loop { match f__.pc {
        0 => { f__.pc = 1; return ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_blockchain_Block_data_t, (&raw const s__.block).cast(), f__.depth + 1))); }
        1 => { f__.entries.push((sdk__::cbor::Value::text("block"), inc__.take().unwrap())); f__.pc = 2; }
        2 => { f__.entries.push((sdk__::cbor::Value::text("kind"), unsafe { sdk__::arena::in_text(s__.kind)? })); f__.pc = 3; }
        _ => return ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::Map(::core::mem::take(&mut f__.entries)))),
    } }
}

#[rustfmt::skip]
unsafe fn c_out_logos_blockchain_Blocks_entry_AR_Block_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_blockchain_Blocks_entry_AR_Block_t>() };
    loop { match f__.pc {
        0 => { let fv__ = f__.v.get("block").ok_or_else(|| ::std::string::String::from("missing field"))?; f__.pc = 1; return ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_blockchain_Block_data_t, fv__, (&raw mut d__.block).cast(), f__.depth + 1))); }
        1 => { let fv__ = f__.v.get("kind").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.kind = sdk__::convert::out_text(a__, fv__)?; f__.pc = 2; }
        _ => return ::core::result::Result::Ok(::core::option::Option::None),
    } }
}

#[rustfmt::skip]
unsafe fn c_in_logos_blockchain_Transaction_response_t(f__: &mut sdk__::convert::InFrame, inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    if f__.pc == 1 { return ::core::result::Result::Ok(sdk__::convert::InAction::Done(inc__.unwrap())); }
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_blockchain_Transaction_response_t>() };
    match s__.kind {
        0 => { f__.pc = 1; ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_blockchain_Transaction_response_AR_Not_found_t, (unsafe { &raw const s__.value.arm_Not_found }).cast(), f__.depth + 1))) }
        1 => { f__.pc = 1; ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_blockchain_Transaction_response_AR_Ok_t, (unsafe { &raw const s__.value.arm_Ok }).cast(), f__.depth + 1))) }
        2 => { f__.pc = 1; ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_blockchain_Transaction_response_AR_Unavailable_t, (unsafe { &raw const s__.value.arm_Unavailable }).cast(), f__.depth + 1))) }
        k__ => ::core::result::Result::Err(::std::format!("invalid discriminant {k__} for logos_blockchain_Transaction_response_t")),
    }
}

#[rustfmt::skip]
unsafe fn c_out_logos_blockchain_Transaction_response_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    if f__.pc == 1 { return ::core::result::Result::Ok(::core::option::Option::None); }
    f__.pc = 1;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_blockchain_Transaction_response_t>() };
    let arm__ = sdk__::schema::select_arm(<t__::blockchain::TransactionResponse as sdk__::typed::Typed>::schema(), f__.v).ok_or_else(|| ::std::string::String::from("no matching choice arm"))?;
    match arm__ {
        0 => { d__.kind = 0; ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_blockchain_Transaction_response_AR_Not_found_t, f__.v, (unsafe { &raw mut d__.value.arm_Not_found }).cast(), f__.depth + 1))) }
        1 => { d__.kind = 1; ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_blockchain_Transaction_response_AR_Ok_t, f__.v, (unsafe { &raw mut d__.value.arm_Ok }).cast(), f__.depth + 1))) }
        2 => { d__.kind = 2; ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_blockchain_Transaction_response_AR_Unavailable_t, f__.v, (unsafe { &raw mut d__.value.arm_Unavailable }).cast(), f__.depth + 1))) }
        _ => ::core::result::Result::Err(::std::string::String::from("unexpected choice arm")),
    }
}

#[rustfmt::skip]
unsafe fn c_in_logos_blockchain_Block_response_t(f__: &mut sdk__::convert::InFrame, inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    if f__.pc == 1 { return ::core::result::Result::Ok(sdk__::convert::InAction::Done(inc__.unwrap())); }
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_blockchain_Block_response_t>() };
    match s__.kind {
        0 => { f__.pc = 1; ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_blockchain_Block_response_AR_Not_found_t, (unsafe { &raw const s__.value.arm_Not_found }).cast(), f__.depth + 1))) }
        1 => { f__.pc = 1; ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_blockchain_Block_response_AR_Ok_t, (unsafe { &raw const s__.value.arm_Ok }).cast(), f__.depth + 1))) }
        2 => { f__.pc = 1; ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_blockchain_Block_response_AR_Unavailable_t, (unsafe { &raw const s__.value.arm_Unavailable }).cast(), f__.depth + 1))) }
        k__ => ::core::result::Result::Err(::std::format!("invalid discriminant {k__} for logos_blockchain_Block_response_t")),
    }
}

#[rustfmt::skip]
unsafe fn c_out_logos_blockchain_Block_response_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    if f__.pc == 1 { return ::core::result::Result::Ok(::core::option::Option::None); }
    f__.pc = 1;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_blockchain_Block_response_t>() };
    let arm__ = sdk__::schema::select_arm(<t__::blockchain::BlockResponse as sdk__::typed::Typed>::schema(), f__.v).ok_or_else(|| ::std::string::String::from("no matching choice arm"))?;
    match arm__ {
        0 => { d__.kind = 0; ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_blockchain_Block_response_AR_Not_found_t, f__.v, (unsafe { &raw mut d__.value.arm_Not_found }).cast(), f__.depth + 1))) }
        1 => { d__.kind = 1; ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_blockchain_Block_response_AR_Ok_t, f__.v, (unsafe { &raw mut d__.value.arm_Ok }).cast(), f__.depth + 1))) }
        2 => { d__.kind = 2; ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_blockchain_Block_response_AR_Unavailable_t, f__.v, (unsafe { &raw mut d__.value.arm_Unavailable }).cast(), f__.depth + 1))) }
        _ => ::core::result::Result::Err(::std::string::String::from("unexpected choice arm")),
    }
}

#[rustfmt::skip]
unsafe fn c_in_logos_blockchain_Blocks_entry_t(f__: &mut sdk__::convert::InFrame, inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    if f__.pc == 1 { return ::core::result::Result::Ok(sdk__::convert::InAction::Done(inc__.unwrap())); }
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_blockchain_Blocks_entry_t>() };
    match s__.kind {
        0 => { f__.pc = 1; ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_blockchain_Blocks_entry_AR_Block_t, (unsafe { &raw const s__.value.arm_Block }).cast(), f__.depth + 1))) }
        1 => { f__.pc = 1; ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_blockchain_Blocks_entry_AR_Unmapped_t, (unsafe { &raw const s__.value.arm_Unmapped }).cast(), f__.depth + 1))) }
        k__ => ::core::result::Result::Err(::std::format!("invalid discriminant {k__} for logos_blockchain_Blocks_entry_t")),
    }
}

#[rustfmt::skip]
unsafe fn c_out_logos_blockchain_Blocks_entry_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    if f__.pc == 1 { return ::core::result::Result::Ok(::core::option::Option::None); }
    f__.pc = 1;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_blockchain_Blocks_entry_t>() };
    let arm__ = sdk__::schema::select_arm(<t__::blockchain::BlocksEntry as sdk__::typed::Typed>::schema(), f__.v).ok_or_else(|| ::std::string::String::from("no matching choice arm"))?;
    match arm__ {
        1 => { d__.kind = 0; ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_blockchain_Blocks_entry_AR_Block_t, f__.v, (unsafe { &raw mut d__.value.arm_Block }).cast(), f__.depth + 1))) }
        0 => { d__.kind = 1; ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_blockchain_Blocks_entry_AR_Unmapped_t, f__.v, (unsafe { &raw mut d__.value.arm_Unmapped }).cast(), f__.depth + 1))) }
        _ => ::core::result::Result::Err(::std::string::String::from("unexpected choice arm")),
    }
}

#[rustfmt::skip]
unsafe fn c_in_logos_blockchain_Blocks_response_AR_Ok_t(f__: &mut sdk__::convert::InFrame, mut inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_blockchain_Blocks_response_AR_Ok_t>() };
    loop { match f__.pc {
        0 => { let n__ = sdk__::arena::counted(s__.blocks, s__.blocks_count)?; if n__ == 0 { f__.entries.push((sdk__::cbor::Value::text("blocks"), sdk__::cbor::Value::Array(::std::vec::Vec::new()))); f__.pc = 2; } else { f__.list = ::std::vec::Vec::with_capacity(n__); f__.i = 1; f__.pc = 1; return ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_blockchain_Blocks_entry_t, s__.blocks.cast(), f__.depth + 2))); } }
        1 => { if let ::core::option::Option::Some(v__) = inc__.take() { f__.list.push(v__); } if f__.i < s__.blocks_count { let idx__ = f__.i; f__.i += 1; return ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_blockchain_Blocks_entry_t, unsafe { s__.blocks.add(idx__) }.cast(), f__.depth + 2))); } f__.entries.push((sdk__::cbor::Value::text("blocks"), sdk__::cbor::Value::Array(::core::mem::take(&mut f__.list)))); f__.pc = 2; }
        2 => { f__.entries.push((sdk__::cbor::Value::text("lib_slot"), sdk__::cbor::Value::Uint(s__.lib_slot))); f__.pc = 3; }
        3 => { if !s__.has_next_slot { f__.pc = 4; continue; } f__.entries.push((sdk__::cbor::Value::text("next_slot"), sdk__::cbor::Value::Uint(s__.next_slot))); f__.pc = 4; }
        4 => { f__.entries.push((sdk__::cbor::Value::text("status"), unsafe { sdk__::arena::in_text(s__.status)? })); f__.pc = 5; }
        _ => return ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::Map(::core::mem::take(&mut f__.entries)))),
    } }
}

#[rustfmt::skip]
unsafe fn c_out_logos_blockchain_Blocks_response_AR_Ok_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_blockchain_Blocks_response_AR_Ok_t>() };
    loop { match f__.pc {
        0 => { let fv__ = f__.v.get("blocks").ok_or_else(|| ::std::string::String::from("missing field"))?; let xs__ = fv__.as_array().ok_or_else(|| ::std::string::String::from("expected list"))?; let buf__ = a__.list::<t__::C::logos_blockchain_Blocks_entry_t>(xs__.len())?; d__.blocks = buf__.cast_const(); d__.blocks_count = xs__.len(); if xs__.is_empty() { f__.pc = 2; } else { f__.list_dst = buf__.cast(); f__.i = 1; f__.pc = 1; return ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_blockchain_Blocks_entry_t, &xs__[0], buf__.cast(), f__.depth + 2))); } }
        1 => { let xs__ = f__.v.get("blocks").and_then(sdk__::cbor::Value::as_array).ok_or_else(|| ::std::string::String::from("expected list"))?; if f__.i < xs__.len() { let idx__ = f__.i; f__.i += 1; let dst__ = unsafe { f__.list_dst.cast::<t__::C::logos_blockchain_Blocks_entry_t>().add(idx__) }; return ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_blockchain_Blocks_entry_t, &xs__[idx__], dst__.cast(), f__.depth + 2))); } f__.pc = 2; }
        2 => { let fv__ = f__.v.get("lib_slot").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.lib_slot = sdk__::convert::out_u64(fv__)?; f__.pc = 3; }
        3 => { let ::core::option::Option::Some(fv__) = f__.v.get("next_slot") else { d__.has_next_slot = false; f__.pc = 4; continue; }; d__.has_next_slot = true; d__.next_slot = sdk__::convert::out_u64(fv__)?; f__.pc = 4; }
        4 => { let fv__ = f__.v.get("status").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.status = sdk__::convert::out_text(a__, fv__)?; f__.pc = 5; }
        _ => return ::core::result::Result::Ok(::core::option::Option::None),
    } }
}

#[rustfmt::skip]
unsafe fn c_in_logos_blockchain_Blocks_response_t(f__: &mut sdk__::convert::InFrame, inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    if f__.pc == 1 { return ::core::result::Result::Ok(sdk__::convert::InAction::Done(inc__.unwrap())); }
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_blockchain_Blocks_response_t>() };
    match s__.kind {
        0 => { f__.pc = 1; ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_blockchain_Blocks_response_AR_Ok_t, (unsafe { &raw const s__.value.arm_Ok }).cast(), f__.depth + 1))) }
        1 => { f__.pc = 1; ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_blockchain_Blocks_response_AR_Unavailable_t, (unsafe { &raw const s__.value.arm_Unavailable }).cast(), f__.depth + 1))) }
        k__ => ::core::result::Result::Err(::std::format!("invalid discriminant {k__} for logos_blockchain_Blocks_response_t")),
    }
}

#[rustfmt::skip]
unsafe fn c_out_logos_blockchain_Blocks_response_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    if f__.pc == 1 { return ::core::result::Result::Ok(::core::option::Option::None); }
    f__.pc = 1;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_blockchain_Blocks_response_t>() };
    let arm__ = sdk__::schema::select_arm(<t__::blockchain::BlocksResponse as sdk__::typed::Typed>::schema(), f__.v).ok_or_else(|| ::std::string::String::from("no matching choice arm"))?;
    match arm__ {
        1 => { d__.kind = 0; ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_blockchain_Blocks_response_AR_Ok_t, f__.v, (unsafe { &raw mut d__.value.arm_Ok }).cast(), f__.depth + 1))) }
        0 => { d__.kind = 1; ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_blockchain_Blocks_response_AR_Unavailable_t, f__.v, (unsafe { &raw mut d__.value.arm_Unavailable }).cast(), f__.depth + 1))) }
        _ => ::core::result::Result::Err(::std::string::String::from("unexpected choice arm")),
    }
}

/// Shared-mode runtime bridge for `logos_sdk::provider::SharedHooks<Runtime<M>>`.
#[derive(Debug)]
pub struct Runtime<M>(::core::marker::PhantomData<fn() -> M>);

#[rustfmt::skip]
impl<M: Provider> sdk__::provider::SharedRuntime for Runtime<M> {
    const DECLARES_EVENTS: bool = true;
    const ACCEPTS_ADMISSION_REFERENCE: bool = false;
    const CONFIG_ROOTS: ::core::option::Option<sdk__::provider::ConfigurationRoots> = ::core::option::Option::Some(t__::configuration::ROOTS);
    type Instance = M;

    fn create(mut init: sdk__::provider::ModuleInit) -> ::core::result::Result<M, sdk__::failure::Failure> {
        let raw__ = init.configuration.as_deref().ok_or_else(|| sdk__::failure::Failure::new(sdk__::failure::ErrorCode::InvalidParams, "the module declares a configuration"))?;
        let (cfg__, rev__) = sdk__::provider::check_configuration_input::<t__::configuration::blockchain_config::Root>(raw__, &t__::configuration::ROOTS)?;
        init.configuration_revision = ::core::option::Option::Some(rev__);
        M::init(init, cfg__)
    }

    fn destroy(instance: M) { M::destroy(instance); }

    fn dispatch(instance: &M, bare: &str, params: &[u8]) -> ::core::result::Result<::std::vec::Vec<u8>, sdk__::failure::Failure> {
        match bare {
            "add_placed_key" => {
                let req__ = sdk__::provider::decode_request::<t__::blockchain::AddPlacedKeyRequest>(params, false)?;
                let resp__ = instance.add_placed_key(req__)?;
                sdk__::provider::encode_checked_response::<t__::blockchain::AddPlacedKeyResponse>(&resp__, false)
            }
            "balance" => {
                let req__ = sdk__::provider::decode_request::<t__::blockchain::BalanceRequest>(params, false)?;
                let resp__ = instance.balance(req__)?;
                sdk__::provider::encode_checked_response::<t__::blockchain::BalanceResponse>(&resp__, false)
            }
            "blend_info" => {
                let req__ = sdk__::provider::decode_request::<t__::blockchain::BlendInfoRequest>(params, false)?;
                let resp__ = instance.blend_info(req__)?;
                sdk__::provider::encode_checked_response::<t__::blockchain::BlendInfoResponse>(&resp__, false)
            }
            "blend_join_as_core_node" => {
                let req__ = sdk__::provider::decode_request::<t__::blockchain::BlendJoinAsCoreNodeRequest>(params, false)?;
                let resp__ = instance.blend_join_as_core_node(req__)?;
                sdk__::provider::encode_checked_response::<t__::blockchain::BlendJoinAsCoreNodeResponse>(&resp__, false)
            }
            "blend_requirements" => {
                let req__ = sdk__::provider::decode_request::<t__::blockchain::BlendRequirementsRequest>(params, false)?;
                let resp__ = instance.blend_requirements(req__)?;
                sdk__::provider::encode_checked_response::<t__::blockchain::BlendRequirementsResponse>(&resp__, false)
            }
            "blend_rewards" => {
                let req__ = sdk__::provider::decode_request::<t__::blockchain::BlendRewardsRequest>(params, false)?;
                let resp__ = instance.blend_rewards(req__)?;
                sdk__::provider::encode_checked_response::<t__::blockchain::BlendRewardsResponse>(&resp__, false)
            }
            "blend_status" => {
                let req__ = sdk__::provider::decode_request::<t__::blockchain::BlendStatusRequest>(params, false)?;
                let resp__ = instance.blend_status(req__)?;
                sdk__::provider::encode_checked_response::<t__::blockchain::BlendStatusResponse>(&resp__, false)
            }
            "blend_withdraw" => {
                let req__ = sdk__::provider::decode_request::<t__::blockchain::BlendWithdrawRequest>(params, false)?;
                let resp__ = instance.blend_withdraw(req__)?;
                sdk__::provider::encode_checked_response::<t__::blockchain::BlendWithdrawResponse>(&resp__, false)
            }
            "block" => {
                let req__ = sdk__::provider::decode_request::<t__::blockchain::BlockRequest>(params, false)?;
                let resp__ = instance.block(req__)?;
                sdk__::provider::encode_checked_response::<t__::blockchain::BlockResponse>(&resp__, false)
            }
            "block_events" => {
                let req__ = sdk__::provider::decode_request::<t__::blockchain::BlockEventsRequest>(params, false)?;
                let resp__ = instance.block_events(req__)?;
                sdk__::provider::encode_checked_response::<t__::blockchain::BlockEventsResponse>(&resp__, false)
            }
            "blocks" => {
                let req__ = sdk__::provider::decode_request::<t__::blockchain::BlocksRequest>(params, false)?;
                let resp__ = instance.blocks(req__)?;
                sdk__::provider::encode_checked_response::<t__::blockchain::BlocksResponse>(&resp__, false)
            }
            "channel_deposit" => {
                let req__ = sdk__::provider::decode_request::<t__::blockchain::ChannelDepositRequest>(params, false)?;
                let resp__ = instance.channel_deposit(req__)?;
                sdk__::provider::encode_checked_response::<t__::blockchain::ChannelDepositResponse>(&resp__, false)
            }
            "channel_deposit_with_notes" => {
                let req__ = sdk__::provider::decode_request::<t__::blockchain::ChannelDepositWithNotesRequest>(params, false)?;
                let resp__ = instance.channel_deposit_with_notes(req__)?;
                sdk__::provider::encode_checked_response::<t__::blockchain::ChannelDepositWithNotesResponse>(&resp__, false)
            }
            "channel_state" => {
                let req__ = sdk__::provider::decode_request::<t__::blockchain::ChannelStateRequest>(params, false)?;
                let resp__ = instance.channel_state(req__)?;
                sdk__::provider::encode_checked_response::<t__::blockchain::ChannelStateResponse>(&resp__, false)
            }
            "claimable_vouchers" => {
                let req__ = sdk__::provider::decode_request::<t__::blockchain::ClaimableVouchersRequest>(params, false)?;
                let resp__ = instance.claimable_vouchers(req__)?;
                sdk__::provider::encode_checked_response::<t__::blockchain::ClaimableVouchersResponse>(&resp__, false)
            }
            "collect_metrics" => {
                let req__ = sdk__::provider::decode_request::<t__::lcn::metrics_source::CollectMetricsRequest>(params, false)?;
                let resp__ = instance.collect_metrics(req__)?;
                sdk__::provider::encode_checked_response::<t__::lcn::metrics_source::CollectMetricsResponse>(&resp__, false)
            }
            "collect_open_metrics_text" => {
                let req__ = sdk__::provider::decode_request::<t__::lcn::metrics_source::CollectOpenMetricsTextRequest>(params, false)?;
                let resp__ = instance.collect_open_metrics_text(req__)?;
                sdk__::provider::encode_checked_response::<t__::lcn::metrics_source::CollectOpenMetricsTextResponse>(&resp__, false)
            }
            "cryptarchia_info" => {
                let req__ = sdk__::provider::decode_request::<t__::blockchain::CryptarchiaInfoRequest>(params, false)?;
                let resp__ = instance.cryptarchia_info(req__)?;
                sdk__::provider::encode_checked_response::<t__::blockchain::CryptarchiaInfoResponse>(&resp__, false)
            }
            "deployment_info" => {
                let req__ = sdk__::provider::decode_request::<t__::blockchain::DeploymentInfoRequest>(params, false)?;
                let resp__ = instance.deployment_info(req__)?;
                sdk__::provider::encode_checked_response::<t__::blockchain::DeploymentInfoResponse>(&resp__, false)
            }
            "fork_digest" => {
                let req__ = sdk__::provider::decode_request::<t__::blockchain::ForkDigestRequest>(params, false)?;
                let resp__ = instance.fork_digest(req__)?;
                sdk__::provider::encode_checked_response::<t__::blockchain::ForkDigestResponse>(&resp__, false)
            }
            "generate_key" => {
                let req__ = sdk__::provider::decode_request::<t__::blockchain::GenerateKeyRequest>(params, false)?;
                let resp__ = instance.generate_key(req__)?;
                sdk__::provider::encode_checked_response::<t__::blockchain::GenerateKeyResponse>(&resp__, false)
            }
            "known_addresses" => {
                let req__ = sdk__::provider::decode_request::<t__::blockchain::KnownAddressesRequest>(params, false)?;
                let resp__ = instance.known_addresses(req__)?;
                sdk__::provider::encode_checked_response::<t__::blockchain::KnownAddressesResponse>(&resp__, false)
            }
            "leader_aged_notes" => {
                let req__ = sdk__::provider::decode_request::<t__::blockchain::LeaderAgedNotesRequest>(params, false)?;
                let resp__ = instance.leader_aged_notes(req__)?;
                sdk__::provider::encode_checked_response::<t__::blockchain::LeaderAgedNotesResponse>(&resp__, false)
            }
            "leader_claim" => {
                let req__ = sdk__::provider::decode_request::<t__::blockchain::LeaderClaimRequest>(params, false)?;
                let resp__ = instance.leader_claim(req__)?;
                sdk__::provider::encode_checked_response::<t__::blockchain::LeaderClaimResponse>(&resp__, false)
            }
            "network_info" => {
                let req__ = sdk__::provider::decode_request::<t__::blockchain::NetworkInfoRequest>(params, false)?;
                let resp__ = instance.network_info(req__)?;
                sdk__::provider::encode_checked_response::<t__::blockchain::NetworkInfoResponse>(&resp__, false)
            }
            "node_info" => {
                let req__ = sdk__::provider::decode_request::<t__::blockchain::NodeInfoRequest>(params, false)?;
                let resp__ = instance.node_info(req__)?;
                sdk__::provider::encode_checked_response::<t__::blockchain::NodeInfoResponse>(&resp__, false)
            }
            "open_metrics" => {
                let req__ = sdk__::provider::decode_request::<t__::blockchain::OpenMetricsRequest>(params, false)?;
                let resp__ = instance.open_metrics(req__)?;
                sdk__::provider::encode_checked_response::<t__::blockchain::OpenMetricsResponse>(&resp__, false)
            }
            "participation_data" => {
                let req__ = sdk__::provider::decode_request::<t__::blockchain::ParticipationDataRequest>(params, false)?;
                let resp__ = instance.participation_data(req__)?;
                sdk__::provider::encode_checked_response::<t__::blockchain::ParticipationDataResponse>(&resp__, false)
            }
            "pow_claim" => {
                let req__ = sdk__::provider::decode_request::<t__::blockchain::PowClaimRequest>(params, false)?;
                let resp__ = instance.pow_claim(req__)?;
                sdk__::provider::encode_checked_response::<t__::blockchain::PowClaimResponse>(&resp__, false)
            }
            "pow_claimable_rewards" => {
                let req__ = sdk__::provider::decode_request::<t__::blockchain::PowClaimableRewardsRequest>(params, false)?;
                let resp__ = instance.pow_claimable_rewards(req__)?;
                sdk__::provider::encode_checked_response::<t__::blockchain::PowClaimableRewardsResponse>(&resp__, false)
            }
            "pow_start_mining" => {
                let req__ = sdk__::provider::decode_request::<t__::blockchain::PowStartMiningRequest>(params, false)?;
                let resp__ = instance.pow_start_mining(req__)?;
                sdk__::provider::encode_checked_response::<t__::blockchain::PowStartMiningResponse>(&resp__, false)
            }
            "pow_status" => {
                let req__ = sdk__::provider::decode_request::<t__::blockchain::PowStatusRequest>(params, false)?;
                let resp__ = instance.pow_status(req__)?;
                sdk__::provider::encode_checked_response::<t__::blockchain::PowStatusResponse>(&resp__, false)
            }
            "pow_stop_mining" => {
                let req__ = sdk__::provider::decode_request::<t__::blockchain::PowStopMiningRequest>(params, false)?;
                let resp__ = instance.pow_stop_mining(req__)?;
                sdk__::provider::encode_checked_response::<t__::blockchain::PowStopMiningResponse>(&resp__, false)
            }
            "spend_status" => {
                let req__ = sdk__::provider::decode_request::<t__::blockchain::SpendStatusRequest>(params, false)?;
                let resp__ = instance.spend_status(req__)?;
                sdk__::provider::encode_checked_response::<t__::blockchain::SpendStatusResponse>(&resp__, false)
            }
            "submit_signed_transaction" => {
                let req__ = sdk__::provider::decode_request::<t__::blockchain::SubmitSignedTransactionRequest>(params, false)?;
                let resp__ = instance.submit_signed_transaction(req__)?;
                sdk__::provider::encode_checked_response::<t__::blockchain::SubmitSignedTransactionResponse>(&resp__, false)
            }
            "time_info" => {
                let req__ = sdk__::provider::decode_request::<t__::blockchain::TimeInfoRequest>(params, false)?;
                let resp__ = instance.time_info(req__)?;
                sdk__::provider::encode_checked_response::<t__::blockchain::TimeInfoResponse>(&resp__, false)
            }
            "transaction" => {
                let req__ = sdk__::provider::decode_request::<t__::blockchain::TransactionRequest>(params, false)?;
                let resp__ = instance.transaction(req__)?;
                sdk__::provider::encode_checked_response::<t__::blockchain::TransactionResponse>(&resp__, false)
            }
            "transfer_funds" => {
                let req__ = sdk__::provider::decode_request::<t__::blockchain::TransferFundsRequest>(params, false)?;
                let resp__ = instance.transfer_funds(req__)?;
                sdk__::provider::encode_checked_response::<t__::blockchain::TransferFundsResponse>(&resp__, false)
            }
            "wallet_fund_tx" => {
                let req__ = sdk__::provider::decode_request::<t__::blockchain::WalletFundTxRequest>(params, false)?;
                let resp__ = instance.wallet_fund_tx(req__)?;
                sdk__::provider::encode_checked_response::<t__::blockchain::WalletFundTxResponse>(&resp__, false)
            }
            "wallet_notes" => {
                let req__ = sdk__::provider::decode_request::<t__::blockchain::WalletNotesRequest>(params, false)?;
                let resp__ = instance.wallet_notes(req__)?;
                sdk__::provider::encode_checked_response::<t__::blockchain::WalletNotesResponse>(&resp__, false)
            }
            _ => ::core::result::Result::Err(sdk__::failure::Failure::new(sdk__::failure::ErrorCode::MethodNotFound, ::std::format!("unknown method {bare}"))),
        }
    }

    unsafe fn call(instance: &M, method: usize, response_owner: *mut sdk__::abi::LogosResponseOwner, params: &[*const ::core::ffi::c_void]) -> sdk__::abi::LogosResult {
        match method {
            0 => {
                let out_2__: *mut t__::C::logos_blockchain_Add_placed_key_response_t = unsafe { *params[2].cast::<*mut t__::C::logos_blockchain_Add_placed_key_response_t>() };
                if out_2__.is_null() { return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter"); }
                let req_res__: ::core::result::Result<sdk__::cbor::Value, ::std::string::String> = (|| -> ::core::result::Result<sdk__::cbor::Value, ::std::string::String> {
                    let mut entries__ = sdk__::convert::PartialMap::new(2);
                    let ptr__: *const t__::C::logos_blockchain_Key_type_t = unsafe { *params[0].cast::<*const t__::C::logos_blockchain_Key_type_t>() }; let ptr__ = sdk__::arena::present(ptr__)?; let v__ = unsafe { sdk__::convert::run_in(sdk__::convert::InFrame::new(c_in_logos_blockchain_Key_type_t, ptr__.cast(), 1))? }; entries__.entry("key_type", v__);
                    let val__: t__::C::logos_blockchain_Key_title_t = unsafe { *params[1].cast::<t__::C::logos_blockchain_Key_title_t>() }; entries__.entry("title", unsafe { sdk__::arena::in_text(val__)? });
                    ::core::result::Result::Ok(entries__.finish())
                })();
                let mut req_val__ = match req_res__ {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(e__) => return sdk__::diag::fail(sdk__::failure::ErrorCode::InvalidParams, &e__),
                };
                let req__ = match sdk__::provider::validate_request_value::<t__::blockchain::AddPlacedKeyRequest>(&mut req_val__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let resp__ = match instance.add_placed_key(req__) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut resp_val__ = match sdk__::provider::response_to_checked_value::<t__::blockchain::AddPlacedKeyResponse>(&resp__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut arena__ = sdk__::arena::CallArena::new();
                let mut loc_2__: t__::C::logos_blockchain_Add_placed_key_response_t = unsafe { ::core::mem::zeroed() };
                let out_res__: ::core::result::Result<(), ::std::string::String> = (|a__: &mut sdk__::arena::CallArena| -> ::core::result::Result<(), ::std::string::String> {
                    unsafe { sdk__::convert::run_out(a__, sdk__::convert::OutFrame::new(c_out_logos_blockchain_Add_placed_key_response_t, &resp_val__, (&raw mut loc_2__).cast(), 0)) }
                })(&mut arena__);
                if false { sdk__::wipe::Wipe::wipe(&mut resp_val__); }
                if let ::core::result::Result::Err(e__) = out_res__ {
                    return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, &e__);
                }
                unsafe { *out_2__ = loc_2__; }
                unsafe { *response_owner = arena__.into_owner(); }
                sdk__::diag::ok_result()
            }
            1 => {
                let out_3__: *mut t__::C::logos_blockchain_Balance_response_t = unsafe { *params[3].cast::<*mut t__::C::logos_blockchain_Balance_response_t>() };
                if out_3__.is_null() { return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter"); }
                let req_res__: ::core::result::Result<sdk__::cbor::Value, ::std::string::String> = (|| -> ::core::result::Result<sdk__::cbor::Value, ::std::string::String> {
                    let mut entries__ = sdk__::convert::PartialMap::new(2);
                    let ptr__: *const t__::C::logos_blockchain_Key_t = unsafe { *params[0].cast::<*const t__::C::logos_blockchain_Key_t>() }; let ptr__ = sdk__::arena::present(ptr__)?; let v__ = unsafe { sdk__::convert::run_in(sdk__::convert::InFrame::new(c_in_logos_blockchain_Key_t, ptr__.cast(), 1))? }; entries__.entry("address", v__);
                    let pres__ = unsafe { *params[1].cast::<bool>() }; if pres__ { let ptr__: *const t__::C::logos_blockchain_Header_id_t = unsafe { *params[2].cast::<*const t__::C::logos_blockchain_Header_id_t>() }; let ptr__ = sdk__::arena::present(ptr__)?; let v__ = unsafe { sdk__::convert::run_in(sdk__::convert::InFrame::new(c_in_logos_blockchain_Header_id_t, ptr__.cast(), 1))? }; entries__.entry("tip", v__); }
                    ::core::result::Result::Ok(entries__.finish())
                })();
                let mut req_val__ = match req_res__ {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(e__) => return sdk__::diag::fail(sdk__::failure::ErrorCode::InvalidParams, &e__),
                };
                let req__ = match sdk__::provider::validate_request_value::<t__::blockchain::BalanceRequest>(&mut req_val__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let resp__ = match instance.balance(req__) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut resp_val__ = match sdk__::provider::response_to_checked_value::<t__::blockchain::BalanceResponse>(&resp__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut arena__ = sdk__::arena::CallArena::new();
                let mut loc_3__: t__::C::logos_blockchain_Balance_response_t = unsafe { ::core::mem::zeroed() };
                let out_res__: ::core::result::Result<(), ::std::string::String> = (|a__: &mut sdk__::arena::CallArena| -> ::core::result::Result<(), ::std::string::String> {
                    unsafe { sdk__::convert::run_out(a__, sdk__::convert::OutFrame::new(c_out_logos_blockchain_Balance_response_t, &resp_val__, (&raw mut loc_3__).cast(), 0)) }
                })(&mut arena__);
                if false { sdk__::wipe::Wipe::wipe(&mut resp_val__); }
                if let ::core::result::Result::Err(e__) = out_res__ {
                    return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, &e__);
                }
                unsafe { *out_3__ = loc_3__; }
                unsafe { *response_owner = arena__.into_owner(); }
                sdk__::diag::ok_result()
            }
            2 => {
                let out_0__: *mut t__::C::logos_blockchain_Blend_info_response_t = unsafe { *params[0].cast::<*mut t__::C::logos_blockchain_Blend_info_response_t>() };
                if out_0__.is_null() { return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter"); }
                let req_res__: ::core::result::Result<sdk__::cbor::Value, ::std::string::String> = (|| -> ::core::result::Result<sdk__::cbor::Value, ::std::string::String> {
                    ::core::result::Result::Ok(sdk__::cbor::Value::Map(::std::vec::Vec::new()))
                })();
                let mut req_val__ = match req_res__ {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(e__) => return sdk__::diag::fail(sdk__::failure::ErrorCode::InvalidParams, &e__),
                };
                let req__ = match sdk__::provider::validate_request_value::<t__::blockchain::BlendInfoRequest>(&mut req_val__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let resp__ = match instance.blend_info(req__) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut resp_val__ = match sdk__::provider::response_to_checked_value::<t__::blockchain::BlendInfoResponse>(&resp__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut arena__ = sdk__::arena::CallArena::new();
                let mut loc_0__: t__::C::logos_blockchain_Blend_info_response_t = unsafe { ::core::mem::zeroed() };
                let out_res__: ::core::result::Result<(), ::std::string::String> = (|a__: &mut sdk__::arena::CallArena| -> ::core::result::Result<(), ::std::string::String> {
                    unsafe { sdk__::convert::run_out(a__, sdk__::convert::OutFrame::new(c_out_logos_blockchain_Blend_info_response_t, &resp_val__, (&raw mut loc_0__).cast(), 0)) }
                })(&mut arena__);
                if false { sdk__::wipe::Wipe::wipe(&mut resp_val__); }
                if let ::core::result::Result::Err(e__) = out_res__ {
                    return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, &e__);
                }
                unsafe { *out_0__ = loc_0__; }
                unsafe { *response_owner = arena__.into_owner(); }
                sdk__::diag::ok_result()
            }
            3 => {
                let out_4__: *mut t__::C::logos_blockchain_Blend_join_as_core_node_response_t = unsafe { *params[4].cast::<*mut t__::C::logos_blockchain_Blend_join_as_core_node_response_t>() };
                if out_4__.is_null() { return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter"); }
                let req_res__: ::core::result::Result<sdk__::cbor::Value, ::std::string::String> = (|| -> ::core::result::Result<sdk__::cbor::Value, ::std::string::String> {
                    let mut entries__ = sdk__::convert::PartialMap::new(3);
                    let val__: t__::C::logos_tstr_size_1_512_t = unsafe { *params[0].cast::<t__::C::logos_tstr_size_1_512_t>() }; entries__.entry("locator", unsafe { sdk__::arena::in_text(val__)? });
                    let ptr__: *const t__::C::logos_blockchain_Request_id_t = unsafe { *params[1].cast::<*const t__::C::logos_blockchain_Request_id_t>() }; let ptr__ = sdk__::arena::present(ptr__)?; let v__ = unsafe { sdk__::convert::run_in(sdk__::convert::InFrame::new(c_in_logos_blockchain_Request_id_t, ptr__.cast(), 1))? }; entries__.entry("request_id", v__);
                    let pres__ = unsafe { *params[2].cast::<bool>() }; if pres__ { let ptr__: *const t__::C::logos_blockchain_Note_id_t = unsafe { *params[3].cast::<*const t__::C::logos_blockchain_Note_id_t>() }; let ptr__ = sdk__::arena::present(ptr__)?; let v__ = unsafe { sdk__::convert::run_in(sdk__::convert::InFrame::new(c_in_logos_blockchain_Note_id_t, ptr__.cast(), 1))? }; entries__.entry("service_note_id", v__); }
                    ::core::result::Result::Ok(entries__.finish())
                })();
                let mut req_val__ = match req_res__ {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(e__) => return sdk__::diag::fail(sdk__::failure::ErrorCode::InvalidParams, &e__),
                };
                let req__ = match sdk__::provider::validate_request_value::<t__::blockchain::BlendJoinAsCoreNodeRequest>(&mut req_val__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let resp__ = match instance.blend_join_as_core_node(req__) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut resp_val__ = match sdk__::provider::response_to_checked_value::<t__::blockchain::BlendJoinAsCoreNodeResponse>(&resp__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut arena__ = sdk__::arena::CallArena::new();
                let mut loc_4__: t__::C::logos_blockchain_Blend_join_as_core_node_response_t = unsafe { ::core::mem::zeroed() };
                let out_res__: ::core::result::Result<(), ::std::string::String> = (|a__: &mut sdk__::arena::CallArena| -> ::core::result::Result<(), ::std::string::String> {
                    unsafe { sdk__::convert::run_out(a__, sdk__::convert::OutFrame::new(c_out_logos_blockchain_Blend_join_as_core_node_response_t, &resp_val__, (&raw mut loc_4__).cast(), 0)) }
                })(&mut arena__);
                if false { sdk__::wipe::Wipe::wipe(&mut resp_val__); }
                if let ::core::result::Result::Err(e__) = out_res__ {
                    return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, &e__);
                }
                unsafe { *out_4__ = loc_4__; }
                unsafe { *response_owner = arena__.into_owner(); }
                sdk__::diag::ok_result()
            }
            4 => {
                let out_0__: *mut t__::C::logos_blockchain_Blend_requirements_response_t = unsafe { *params[0].cast::<*mut t__::C::logos_blockchain_Blend_requirements_response_t>() };
                if out_0__.is_null() { return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter"); }
                let req_res__: ::core::result::Result<sdk__::cbor::Value, ::std::string::String> = (|| -> ::core::result::Result<sdk__::cbor::Value, ::std::string::String> {
                    ::core::result::Result::Ok(sdk__::cbor::Value::Map(::std::vec::Vec::new()))
                })();
                let mut req_val__ = match req_res__ {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(e__) => return sdk__::diag::fail(sdk__::failure::ErrorCode::InvalidParams, &e__),
                };
                let req__ = match sdk__::provider::validate_request_value::<t__::blockchain::BlendRequirementsRequest>(&mut req_val__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let resp__ = match instance.blend_requirements(req__) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut resp_val__ = match sdk__::provider::response_to_checked_value::<t__::blockchain::BlendRequirementsResponse>(&resp__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut arena__ = sdk__::arena::CallArena::new();
                let mut loc_0__: t__::C::logos_blockchain_Blend_requirements_response_t = unsafe { ::core::mem::zeroed() };
                let out_res__: ::core::result::Result<(), ::std::string::String> = (|a__: &mut sdk__::arena::CallArena| -> ::core::result::Result<(), ::std::string::String> {
                    unsafe { sdk__::convert::run_out(a__, sdk__::convert::OutFrame::new(c_out_logos_blockchain_Blend_requirements_response_t, &resp_val__, (&raw mut loc_0__).cast(), 0)) }
                })(&mut arena__);
                if false { sdk__::wipe::Wipe::wipe(&mut resp_val__); }
                if let ::core::result::Result::Err(e__) = out_res__ {
                    return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, &e__);
                }
                unsafe { *out_0__ = loc_0__; }
                unsafe { *response_owner = arena__.into_owner(); }
                sdk__::diag::ok_result()
            }
            5 => {
                let out_0__: *mut t__::C::logos_blockchain_Blend_rewards_response_t = unsafe { *params[0].cast::<*mut t__::C::logos_blockchain_Blend_rewards_response_t>() };
                if out_0__.is_null() { return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter"); }
                let req_res__: ::core::result::Result<sdk__::cbor::Value, ::std::string::String> = (|| -> ::core::result::Result<sdk__::cbor::Value, ::std::string::String> {
                    ::core::result::Result::Ok(sdk__::cbor::Value::Map(::std::vec::Vec::new()))
                })();
                let mut req_val__ = match req_res__ {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(e__) => return sdk__::diag::fail(sdk__::failure::ErrorCode::InvalidParams, &e__),
                };
                let req__ = match sdk__::provider::validate_request_value::<t__::blockchain::BlendRewardsRequest>(&mut req_val__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let resp__ = match instance.blend_rewards(req__) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut resp_val__ = match sdk__::provider::response_to_checked_value::<t__::blockchain::BlendRewardsResponse>(&resp__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut arena__ = sdk__::arena::CallArena::new();
                let mut loc_0__: t__::C::logos_blockchain_Blend_rewards_response_t = unsafe { ::core::mem::zeroed() };
                let out_res__: ::core::result::Result<(), ::std::string::String> = (|a__: &mut sdk__::arena::CallArena| -> ::core::result::Result<(), ::std::string::String> {
                    unsafe { sdk__::convert::run_out(a__, sdk__::convert::OutFrame::new(c_out_logos_blockchain_Blend_rewards_response_t, &resp_val__, (&raw mut loc_0__).cast(), 0)) }
                })(&mut arena__);
                if false { sdk__::wipe::Wipe::wipe(&mut resp_val__); }
                if let ::core::result::Result::Err(e__) = out_res__ {
                    return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, &e__);
                }
                unsafe { *out_0__ = loc_0__; }
                unsafe { *response_owner = arena__.into_owner(); }
                sdk__::diag::ok_result()
            }
            6 => {
                let out_0__: *mut t__::C::logos_blockchain_Blend_status_response_t = unsafe { *params[0].cast::<*mut t__::C::logos_blockchain_Blend_status_response_t>() };
                if out_0__.is_null() { return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter"); }
                let req_res__: ::core::result::Result<sdk__::cbor::Value, ::std::string::String> = (|| -> ::core::result::Result<sdk__::cbor::Value, ::std::string::String> {
                    ::core::result::Result::Ok(sdk__::cbor::Value::Map(::std::vec::Vec::new()))
                })();
                let mut req_val__ = match req_res__ {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(e__) => return sdk__::diag::fail(sdk__::failure::ErrorCode::InvalidParams, &e__),
                };
                let req__ = match sdk__::provider::validate_request_value::<t__::blockchain::BlendStatusRequest>(&mut req_val__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let resp__ = match instance.blend_status(req__) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut resp_val__ = match sdk__::provider::response_to_checked_value::<t__::blockchain::BlendStatusResponse>(&resp__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut arena__ = sdk__::arena::CallArena::new();
                let mut loc_0__: t__::C::logos_blockchain_Blend_status_response_t = unsafe { ::core::mem::zeroed() };
                let out_res__: ::core::result::Result<(), ::std::string::String> = (|a__: &mut sdk__::arena::CallArena| -> ::core::result::Result<(), ::std::string::String> {
                    unsafe { sdk__::convert::run_out(a__, sdk__::convert::OutFrame::new(c_out_logos_blockchain_Blend_status_response_t, &resp_val__, (&raw mut loc_0__).cast(), 0)) }
                })(&mut arena__);
                if false { sdk__::wipe::Wipe::wipe(&mut resp_val__); }
                if let ::core::result::Result::Err(e__) = out_res__ {
                    return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, &e__);
                }
                unsafe { *out_0__ = loc_0__; }
                unsafe { *response_owner = arena__.into_owner(); }
                sdk__::diag::ok_result()
            }
            7 => {
                let out_1__: *mut t__::C::logos_blockchain_Blend_withdraw_response_t = unsafe { *params[1].cast::<*mut t__::C::logos_blockchain_Blend_withdraw_response_t>() };
                if out_1__.is_null() { return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter"); }
                let req_res__: ::core::result::Result<sdk__::cbor::Value, ::std::string::String> = (|| -> ::core::result::Result<sdk__::cbor::Value, ::std::string::String> {
                    let mut entries__ = sdk__::convert::PartialMap::new(1);
                    let ptr__: *const t__::C::logos_blockchain_Request_id_t = unsafe { *params[0].cast::<*const t__::C::logos_blockchain_Request_id_t>() }; let ptr__ = sdk__::arena::present(ptr__)?; let v__ = unsafe { sdk__::convert::run_in(sdk__::convert::InFrame::new(c_in_logos_blockchain_Request_id_t, ptr__.cast(), 1))? }; entries__.entry("request_id", v__);
                    ::core::result::Result::Ok(entries__.finish())
                })();
                let mut req_val__ = match req_res__ {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(e__) => return sdk__::diag::fail(sdk__::failure::ErrorCode::InvalidParams, &e__),
                };
                let req__ = match sdk__::provider::validate_request_value::<t__::blockchain::BlendWithdrawRequest>(&mut req_val__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let resp__ = match instance.blend_withdraw(req__) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut resp_val__ = match sdk__::provider::response_to_checked_value::<t__::blockchain::BlendWithdrawResponse>(&resp__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut arena__ = sdk__::arena::CallArena::new();
                let mut loc_1__: t__::C::logos_blockchain_Blend_withdraw_response_t = unsafe { ::core::mem::zeroed() };
                let out_res__: ::core::result::Result<(), ::std::string::String> = (|a__: &mut sdk__::arena::CallArena| -> ::core::result::Result<(), ::std::string::String> {
                    unsafe { sdk__::convert::run_out(a__, sdk__::convert::OutFrame::new(c_out_logos_blockchain_Blend_withdraw_response_t, &resp_val__, (&raw mut loc_1__).cast(), 0)) }
                })(&mut arena__);
                if false { sdk__::wipe::Wipe::wipe(&mut resp_val__); }
                if let ::core::result::Result::Err(e__) = out_res__ {
                    return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, &e__);
                }
                unsafe { *out_1__ = loc_1__; }
                unsafe { *response_owner = arena__.into_owner(); }
                sdk__::diag::ok_result()
            }
            8 => {
                let out_1__: *mut t__::C::logos_blockchain_Block_response_t = unsafe { *params[1].cast::<*mut t__::C::logos_blockchain_Block_response_t>() };
                if out_1__.is_null() { return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter"); }
                let req_res__: ::core::result::Result<sdk__::cbor::Value, ::std::string::String> = (|| -> ::core::result::Result<sdk__::cbor::Value, ::std::string::String> {
                    let mut entries__ = sdk__::convert::PartialMap::new(1);
                    let ptr__: *const t__::C::logos_blockchain_Header_id_t = unsafe { *params[0].cast::<*const t__::C::logos_blockchain_Header_id_t>() }; let ptr__ = sdk__::arena::present(ptr__)?; let v__ = unsafe { sdk__::convert::run_in(sdk__::convert::InFrame::new(c_in_logos_blockchain_Header_id_t, ptr__.cast(), 1))? }; entries__.entry("header_id", v__);
                    ::core::result::Result::Ok(entries__.finish())
                })();
                let mut req_val__ = match req_res__ {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(e__) => return sdk__::diag::fail(sdk__::failure::ErrorCode::InvalidParams, &e__),
                };
                let req__ = match sdk__::provider::validate_request_value::<t__::blockchain::BlockRequest>(&mut req_val__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let resp__ = match instance.block(req__) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut resp_val__ = match sdk__::provider::response_to_checked_value::<t__::blockchain::BlockResponse>(&resp__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut arena__ = sdk__::arena::CallArena::new();
                let mut loc_1__: t__::C::logos_blockchain_Block_response_t = unsafe { ::core::mem::zeroed() };
                let out_res__: ::core::result::Result<(), ::std::string::String> = (|a__: &mut sdk__::arena::CallArena| -> ::core::result::Result<(), ::std::string::String> {
                    unsafe { sdk__::convert::run_out(a__, sdk__::convert::OutFrame::new(c_out_logos_blockchain_Block_response_t, &resp_val__, (&raw mut loc_1__).cast(), 0)) }
                })(&mut arena__);
                if false { sdk__::wipe::Wipe::wipe(&mut resp_val__); }
                if let ::core::result::Result::Err(e__) = out_res__ {
                    return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, &e__);
                }
                unsafe { *out_1__ = loc_1__; }
                unsafe { *response_owner = arena__.into_owner(); }
                sdk__::diag::ok_result()
            }
            9 => {
                let out_1__: *mut t__::C::logos_blockchain_Block_events_response_t = unsafe { *params[1].cast::<*mut t__::C::logos_blockchain_Block_events_response_t>() };
                if out_1__.is_null() { return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter"); }
                let req_res__: ::core::result::Result<sdk__::cbor::Value, ::std::string::String> = (|| -> ::core::result::Result<sdk__::cbor::Value, ::std::string::String> {
                    let mut entries__ = sdk__::convert::PartialMap::new(1);
                    let ptr__: *const t__::C::logos_blockchain_Header_id_t = unsafe { *params[0].cast::<*const t__::C::logos_blockchain_Header_id_t>() }; let ptr__ = sdk__::arena::present(ptr__)?; let v__ = unsafe { sdk__::convert::run_in(sdk__::convert::InFrame::new(c_in_logos_blockchain_Header_id_t, ptr__.cast(), 1))? }; entries__.entry("header_id", v__);
                    ::core::result::Result::Ok(entries__.finish())
                })();
                let mut req_val__ = match req_res__ {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(e__) => return sdk__::diag::fail(sdk__::failure::ErrorCode::InvalidParams, &e__),
                };
                let req__ = match sdk__::provider::validate_request_value::<t__::blockchain::BlockEventsRequest>(&mut req_val__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let resp__ = match instance.block_events(req__) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut resp_val__ = match sdk__::provider::response_to_checked_value::<t__::blockchain::BlockEventsResponse>(&resp__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut arena__ = sdk__::arena::CallArena::new();
                let mut loc_1__: t__::C::logos_blockchain_Block_events_response_t = unsafe { ::core::mem::zeroed() };
                let out_res__: ::core::result::Result<(), ::std::string::String> = (|a__: &mut sdk__::arena::CallArena| -> ::core::result::Result<(), ::std::string::String> {
                    unsafe { sdk__::convert::run_out(a__, sdk__::convert::OutFrame::new(c_out_logos_blockchain_Block_events_response_t, &resp_val__, (&raw mut loc_1__).cast(), 0)) }
                })(&mut arena__);
                if false { sdk__::wipe::Wipe::wipe(&mut resp_val__); }
                if let ::core::result::Result::Err(e__) = out_res__ {
                    return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, &e__);
                }
                unsafe { *out_1__ = loc_1__; }
                unsafe { *response_owner = arena__.into_owner(); }
                sdk__::diag::ok_result()
            }
            10 => {
                let out_2__: *mut t__::C::logos_blockchain_Blocks_response_t = unsafe { *params[2].cast::<*mut t__::C::logos_blockchain_Blocks_response_t>() };
                if out_2__.is_null() { return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter"); }
                let req_res__: ::core::result::Result<sdk__::cbor::Value, ::std::string::String> = (|| -> ::core::result::Result<sdk__::cbor::Value, ::std::string::String> {
                    let mut entries__ = sdk__::convert::PartialMap::new(2);
                    let val__: u64 = unsafe { *params[0].cast::<u64>() }; entries__.entry("from_slot", sdk__::cbor::Value::Uint(val__));
                    let val__: u64 = unsafe { *params[1].cast::<u64>() }; entries__.entry("to_slot", sdk__::cbor::Value::Uint(val__));
                    ::core::result::Result::Ok(entries__.finish())
                })();
                let mut req_val__ = match req_res__ {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(e__) => return sdk__::diag::fail(sdk__::failure::ErrorCode::InvalidParams, &e__),
                };
                let req__ = match sdk__::provider::validate_request_value::<t__::blockchain::BlocksRequest>(&mut req_val__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let resp__ = match instance.blocks(req__) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut resp_val__ = match sdk__::provider::response_to_checked_value::<t__::blockchain::BlocksResponse>(&resp__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut arena__ = sdk__::arena::CallArena::new();
                let mut loc_2__: t__::C::logos_blockchain_Blocks_response_t = unsafe { ::core::mem::zeroed() };
                let out_res__: ::core::result::Result<(), ::std::string::String> = (|a__: &mut sdk__::arena::CallArena| -> ::core::result::Result<(), ::std::string::String> {
                    unsafe { sdk__::convert::run_out(a__, sdk__::convert::OutFrame::new(c_out_logos_blockchain_Blocks_response_t, &resp_val__, (&raw mut loc_2__).cast(), 0)) }
                })(&mut arena__);
                if false { sdk__::wipe::Wipe::wipe(&mut resp_val__); }
                if let ::core::result::Result::Err(e__) = out_res__ {
                    return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, &e__);
                }
                unsafe { *out_2__ = loc_2__; }
                unsafe { *response_owner = arena__.into_owner(); }
                sdk__::diag::ok_result()
            }
            11 => {
                let out_8__: *mut t__::C::logos_blockchain_Channel_deposit_response_t = unsafe { *params[8].cast::<*mut t__::C::logos_blockchain_Channel_deposit_response_t>() };
                if out_8__.is_null() { return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter"); }
                let req_res__: ::core::result::Result<sdk__::cbor::Value, ::std::string::String> = (|| -> ::core::result::Result<sdk__::cbor::Value, ::std::string::String> {
                    let mut entries__ = sdk__::convert::PartialMap::new(6);
                    let val__: u64 = unsafe { *params[0].cast::<u64>() }; entries__.entry("amount", sdk__::cbor::Value::Uint(val__));
                    let ptr__: *const t__::C::logos_blockchain_Hash_t = unsafe { *params[1].cast::<*const t__::C::logos_blockchain_Hash_t>() }; let ptr__ = sdk__::arena::present(ptr__)?; let v__ = unsafe { sdk__::convert::run_in(sdk__::convert::InFrame::new(c_in_logos_blockchain_Hash_t, ptr__.cast(), 1))? }; entries__.entry("channel_id", v__);
                    let ptr__: *const t__::C::logos_blockchain_Key_t = unsafe { *params[2].cast::<*const t__::C::logos_blockchain_Key_t>() }; let ptr__ = sdk__::arena::present(ptr__)?; let v__ = unsafe { sdk__::convert::run_in(sdk__::convert::InFrame::new(c_in_logos_blockchain_Key_t, ptr__.cast(), 1))? }; entries__.entry("funding_public_key", v__);
                    let bp__: t__::C::logos_bstr_size_0_1024_t = unsafe { *params[3].cast::<t__::C::logos_bstr_size_0_1024_t>() }; let bl__: usize = unsafe { *params[4].cast::<usize>() }; entries__.entry("metadata", unsafe { sdk__::arena::in_bytes(bp__, bl__)? });
                    let ptr__: *const t__::C::logos_blockchain_Request_id_t = unsafe { *params[5].cast::<*const t__::C::logos_blockchain_Request_id_t>() }; let ptr__ = sdk__::arena::present(ptr__)?; let v__ = unsafe { sdk__::convert::run_in(sdk__::convert::InFrame::new(c_in_logos_blockchain_Request_id_t, ptr__.cast(), 1))? }; entries__.entry("request_id", v__);
                    let pres__ = unsafe { *params[6].cast::<bool>() }; if pres__ { let ptr__: *const t__::C::logos_blockchain_Header_id_t = unsafe { *params[7].cast::<*const t__::C::logos_blockchain_Header_id_t>() }; let ptr__ = sdk__::arena::present(ptr__)?; let v__ = unsafe { sdk__::convert::run_in(sdk__::convert::InFrame::new(c_in_logos_blockchain_Header_id_t, ptr__.cast(), 1))? }; entries__.entry("tip", v__); }
                    ::core::result::Result::Ok(entries__.finish())
                })();
                let mut req_val__ = match req_res__ {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(e__) => return sdk__::diag::fail(sdk__::failure::ErrorCode::InvalidParams, &e__),
                };
                let req__ = match sdk__::provider::validate_request_value::<t__::blockchain::ChannelDepositRequest>(&mut req_val__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let resp__ = match instance.channel_deposit(req__) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut resp_val__ = match sdk__::provider::response_to_checked_value::<t__::blockchain::ChannelDepositResponse>(&resp__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut arena__ = sdk__::arena::CallArena::new();
                let mut loc_8__: t__::C::logos_blockchain_Channel_deposit_response_t = unsafe { ::core::mem::zeroed() };
                let out_res__: ::core::result::Result<(), ::std::string::String> = (|a__: &mut sdk__::arena::CallArena| -> ::core::result::Result<(), ::std::string::String> {
                    unsafe { sdk__::convert::run_out(a__, sdk__::convert::OutFrame::new(c_out_logos_blockchain_Channel_deposit_response_t, &resp_val__, (&raw mut loc_8__).cast(), 0)) }
                })(&mut arena__);
                if false { sdk__::wipe::Wipe::wipe(&mut resp_val__); }
                if let ::core::result::Result::Err(e__) = out_res__ {
                    return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, &e__);
                }
                unsafe { *out_8__ = loc_8__; }
                unsafe { *response_owner = arena__.into_owner(); }
                sdk__::diag::ok_result()
            }
            12 => {
                let out_12__: *mut t__::C::logos_blockchain_Channel_deposit_with_notes_response_t = unsafe { *params[12].cast::<*mut t__::C::logos_blockchain_Channel_deposit_with_notes_response_t>() };
                if out_12__.is_null() { return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter"); }
                let req_res__: ::core::result::Result<sdk__::cbor::Value, ::std::string::String> = (|| -> ::core::result::Result<sdk__::cbor::Value, ::std::string::String> {
                    let mut entries__ = sdk__::convert::PartialMap::new(8);
                    let ptr__: *const t__::C::logos_blockchain_Key_t = unsafe { *params[0].cast::<*const t__::C::logos_blockchain_Key_t>() }; let ptr__ = sdk__::arena::present(ptr__)?; let v__ = unsafe { sdk__::convert::run_in(sdk__::convert::InFrame::new(c_in_logos_blockchain_Key_t, ptr__.cast(), 1))? }; entries__.entry("change_public_key", v__);
                    let ptr__: *const t__::C::logos_blockchain_Hash_t = unsafe { *params[1].cast::<*const t__::C::logos_blockchain_Hash_t>() }; let ptr__ = sdk__::arena::present(ptr__)?; let v__ = unsafe { sdk__::convert::run_in(sdk__::convert::InFrame::new(c_in_logos_blockchain_Hash_t, ptr__.cast(), 1))? }; entries__.entry("channel_id", v__);
                    let lp__: *const t__::C::logos_blockchain_Key_t = unsafe { *params[2].cast::<*const t__::C::logos_blockchain_Key_t>() }; let lc__: usize = unsafe { *params[3].cast::<usize>() }; let n__ = sdk__::arena::counted(lp__, lc__)?; let mut xs__ = sdk__::convert::PartialArray::new(n__); for i__ in 0..n__ { let v__ = unsafe { sdk__::convert::run_in(sdk__::convert::InFrame::new(c_in_logos_blockchain_Key_t, lp__.add(i__).cast(), 2))? }; xs__.push(v__); } entries__.entry("funding_public_keys", xs__.finish());
                    let lp__: *const t__::C::logos_blockchain_Note_id_t = unsafe { *params[4].cast::<*const t__::C::logos_blockchain_Note_id_t>() }; let lc__: usize = unsafe { *params[5].cast::<usize>() }; let n__ = sdk__::arena::counted(lp__, lc__)?; let mut xs__ = sdk__::convert::PartialArray::new(n__); for i__ in 0..n__ { let v__ = unsafe { sdk__::convert::run_in(sdk__::convert::InFrame::new(c_in_logos_blockchain_Note_id_t, lp__.add(i__).cast(), 2))? }; xs__.push(v__); } entries__.entry("input_note_ids", xs__.finish());
                    let val__: u64 = unsafe { *params[6].cast::<u64>() }; entries__.entry("max_tx_fee", sdk__::cbor::Value::Uint(val__));
                    let bp__: t__::C::logos_bstr_size_0_1024_t = unsafe { *params[7].cast::<t__::C::logos_bstr_size_0_1024_t>() }; let bl__: usize = unsafe { *params[8].cast::<usize>() }; entries__.entry("metadata", unsafe { sdk__::arena::in_bytes(bp__, bl__)? });
                    let ptr__: *const t__::C::logos_blockchain_Request_id_t = unsafe { *params[9].cast::<*const t__::C::logos_blockchain_Request_id_t>() }; let ptr__ = sdk__::arena::present(ptr__)?; let v__ = unsafe { sdk__::convert::run_in(sdk__::convert::InFrame::new(c_in_logos_blockchain_Request_id_t, ptr__.cast(), 1))? }; entries__.entry("request_id", v__);
                    let pres__ = unsafe { *params[10].cast::<bool>() }; if pres__ { let ptr__: *const t__::C::logos_blockchain_Header_id_t = unsafe { *params[11].cast::<*const t__::C::logos_blockchain_Header_id_t>() }; let ptr__ = sdk__::arena::present(ptr__)?; let v__ = unsafe { sdk__::convert::run_in(sdk__::convert::InFrame::new(c_in_logos_blockchain_Header_id_t, ptr__.cast(), 1))? }; entries__.entry("tip", v__); }
                    ::core::result::Result::Ok(entries__.finish())
                })();
                let mut req_val__ = match req_res__ {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(e__) => return sdk__::diag::fail(sdk__::failure::ErrorCode::InvalidParams, &e__),
                };
                let req__ = match sdk__::provider::validate_request_value::<t__::blockchain::ChannelDepositWithNotesRequest>(&mut req_val__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let resp__ = match instance.channel_deposit_with_notes(req__) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut resp_val__ = match sdk__::provider::response_to_checked_value::<t__::blockchain::ChannelDepositWithNotesResponse>(&resp__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut arena__ = sdk__::arena::CallArena::new();
                let mut loc_12__: t__::C::logos_blockchain_Channel_deposit_with_notes_response_t = unsafe { ::core::mem::zeroed() };
                let out_res__: ::core::result::Result<(), ::std::string::String> = (|a__: &mut sdk__::arena::CallArena| -> ::core::result::Result<(), ::std::string::String> {
                    unsafe { sdk__::convert::run_out(a__, sdk__::convert::OutFrame::new(c_out_logos_blockchain_Channel_deposit_with_notes_response_t, &resp_val__, (&raw mut loc_12__).cast(), 0)) }
                })(&mut arena__);
                if false { sdk__::wipe::Wipe::wipe(&mut resp_val__); }
                if let ::core::result::Result::Err(e__) = out_res__ {
                    return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, &e__);
                }
                unsafe { *out_12__ = loc_12__; }
                unsafe { *response_owner = arena__.into_owner(); }
                sdk__::diag::ok_result()
            }
            13 => {
                let out_1__: *mut t__::C::logos_blockchain_Channel_state_response_t = unsafe { *params[1].cast::<*mut t__::C::logos_blockchain_Channel_state_response_t>() };
                if out_1__.is_null() { return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter"); }
                let req_res__: ::core::result::Result<sdk__::cbor::Value, ::std::string::String> = (|| -> ::core::result::Result<sdk__::cbor::Value, ::std::string::String> {
                    let mut entries__ = sdk__::convert::PartialMap::new(1);
                    let ptr__: *const t__::C::logos_blockchain_Hash_t = unsafe { *params[0].cast::<*const t__::C::logos_blockchain_Hash_t>() }; let ptr__ = sdk__::arena::present(ptr__)?; let v__ = unsafe { sdk__::convert::run_in(sdk__::convert::InFrame::new(c_in_logos_blockchain_Hash_t, ptr__.cast(), 1))? }; entries__.entry("channel_id", v__);
                    ::core::result::Result::Ok(entries__.finish())
                })();
                let mut req_val__ = match req_res__ {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(e__) => return sdk__::diag::fail(sdk__::failure::ErrorCode::InvalidParams, &e__),
                };
                let req__ = match sdk__::provider::validate_request_value::<t__::blockchain::ChannelStateRequest>(&mut req_val__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let resp__ = match instance.channel_state(req__) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut resp_val__ = match sdk__::provider::response_to_checked_value::<t__::blockchain::ChannelStateResponse>(&resp__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut arena__ = sdk__::arena::CallArena::new();
                let mut loc_1__: t__::C::logos_blockchain_Channel_state_response_t = unsafe { ::core::mem::zeroed() };
                let out_res__: ::core::result::Result<(), ::std::string::String> = (|a__: &mut sdk__::arena::CallArena| -> ::core::result::Result<(), ::std::string::String> {
                    unsafe { sdk__::convert::run_out(a__, sdk__::convert::OutFrame::new(c_out_logos_blockchain_Channel_state_response_t, &resp_val__, (&raw mut loc_1__).cast(), 0)) }
                })(&mut arena__);
                if false { sdk__::wipe::Wipe::wipe(&mut resp_val__); }
                if let ::core::result::Result::Err(e__) = out_res__ {
                    return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, &e__);
                }
                unsafe { *out_1__ = loc_1__; }
                unsafe { *response_owner = arena__.into_owner(); }
                sdk__::diag::ok_result()
            }
            14 => {
                let out_2__: *mut t__::C::logos_blockchain_Claimable_vouchers_response_t = unsafe { *params[2].cast::<*mut t__::C::logos_blockchain_Claimable_vouchers_response_t>() };
                if out_2__.is_null() { return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter"); }
                let req_res__: ::core::result::Result<sdk__::cbor::Value, ::std::string::String> = (|| -> ::core::result::Result<sdk__::cbor::Value, ::std::string::String> {
                    let mut entries__ = sdk__::convert::PartialMap::new(1);
                    let pres__ = unsafe { *params[0].cast::<bool>() }; if pres__ { let ptr__: *const t__::C::logos_blockchain_Header_id_t = unsafe { *params[1].cast::<*const t__::C::logos_blockchain_Header_id_t>() }; let ptr__ = sdk__::arena::present(ptr__)?; let v__ = unsafe { sdk__::convert::run_in(sdk__::convert::InFrame::new(c_in_logos_blockchain_Header_id_t, ptr__.cast(), 1))? }; entries__.entry("tip", v__); }
                    ::core::result::Result::Ok(entries__.finish())
                })();
                let mut req_val__ = match req_res__ {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(e__) => return sdk__::diag::fail(sdk__::failure::ErrorCode::InvalidParams, &e__),
                };
                let req__ = match sdk__::provider::validate_request_value::<t__::blockchain::ClaimableVouchersRequest>(&mut req_val__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let resp__ = match instance.claimable_vouchers(req__) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut resp_val__ = match sdk__::provider::response_to_checked_value::<t__::blockchain::ClaimableVouchersResponse>(&resp__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut arena__ = sdk__::arena::CallArena::new();
                let mut loc_2__: t__::C::logos_blockchain_Claimable_vouchers_response_t = unsafe { ::core::mem::zeroed() };
                let out_res__: ::core::result::Result<(), ::std::string::String> = (|a__: &mut sdk__::arena::CallArena| -> ::core::result::Result<(), ::std::string::String> {
                    unsafe { sdk__::convert::run_out(a__, sdk__::convert::OutFrame::new(c_out_logos_blockchain_Claimable_vouchers_response_t, &resp_val__, (&raw mut loc_2__).cast(), 0)) }
                })(&mut arena__);
                if false { sdk__::wipe::Wipe::wipe(&mut resp_val__); }
                if let ::core::result::Result::Err(e__) = out_res__ {
                    return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, &e__);
                }
                unsafe { *out_2__ = loc_2__; }
                unsafe { *response_owner = arena__.into_owner(); }
                sdk__::diag::ok_result()
            }
            15 => {
                let out_0__: *mut t__::C::logos_blockchain_Cryptarchia_info_response_t = unsafe { *params[0].cast::<*mut t__::C::logos_blockchain_Cryptarchia_info_response_t>() };
                if out_0__.is_null() { return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter"); }
                let req_res__: ::core::result::Result<sdk__::cbor::Value, ::std::string::String> = (|| -> ::core::result::Result<sdk__::cbor::Value, ::std::string::String> {
                    ::core::result::Result::Ok(sdk__::cbor::Value::Map(::std::vec::Vec::new()))
                })();
                let mut req_val__ = match req_res__ {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(e__) => return sdk__::diag::fail(sdk__::failure::ErrorCode::InvalidParams, &e__),
                };
                let req__ = match sdk__::provider::validate_request_value::<t__::blockchain::CryptarchiaInfoRequest>(&mut req_val__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let resp__ = match instance.cryptarchia_info(req__) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut resp_val__ = match sdk__::provider::response_to_checked_value::<t__::blockchain::CryptarchiaInfoResponse>(&resp__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut arena__ = sdk__::arena::CallArena::new();
                let mut loc_0__: t__::C::logos_blockchain_Cryptarchia_info_response_t = unsafe { ::core::mem::zeroed() };
                let out_res__: ::core::result::Result<(), ::std::string::String> = (|a__: &mut sdk__::arena::CallArena| -> ::core::result::Result<(), ::std::string::String> {
                    unsafe { sdk__::convert::run_out(a__, sdk__::convert::OutFrame::new(c_out_logos_blockchain_Cryptarchia_info_response_t, &resp_val__, (&raw mut loc_0__).cast(), 0)) }
                })(&mut arena__);
                if false { sdk__::wipe::Wipe::wipe(&mut resp_val__); }
                if let ::core::result::Result::Err(e__) = out_res__ {
                    return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, &e__);
                }
                unsafe { *out_0__ = loc_0__; }
                unsafe { *response_owner = arena__.into_owner(); }
                sdk__::diag::ok_result()
            }
            16 => {
                let out_0__: *mut t__::C::logos_blockchain_Deployment_info_response_t = unsafe { *params[0].cast::<*mut t__::C::logos_blockchain_Deployment_info_response_t>() };
                if out_0__.is_null() { return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter"); }
                let req_res__: ::core::result::Result<sdk__::cbor::Value, ::std::string::String> = (|| -> ::core::result::Result<sdk__::cbor::Value, ::std::string::String> {
                    ::core::result::Result::Ok(sdk__::cbor::Value::Map(::std::vec::Vec::new()))
                })();
                let mut req_val__ = match req_res__ {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(e__) => return sdk__::diag::fail(sdk__::failure::ErrorCode::InvalidParams, &e__),
                };
                let req__ = match sdk__::provider::validate_request_value::<t__::blockchain::DeploymentInfoRequest>(&mut req_val__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let resp__ = match instance.deployment_info(req__) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut resp_val__ = match sdk__::provider::response_to_checked_value::<t__::blockchain::DeploymentInfoResponse>(&resp__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut arena__ = sdk__::arena::CallArena::new();
                let mut loc_0__: t__::C::logos_blockchain_Deployment_info_response_t = unsafe { ::core::mem::zeroed() };
                let out_res__: ::core::result::Result<(), ::std::string::String> = (|a__: &mut sdk__::arena::CallArena| -> ::core::result::Result<(), ::std::string::String> {
                    unsafe { sdk__::convert::run_out(a__, sdk__::convert::OutFrame::new(c_out_logos_blockchain_Deployment_info_response_t, &resp_val__, (&raw mut loc_0__).cast(), 0)) }
                })(&mut arena__);
                if false { sdk__::wipe::Wipe::wipe(&mut resp_val__); }
                if let ::core::result::Result::Err(e__) = out_res__ {
                    return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, &e__);
                }
                unsafe { *out_0__ = loc_0__; }
                unsafe { *response_owner = arena__.into_owner(); }
                sdk__::diag::ok_result()
            }
            17 => {
                let out_0__: *mut t__::C::logos_blockchain_Fork_digest_response_t = unsafe { *params[0].cast::<*mut t__::C::logos_blockchain_Fork_digest_response_t>() };
                if out_0__.is_null() { return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter"); }
                let req_res__: ::core::result::Result<sdk__::cbor::Value, ::std::string::String> = (|| -> ::core::result::Result<sdk__::cbor::Value, ::std::string::String> {
                    ::core::result::Result::Ok(sdk__::cbor::Value::Map(::std::vec::Vec::new()))
                })();
                let mut req_val__ = match req_res__ {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(e__) => return sdk__::diag::fail(sdk__::failure::ErrorCode::InvalidParams, &e__),
                };
                let req__ = match sdk__::provider::validate_request_value::<t__::blockchain::ForkDigestRequest>(&mut req_val__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let resp__ = match instance.fork_digest(req__) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut resp_val__ = match sdk__::provider::response_to_checked_value::<t__::blockchain::ForkDigestResponse>(&resp__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut arena__ = sdk__::arena::CallArena::new();
                let mut loc_0__: t__::C::logos_blockchain_Fork_digest_response_t = unsafe { ::core::mem::zeroed() };
                let out_res__: ::core::result::Result<(), ::std::string::String> = (|a__: &mut sdk__::arena::CallArena| -> ::core::result::Result<(), ::std::string::String> {
                    unsafe { sdk__::convert::run_out(a__, sdk__::convert::OutFrame::new(c_out_logos_blockchain_Fork_digest_response_t, &resp_val__, (&raw mut loc_0__).cast(), 0)) }
                })(&mut arena__);
                if false { sdk__::wipe::Wipe::wipe(&mut resp_val__); }
                if let ::core::result::Result::Err(e__) = out_res__ {
                    return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, &e__);
                }
                unsafe { *out_0__ = loc_0__; }
                unsafe { *response_owner = arena__.into_owner(); }
                sdk__::diag::ok_result()
            }
            18 => {
                let out_2__: *mut t__::C::logos_blockchain_Generate_key_response_t = unsafe { *params[2].cast::<*mut t__::C::logos_blockchain_Generate_key_response_t>() };
                if out_2__.is_null() { return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter"); }
                let req_res__: ::core::result::Result<sdk__::cbor::Value, ::std::string::String> = (|| -> ::core::result::Result<sdk__::cbor::Value, ::std::string::String> {
                    let mut entries__ = sdk__::convert::PartialMap::new(2);
                    let ptr__: *const t__::C::logos_blockchain_Key_type_t = unsafe { *params[0].cast::<*const t__::C::logos_blockchain_Key_type_t>() }; let ptr__ = sdk__::arena::present(ptr__)?; let v__ = unsafe { sdk__::convert::run_in(sdk__::convert::InFrame::new(c_in_logos_blockchain_Key_type_t, ptr__.cast(), 1))? }; entries__.entry("key_type", v__);
                    let val__: t__::C::logos_blockchain_Key_title_t = unsafe { *params[1].cast::<t__::C::logos_blockchain_Key_title_t>() }; entries__.entry("title", unsafe { sdk__::arena::in_text(val__)? });
                    ::core::result::Result::Ok(entries__.finish())
                })();
                let mut req_val__ = match req_res__ {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(e__) => return sdk__::diag::fail(sdk__::failure::ErrorCode::InvalidParams, &e__),
                };
                let req__ = match sdk__::provider::validate_request_value::<t__::blockchain::GenerateKeyRequest>(&mut req_val__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let resp__ = match instance.generate_key(req__) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut resp_val__ = match sdk__::provider::response_to_checked_value::<t__::blockchain::GenerateKeyResponse>(&resp__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut arena__ = sdk__::arena::CallArena::new();
                let mut loc_2__: t__::C::logos_blockchain_Generate_key_response_t = unsafe { ::core::mem::zeroed() };
                let out_res__: ::core::result::Result<(), ::std::string::String> = (|a__: &mut sdk__::arena::CallArena| -> ::core::result::Result<(), ::std::string::String> {
                    unsafe { sdk__::convert::run_out(a__, sdk__::convert::OutFrame::new(c_out_logos_blockchain_Generate_key_response_t, &resp_val__, (&raw mut loc_2__).cast(), 0)) }
                })(&mut arena__);
                if false { sdk__::wipe::Wipe::wipe(&mut resp_val__); }
                if let ::core::result::Result::Err(e__) = out_res__ {
                    return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, &e__);
                }
                unsafe { *out_2__ = loc_2__; }
                unsafe { *response_owner = arena__.into_owner(); }
                sdk__::diag::ok_result()
            }
            19 => {
                let out_0__: *mut t__::C::logos_blockchain_Known_addresses_response_t = unsafe { *params[0].cast::<*mut t__::C::logos_blockchain_Known_addresses_response_t>() };
                if out_0__.is_null() { return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter"); }
                let req_res__: ::core::result::Result<sdk__::cbor::Value, ::std::string::String> = (|| -> ::core::result::Result<sdk__::cbor::Value, ::std::string::String> {
                    ::core::result::Result::Ok(sdk__::cbor::Value::Map(::std::vec::Vec::new()))
                })();
                let mut req_val__ = match req_res__ {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(e__) => return sdk__::diag::fail(sdk__::failure::ErrorCode::InvalidParams, &e__),
                };
                let req__ = match sdk__::provider::validate_request_value::<t__::blockchain::KnownAddressesRequest>(&mut req_val__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let resp__ = match instance.known_addresses(req__) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut resp_val__ = match sdk__::provider::response_to_checked_value::<t__::blockchain::KnownAddressesResponse>(&resp__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut arena__ = sdk__::arena::CallArena::new();
                let mut loc_0__: t__::C::logos_blockchain_Known_addresses_response_t = unsafe { ::core::mem::zeroed() };
                let out_res__: ::core::result::Result<(), ::std::string::String> = (|a__: &mut sdk__::arena::CallArena| -> ::core::result::Result<(), ::std::string::String> {
                    unsafe { sdk__::convert::run_out(a__, sdk__::convert::OutFrame::new(c_out_logos_blockchain_Known_addresses_response_t, &resp_val__, (&raw mut loc_0__).cast(), 0)) }
                })(&mut arena__);
                if false { sdk__::wipe::Wipe::wipe(&mut resp_val__); }
                if let ::core::result::Result::Err(e__) = out_res__ {
                    return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, &e__);
                }
                unsafe { *out_0__ = loc_0__; }
                unsafe { *response_owner = arena__.into_owner(); }
                sdk__::diag::ok_result()
            }
            20 => {
                let out_2__: *mut t__::C::logos_blockchain_Leader_aged_notes_response_t = unsafe { *params[2].cast::<*mut t__::C::logos_blockchain_Leader_aged_notes_response_t>() };
                if out_2__.is_null() { return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter"); }
                let req_res__: ::core::result::Result<sdk__::cbor::Value, ::std::string::String> = (|| -> ::core::result::Result<sdk__::cbor::Value, ::std::string::String> {
                    let mut entries__ = sdk__::convert::PartialMap::new(1);
                    let pres__ = unsafe { *params[0].cast::<bool>() }; if pres__ { let ptr__: *const t__::C::logos_blockchain_Header_id_t = unsafe { *params[1].cast::<*const t__::C::logos_blockchain_Header_id_t>() }; let ptr__ = sdk__::arena::present(ptr__)?; let v__ = unsafe { sdk__::convert::run_in(sdk__::convert::InFrame::new(c_in_logos_blockchain_Header_id_t, ptr__.cast(), 1))? }; entries__.entry("tip", v__); }
                    ::core::result::Result::Ok(entries__.finish())
                })();
                let mut req_val__ = match req_res__ {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(e__) => return sdk__::diag::fail(sdk__::failure::ErrorCode::InvalidParams, &e__),
                };
                let req__ = match sdk__::provider::validate_request_value::<t__::blockchain::LeaderAgedNotesRequest>(&mut req_val__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let resp__ = match instance.leader_aged_notes(req__) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut resp_val__ = match sdk__::provider::response_to_checked_value::<t__::blockchain::LeaderAgedNotesResponse>(&resp__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut arena__ = sdk__::arena::CallArena::new();
                let mut loc_2__: t__::C::logos_blockchain_Leader_aged_notes_response_t = unsafe { ::core::mem::zeroed() };
                let out_res__: ::core::result::Result<(), ::std::string::String> = (|a__: &mut sdk__::arena::CallArena| -> ::core::result::Result<(), ::std::string::String> {
                    unsafe { sdk__::convert::run_out(a__, sdk__::convert::OutFrame::new(c_out_logos_blockchain_Leader_aged_notes_response_t, &resp_val__, (&raw mut loc_2__).cast(), 0)) }
                })(&mut arena__);
                if false { sdk__::wipe::Wipe::wipe(&mut resp_val__); }
                if let ::core::result::Result::Err(e__) = out_res__ {
                    return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, &e__);
                }
                unsafe { *out_2__ = loc_2__; }
                unsafe { *response_owner = arena__.into_owner(); }
                sdk__::diag::ok_result()
            }
            21 => {
                let out_1__: *mut t__::C::logos_blockchain_Leader_claim_response_t = unsafe { *params[1].cast::<*mut t__::C::logos_blockchain_Leader_claim_response_t>() };
                if out_1__.is_null() { return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter"); }
                let req_res__: ::core::result::Result<sdk__::cbor::Value, ::std::string::String> = (|| -> ::core::result::Result<sdk__::cbor::Value, ::std::string::String> {
                    let mut entries__ = sdk__::convert::PartialMap::new(1);
                    let ptr__: *const t__::C::logos_blockchain_Request_id_t = unsafe { *params[0].cast::<*const t__::C::logos_blockchain_Request_id_t>() }; let ptr__ = sdk__::arena::present(ptr__)?; let v__ = unsafe { sdk__::convert::run_in(sdk__::convert::InFrame::new(c_in_logos_blockchain_Request_id_t, ptr__.cast(), 1))? }; entries__.entry("request_id", v__);
                    ::core::result::Result::Ok(entries__.finish())
                })();
                let mut req_val__ = match req_res__ {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(e__) => return sdk__::diag::fail(sdk__::failure::ErrorCode::InvalidParams, &e__),
                };
                let req__ = match sdk__::provider::validate_request_value::<t__::blockchain::LeaderClaimRequest>(&mut req_val__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let resp__ = match instance.leader_claim(req__) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut resp_val__ = match sdk__::provider::response_to_checked_value::<t__::blockchain::LeaderClaimResponse>(&resp__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut arena__ = sdk__::arena::CallArena::new();
                let mut loc_1__: t__::C::logos_blockchain_Leader_claim_response_t = unsafe { ::core::mem::zeroed() };
                let out_res__: ::core::result::Result<(), ::std::string::String> = (|a__: &mut sdk__::arena::CallArena| -> ::core::result::Result<(), ::std::string::String> {
                    unsafe { sdk__::convert::run_out(a__, sdk__::convert::OutFrame::new(c_out_logos_blockchain_Leader_claim_response_t, &resp_val__, (&raw mut loc_1__).cast(), 0)) }
                })(&mut arena__);
                if false { sdk__::wipe::Wipe::wipe(&mut resp_val__); }
                if let ::core::result::Result::Err(e__) = out_res__ {
                    return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, &e__);
                }
                unsafe { *out_1__ = loc_1__; }
                unsafe { *response_owner = arena__.into_owner(); }
                sdk__::diag::ok_result()
            }
            22 => {
                let out_0__: *mut t__::C::logos_blockchain_Network_info_response_t = unsafe { *params[0].cast::<*mut t__::C::logos_blockchain_Network_info_response_t>() };
                if out_0__.is_null() { return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter"); }
                let req_res__: ::core::result::Result<sdk__::cbor::Value, ::std::string::String> = (|| -> ::core::result::Result<sdk__::cbor::Value, ::std::string::String> {
                    ::core::result::Result::Ok(sdk__::cbor::Value::Map(::std::vec::Vec::new()))
                })();
                let mut req_val__ = match req_res__ {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(e__) => return sdk__::diag::fail(sdk__::failure::ErrorCode::InvalidParams, &e__),
                };
                let req__ = match sdk__::provider::validate_request_value::<t__::blockchain::NetworkInfoRequest>(&mut req_val__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let resp__ = match instance.network_info(req__) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut resp_val__ = match sdk__::provider::response_to_checked_value::<t__::blockchain::NetworkInfoResponse>(&resp__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut arena__ = sdk__::arena::CallArena::new();
                let mut loc_0__: t__::C::logos_blockchain_Network_info_response_t = unsafe { ::core::mem::zeroed() };
                let out_res__: ::core::result::Result<(), ::std::string::String> = (|a__: &mut sdk__::arena::CallArena| -> ::core::result::Result<(), ::std::string::String> {
                    unsafe { sdk__::convert::run_out(a__, sdk__::convert::OutFrame::new(c_out_logos_blockchain_Network_info_response_t, &resp_val__, (&raw mut loc_0__).cast(), 0)) }
                })(&mut arena__);
                if false { sdk__::wipe::Wipe::wipe(&mut resp_val__); }
                if let ::core::result::Result::Err(e__) = out_res__ {
                    return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, &e__);
                }
                unsafe { *out_0__ = loc_0__; }
                unsafe { *response_owner = arena__.into_owner(); }
                sdk__::diag::ok_result()
            }
            23 => {
                let out_0__: *mut t__::C::logos_blockchain_Node_info_response_t = unsafe { *params[0].cast::<*mut t__::C::logos_blockchain_Node_info_response_t>() };
                if out_0__.is_null() { return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter"); }
                let req_res__: ::core::result::Result<sdk__::cbor::Value, ::std::string::String> = (|| -> ::core::result::Result<sdk__::cbor::Value, ::std::string::String> {
                    ::core::result::Result::Ok(sdk__::cbor::Value::Map(::std::vec::Vec::new()))
                })();
                let mut req_val__ = match req_res__ {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(e__) => return sdk__::diag::fail(sdk__::failure::ErrorCode::InvalidParams, &e__),
                };
                let req__ = match sdk__::provider::validate_request_value::<t__::blockchain::NodeInfoRequest>(&mut req_val__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let resp__ = match instance.node_info(req__) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut resp_val__ = match sdk__::provider::response_to_checked_value::<t__::blockchain::NodeInfoResponse>(&resp__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut arena__ = sdk__::arena::CallArena::new();
                let mut loc_0__: t__::C::logos_blockchain_Node_info_response_t = unsafe { ::core::mem::zeroed() };
                let out_res__: ::core::result::Result<(), ::std::string::String> = (|a__: &mut sdk__::arena::CallArena| -> ::core::result::Result<(), ::std::string::String> {
                    unsafe { sdk__::convert::run_out(a__, sdk__::convert::OutFrame::new(c_out_logos_blockchain_Node_info_response_t, &resp_val__, (&raw mut loc_0__).cast(), 0)) }
                })(&mut arena__);
                if false { sdk__::wipe::Wipe::wipe(&mut resp_val__); }
                if let ::core::result::Result::Err(e__) = out_res__ {
                    return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, &e__);
                }
                unsafe { *out_0__ = loc_0__; }
                unsafe { *response_owner = arena__.into_owner(); }
                sdk__::diag::ok_result()
            }
            24 => {
                let out_0__: *mut t__::C::logos_blockchain_Open_metrics_response_t = unsafe { *params[0].cast::<*mut t__::C::logos_blockchain_Open_metrics_response_t>() };
                if out_0__.is_null() { return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter"); }
                let req_res__: ::core::result::Result<sdk__::cbor::Value, ::std::string::String> = (|| -> ::core::result::Result<sdk__::cbor::Value, ::std::string::String> {
                    ::core::result::Result::Ok(sdk__::cbor::Value::Map(::std::vec::Vec::new()))
                })();
                let mut req_val__ = match req_res__ {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(e__) => return sdk__::diag::fail(sdk__::failure::ErrorCode::InvalidParams, &e__),
                };
                let req__ = match sdk__::provider::validate_request_value::<t__::blockchain::OpenMetricsRequest>(&mut req_val__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let resp__ = match instance.open_metrics(req__) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut resp_val__ = match sdk__::provider::response_to_checked_value::<t__::blockchain::OpenMetricsResponse>(&resp__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut arena__ = sdk__::arena::CallArena::new();
                let mut loc_0__: t__::C::logos_blockchain_Open_metrics_response_t = unsafe { ::core::mem::zeroed() };
                let out_res__: ::core::result::Result<(), ::std::string::String> = (|a__: &mut sdk__::arena::CallArena| -> ::core::result::Result<(), ::std::string::String> {
                    unsafe { sdk__::convert::run_out(a__, sdk__::convert::OutFrame::new(c_out_logos_blockchain_Open_metrics_response_t, &resp_val__, (&raw mut loc_0__).cast(), 0)) }
                })(&mut arena__);
                if false { sdk__::wipe::Wipe::wipe(&mut resp_val__); }
                if let ::core::result::Result::Err(e__) = out_res__ {
                    return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, &e__);
                }
                unsafe { *out_0__ = loc_0__; }
                unsafe { *response_owner = arena__.into_owner(); }
                sdk__::diag::ok_result()
            }
            25 => {
                let out_0__: *mut t__::C::logos_blockchain_Participation_data_response_t = unsafe { *params[0].cast::<*mut t__::C::logos_blockchain_Participation_data_response_t>() };
                if out_0__.is_null() { return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter"); }
                let req_res__: ::core::result::Result<sdk__::cbor::Value, ::std::string::String> = (|| -> ::core::result::Result<sdk__::cbor::Value, ::std::string::String> {
                    ::core::result::Result::Ok(sdk__::cbor::Value::Map(::std::vec::Vec::new()))
                })();
                let mut req_val__ = match req_res__ {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(e__) => return sdk__::diag::fail(sdk__::failure::ErrorCode::InvalidParams, &e__),
                };
                let req__ = match sdk__::provider::validate_request_value::<t__::blockchain::ParticipationDataRequest>(&mut req_val__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let resp__ = match instance.participation_data(req__) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut resp_val__ = match sdk__::provider::response_to_checked_value::<t__::blockchain::ParticipationDataResponse>(&resp__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut arena__ = sdk__::arena::CallArena::new();
                let mut loc_0__: t__::C::logos_blockchain_Participation_data_response_t = unsafe { ::core::mem::zeroed() };
                let out_res__: ::core::result::Result<(), ::std::string::String> = (|a__: &mut sdk__::arena::CallArena| -> ::core::result::Result<(), ::std::string::String> {
                    unsafe { sdk__::convert::run_out(a__, sdk__::convert::OutFrame::new(c_out_logos_blockchain_Participation_data_response_t, &resp_val__, (&raw mut loc_0__).cast(), 0)) }
                })(&mut arena__);
                if false { sdk__::wipe::Wipe::wipe(&mut resp_val__); }
                if let ::core::result::Result::Err(e__) = out_res__ {
                    return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, &e__);
                }
                unsafe { *out_0__ = loc_0__; }
                unsafe { *response_owner = arena__.into_owner(); }
                sdk__::diag::ok_result()
            }
            26 => {
                let out_3__: *mut t__::C::logos_blockchain_Pow_claim_response_t = unsafe { *params[3].cast::<*mut t__::C::logos_blockchain_Pow_claim_response_t>() };
                if out_3__.is_null() { return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter"); }
                let req_res__: ::core::result::Result<sdk__::cbor::Value, ::std::string::String> = (|| -> ::core::result::Result<sdk__::cbor::Value, ::std::string::String> {
                    let mut entries__ = sdk__::convert::PartialMap::new(2);
                    let pres__ = unsafe { *params[0].cast::<bool>() }; if pres__ { let ptr__: *const t__::C::logos_blockchain_Key_t = unsafe { *params[1].cast::<*const t__::C::logos_blockchain_Key_t>() }; let ptr__ = sdk__::arena::present(ptr__)?; let v__ = unsafe { sdk__::convert::run_in(sdk__::convert::InFrame::new(c_in_logos_blockchain_Key_t, ptr__.cast(), 1))? }; entries__.entry("claim_address", v__); }
                    let ptr__: *const t__::C::logos_blockchain_Request_id_t = unsafe { *params[2].cast::<*const t__::C::logos_blockchain_Request_id_t>() }; let ptr__ = sdk__::arena::present(ptr__)?; let v__ = unsafe { sdk__::convert::run_in(sdk__::convert::InFrame::new(c_in_logos_blockchain_Request_id_t, ptr__.cast(), 1))? }; entries__.entry("request_id", v__);
                    ::core::result::Result::Ok(entries__.finish())
                })();
                let mut req_val__ = match req_res__ {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(e__) => return sdk__::diag::fail(sdk__::failure::ErrorCode::InvalidParams, &e__),
                };
                let req__ = match sdk__::provider::validate_request_value::<t__::blockchain::PowClaimRequest>(&mut req_val__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let resp__ = match instance.pow_claim(req__) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut resp_val__ = match sdk__::provider::response_to_checked_value::<t__::blockchain::PowClaimResponse>(&resp__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut arena__ = sdk__::arena::CallArena::new();
                let mut loc_3__: t__::C::logos_blockchain_Pow_claim_response_t = unsafe { ::core::mem::zeroed() };
                let out_res__: ::core::result::Result<(), ::std::string::String> = (|a__: &mut sdk__::arena::CallArena| -> ::core::result::Result<(), ::std::string::String> {
                    unsafe { sdk__::convert::run_out(a__, sdk__::convert::OutFrame::new(c_out_logos_blockchain_Pow_claim_response_t, &resp_val__, (&raw mut loc_3__).cast(), 0)) }
                })(&mut arena__);
                if false { sdk__::wipe::Wipe::wipe(&mut resp_val__); }
                if let ::core::result::Result::Err(e__) = out_res__ {
                    return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, &e__);
                }
                unsafe { *out_3__ = loc_3__; }
                unsafe { *response_owner = arena__.into_owner(); }
                sdk__::diag::ok_result()
            }
            27 => {
                let out_0__: *mut t__::C::logos_blockchain_Pow_claimable_rewards_response_t = unsafe { *params[0].cast::<*mut t__::C::logos_blockchain_Pow_claimable_rewards_response_t>() };
                if out_0__.is_null() { return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter"); }
                let req_res__: ::core::result::Result<sdk__::cbor::Value, ::std::string::String> = (|| -> ::core::result::Result<sdk__::cbor::Value, ::std::string::String> {
                    ::core::result::Result::Ok(sdk__::cbor::Value::Map(::std::vec::Vec::new()))
                })();
                let mut req_val__ = match req_res__ {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(e__) => return sdk__::diag::fail(sdk__::failure::ErrorCode::InvalidParams, &e__),
                };
                let req__ = match sdk__::provider::validate_request_value::<t__::blockchain::PowClaimableRewardsRequest>(&mut req_val__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let resp__ = match instance.pow_claimable_rewards(req__) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut resp_val__ = match sdk__::provider::response_to_checked_value::<t__::blockchain::PowClaimableRewardsResponse>(&resp__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut arena__ = sdk__::arena::CallArena::new();
                let mut loc_0__: t__::C::logos_blockchain_Pow_claimable_rewards_response_t = unsafe { ::core::mem::zeroed() };
                let out_res__: ::core::result::Result<(), ::std::string::String> = (|a__: &mut sdk__::arena::CallArena| -> ::core::result::Result<(), ::std::string::String> {
                    unsafe { sdk__::convert::run_out(a__, sdk__::convert::OutFrame::new(c_out_logos_blockchain_Pow_claimable_rewards_response_t, &resp_val__, (&raw mut loc_0__).cast(), 0)) }
                })(&mut arena__);
                if false { sdk__::wipe::Wipe::wipe(&mut resp_val__); }
                if let ::core::result::Result::Err(e__) = out_res__ {
                    return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, &e__);
                }
                unsafe { *out_0__ = loc_0__; }
                unsafe { *response_owner = arena__.into_owner(); }
                sdk__::diag::ok_result()
            }
            28 => {
                let out_0__: *mut t__::C::logos_blockchain_Pow_start_mining_response_t = unsafe { *params[0].cast::<*mut t__::C::logos_blockchain_Pow_start_mining_response_t>() };
                if out_0__.is_null() { return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter"); }
                let req_res__: ::core::result::Result<sdk__::cbor::Value, ::std::string::String> = (|| -> ::core::result::Result<sdk__::cbor::Value, ::std::string::String> {
                    ::core::result::Result::Ok(sdk__::cbor::Value::Map(::std::vec::Vec::new()))
                })();
                let mut req_val__ = match req_res__ {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(e__) => return sdk__::diag::fail(sdk__::failure::ErrorCode::InvalidParams, &e__),
                };
                let req__ = match sdk__::provider::validate_request_value::<t__::blockchain::PowStartMiningRequest>(&mut req_val__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let resp__ = match instance.pow_start_mining(req__) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut resp_val__ = match sdk__::provider::response_to_checked_value::<t__::blockchain::PowStartMiningResponse>(&resp__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut arena__ = sdk__::arena::CallArena::new();
                let mut loc_0__: t__::C::logos_blockchain_Pow_start_mining_response_t = unsafe { ::core::mem::zeroed() };
                let out_res__: ::core::result::Result<(), ::std::string::String> = (|a__: &mut sdk__::arena::CallArena| -> ::core::result::Result<(), ::std::string::String> {
                    unsafe { sdk__::convert::run_out(a__, sdk__::convert::OutFrame::new(c_out_logos_blockchain_Pow_start_mining_response_t, &resp_val__, (&raw mut loc_0__).cast(), 0)) }
                })(&mut arena__);
                if false { sdk__::wipe::Wipe::wipe(&mut resp_val__); }
                if let ::core::result::Result::Err(e__) = out_res__ {
                    return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, &e__);
                }
                unsafe { *out_0__ = loc_0__; }
                unsafe { *response_owner = arena__.into_owner(); }
                sdk__::diag::ok_result()
            }
            29 => {
                let out_0__: *mut t__::C::logos_blockchain_Pow_status_response_t = unsafe { *params[0].cast::<*mut t__::C::logos_blockchain_Pow_status_response_t>() };
                if out_0__.is_null() { return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter"); }
                let req_res__: ::core::result::Result<sdk__::cbor::Value, ::std::string::String> = (|| -> ::core::result::Result<sdk__::cbor::Value, ::std::string::String> {
                    ::core::result::Result::Ok(sdk__::cbor::Value::Map(::std::vec::Vec::new()))
                })();
                let mut req_val__ = match req_res__ {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(e__) => return sdk__::diag::fail(sdk__::failure::ErrorCode::InvalidParams, &e__),
                };
                let req__ = match sdk__::provider::validate_request_value::<t__::blockchain::PowStatusRequest>(&mut req_val__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let resp__ = match instance.pow_status(req__) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut resp_val__ = match sdk__::provider::response_to_checked_value::<t__::blockchain::PowStatusResponse>(&resp__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut arena__ = sdk__::arena::CallArena::new();
                let mut loc_0__: t__::C::logos_blockchain_Pow_status_response_t = unsafe { ::core::mem::zeroed() };
                let out_res__: ::core::result::Result<(), ::std::string::String> = (|a__: &mut sdk__::arena::CallArena| -> ::core::result::Result<(), ::std::string::String> {
                    unsafe { sdk__::convert::run_out(a__, sdk__::convert::OutFrame::new(c_out_logos_blockchain_Pow_status_response_t, &resp_val__, (&raw mut loc_0__).cast(), 0)) }
                })(&mut arena__);
                if false { sdk__::wipe::Wipe::wipe(&mut resp_val__); }
                if let ::core::result::Result::Err(e__) = out_res__ {
                    return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, &e__);
                }
                unsafe { *out_0__ = loc_0__; }
                unsafe { *response_owner = arena__.into_owner(); }
                sdk__::diag::ok_result()
            }
            30 => {
                let out_0__: *mut t__::C::logos_blockchain_Pow_stop_mining_response_t = unsafe { *params[0].cast::<*mut t__::C::logos_blockchain_Pow_stop_mining_response_t>() };
                if out_0__.is_null() { return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter"); }
                let req_res__: ::core::result::Result<sdk__::cbor::Value, ::std::string::String> = (|| -> ::core::result::Result<sdk__::cbor::Value, ::std::string::String> {
                    ::core::result::Result::Ok(sdk__::cbor::Value::Map(::std::vec::Vec::new()))
                })();
                let mut req_val__ = match req_res__ {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(e__) => return sdk__::diag::fail(sdk__::failure::ErrorCode::InvalidParams, &e__),
                };
                let req__ = match sdk__::provider::validate_request_value::<t__::blockchain::PowStopMiningRequest>(&mut req_val__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let resp__ = match instance.pow_stop_mining(req__) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut resp_val__ = match sdk__::provider::response_to_checked_value::<t__::blockchain::PowStopMiningResponse>(&resp__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut arena__ = sdk__::arena::CallArena::new();
                let mut loc_0__: t__::C::logos_blockchain_Pow_stop_mining_response_t = unsafe { ::core::mem::zeroed() };
                let out_res__: ::core::result::Result<(), ::std::string::String> = (|a__: &mut sdk__::arena::CallArena| -> ::core::result::Result<(), ::std::string::String> {
                    unsafe { sdk__::convert::run_out(a__, sdk__::convert::OutFrame::new(c_out_logos_blockchain_Pow_stop_mining_response_t, &resp_val__, (&raw mut loc_0__).cast(), 0)) }
                })(&mut arena__);
                if false { sdk__::wipe::Wipe::wipe(&mut resp_val__); }
                if let ::core::result::Result::Err(e__) = out_res__ {
                    return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, &e__);
                }
                unsafe { *out_0__ = loc_0__; }
                unsafe { *response_owner = arena__.into_owner(); }
                sdk__::diag::ok_result()
            }
            31 => {
                let out_1__: *mut t__::C::logos_blockchain_Spend_status_response_t = unsafe { *params[1].cast::<*mut t__::C::logos_blockchain_Spend_status_response_t>() };
                if out_1__.is_null() { return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter"); }
                let req_res__: ::core::result::Result<sdk__::cbor::Value, ::std::string::String> = (|| -> ::core::result::Result<sdk__::cbor::Value, ::std::string::String> {
                    let mut entries__ = sdk__::convert::PartialMap::new(1);
                    let ptr__: *const t__::C::logos_blockchain_Request_id_t = unsafe { *params[0].cast::<*const t__::C::logos_blockchain_Request_id_t>() }; let ptr__ = sdk__::arena::present(ptr__)?; let v__ = unsafe { sdk__::convert::run_in(sdk__::convert::InFrame::new(c_in_logos_blockchain_Request_id_t, ptr__.cast(), 1))? }; entries__.entry("request_id", v__);
                    ::core::result::Result::Ok(entries__.finish())
                })();
                let mut req_val__ = match req_res__ {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(e__) => return sdk__::diag::fail(sdk__::failure::ErrorCode::InvalidParams, &e__),
                };
                let req__ = match sdk__::provider::validate_request_value::<t__::blockchain::SpendStatusRequest>(&mut req_val__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let resp__ = match instance.spend_status(req__) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut resp_val__ = match sdk__::provider::response_to_checked_value::<t__::blockchain::SpendStatusResponse>(&resp__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut arena__ = sdk__::arena::CallArena::new();
                let mut loc_1__: t__::C::logos_blockchain_Spend_status_response_t = unsafe { ::core::mem::zeroed() };
                let out_res__: ::core::result::Result<(), ::std::string::String> = (|a__: &mut sdk__::arena::CallArena| -> ::core::result::Result<(), ::std::string::String> {
                    unsafe { sdk__::convert::run_out(a__, sdk__::convert::OutFrame::new(c_out_logos_blockchain_Spend_status_response_t, &resp_val__, (&raw mut loc_1__).cast(), 0)) }
                })(&mut arena__);
                if false { sdk__::wipe::Wipe::wipe(&mut resp_val__); }
                if let ::core::result::Result::Err(e__) = out_res__ {
                    return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, &e__);
                }
                unsafe { *out_1__ = loc_1__; }
                unsafe { *response_owner = arena__.into_owner(); }
                sdk__::diag::ok_result()
            }
            32 => {
                let out_1__: *mut t__::C::logos_blockchain_Submit_signed_transaction_response_t = unsafe { *params[1].cast::<*mut t__::C::logos_blockchain_Submit_signed_transaction_response_t>() };
                if out_1__.is_null() { return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter"); }
                let req_res__: ::core::result::Result<sdk__::cbor::Value, ::std::string::String> = (|| -> ::core::result::Result<sdk__::cbor::Value, ::std::string::String> {
                    let mut entries__ = sdk__::convert::PartialMap::new(1);
                    let ptr__: *const t__::C::logos_blockchain_Transaction_data_t = unsafe { *params[0].cast::<*const t__::C::logos_blockchain_Transaction_data_t>() }; let ptr__ = sdk__::arena::present(ptr__)?; let v__ = unsafe { sdk__::convert::run_in(sdk__::convert::InFrame::new(c_in_logos_blockchain_Transaction_data_t, ptr__.cast(), 1))? }; entries__.entry("transaction", v__);
                    ::core::result::Result::Ok(entries__.finish())
                })();
                let mut req_val__ = match req_res__ {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(e__) => return sdk__::diag::fail(sdk__::failure::ErrorCode::InvalidParams, &e__),
                };
                let req__ = match sdk__::provider::validate_request_value::<t__::blockchain::SubmitSignedTransactionRequest>(&mut req_val__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let resp__ = match instance.submit_signed_transaction(req__) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut resp_val__ = match sdk__::provider::response_to_checked_value::<t__::blockchain::SubmitSignedTransactionResponse>(&resp__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut arena__ = sdk__::arena::CallArena::new();
                let mut loc_1__: t__::C::logos_blockchain_Submit_signed_transaction_response_t = unsafe { ::core::mem::zeroed() };
                let out_res__: ::core::result::Result<(), ::std::string::String> = (|a__: &mut sdk__::arena::CallArena| -> ::core::result::Result<(), ::std::string::String> {
                    unsafe { sdk__::convert::run_out(a__, sdk__::convert::OutFrame::new(c_out_logos_blockchain_Submit_signed_transaction_response_t, &resp_val__, (&raw mut loc_1__).cast(), 0)) }
                })(&mut arena__);
                if false { sdk__::wipe::Wipe::wipe(&mut resp_val__); }
                if let ::core::result::Result::Err(e__) = out_res__ {
                    return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, &e__);
                }
                unsafe { *out_1__ = loc_1__; }
                unsafe { *response_owner = arena__.into_owner(); }
                sdk__::diag::ok_result()
            }
            33 => {
                let out_0__: *mut t__::C::logos_blockchain_Time_info_response_t = unsafe { *params[0].cast::<*mut t__::C::logos_blockchain_Time_info_response_t>() };
                if out_0__.is_null() { return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter"); }
                let req_res__: ::core::result::Result<sdk__::cbor::Value, ::std::string::String> = (|| -> ::core::result::Result<sdk__::cbor::Value, ::std::string::String> {
                    ::core::result::Result::Ok(sdk__::cbor::Value::Map(::std::vec::Vec::new()))
                })();
                let mut req_val__ = match req_res__ {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(e__) => return sdk__::diag::fail(sdk__::failure::ErrorCode::InvalidParams, &e__),
                };
                let req__ = match sdk__::provider::validate_request_value::<t__::blockchain::TimeInfoRequest>(&mut req_val__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let resp__ = match instance.time_info(req__) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut resp_val__ = match sdk__::provider::response_to_checked_value::<t__::blockchain::TimeInfoResponse>(&resp__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut arena__ = sdk__::arena::CallArena::new();
                let mut loc_0__: t__::C::logos_blockchain_Time_info_response_t = unsafe { ::core::mem::zeroed() };
                let out_res__: ::core::result::Result<(), ::std::string::String> = (|a__: &mut sdk__::arena::CallArena| -> ::core::result::Result<(), ::std::string::String> {
                    unsafe { sdk__::convert::run_out(a__, sdk__::convert::OutFrame::new(c_out_logos_blockchain_Time_info_response_t, &resp_val__, (&raw mut loc_0__).cast(), 0)) }
                })(&mut arena__);
                if false { sdk__::wipe::Wipe::wipe(&mut resp_val__); }
                if let ::core::result::Result::Err(e__) = out_res__ {
                    return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, &e__);
                }
                unsafe { *out_0__ = loc_0__; }
                unsafe { *response_owner = arena__.into_owner(); }
                sdk__::diag::ok_result()
            }
            34 => {
                let out_1__: *mut t__::C::logos_blockchain_Transaction_response_t = unsafe { *params[1].cast::<*mut t__::C::logos_blockchain_Transaction_response_t>() };
                if out_1__.is_null() { return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter"); }
                let req_res__: ::core::result::Result<sdk__::cbor::Value, ::std::string::String> = (|| -> ::core::result::Result<sdk__::cbor::Value, ::std::string::String> {
                    let mut entries__ = sdk__::convert::PartialMap::new(1);
                    let ptr__: *const t__::C::logos_blockchain_Hash_t = unsafe { *params[0].cast::<*const t__::C::logos_blockchain_Hash_t>() }; let ptr__ = sdk__::arena::present(ptr__)?; let v__ = unsafe { sdk__::convert::run_in(sdk__::convert::InFrame::new(c_in_logos_blockchain_Hash_t, ptr__.cast(), 1))? }; entries__.entry("hash", v__);
                    ::core::result::Result::Ok(entries__.finish())
                })();
                let mut req_val__ = match req_res__ {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(e__) => return sdk__::diag::fail(sdk__::failure::ErrorCode::InvalidParams, &e__),
                };
                let req__ = match sdk__::provider::validate_request_value::<t__::blockchain::TransactionRequest>(&mut req_val__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let resp__ = match instance.transaction(req__) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut resp_val__ = match sdk__::provider::response_to_checked_value::<t__::blockchain::TransactionResponse>(&resp__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut arena__ = sdk__::arena::CallArena::new();
                let mut loc_1__: t__::C::logos_blockchain_Transaction_response_t = unsafe { ::core::mem::zeroed() };
                let out_res__: ::core::result::Result<(), ::std::string::String> = (|a__: &mut sdk__::arena::CallArena| -> ::core::result::Result<(), ::std::string::String> {
                    unsafe { sdk__::convert::run_out(a__, sdk__::convert::OutFrame::new(c_out_logos_blockchain_Transaction_response_t, &resp_val__, (&raw mut loc_1__).cast(), 0)) }
                })(&mut arena__);
                if false { sdk__::wipe::Wipe::wipe(&mut resp_val__); }
                if let ::core::result::Result::Err(e__) = out_res__ {
                    return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, &e__);
                }
                unsafe { *out_1__ = loc_1__; }
                unsafe { *response_owner = arena__.into_owner(); }
                sdk__::diag::ok_result()
            }
            35 => {
                let out_8__: *mut t__::C::logos_blockchain_Transfer_funds_response_t = unsafe { *params[8].cast::<*mut t__::C::logos_blockchain_Transfer_funds_response_t>() };
                if out_8__.is_null() { return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter"); }
                let req_res__: ::core::result::Result<sdk__::cbor::Value, ::std::string::String> = (|| -> ::core::result::Result<sdk__::cbor::Value, ::std::string::String> {
                    let mut entries__ = sdk__::convert::PartialMap::new(6);
                    let val__: u64 = unsafe { *params[0].cast::<u64>() }; entries__.entry("amount", sdk__::cbor::Value::Uint(val__));
                    let ptr__: *const t__::C::logos_blockchain_Key_t = unsafe { *params[1].cast::<*const t__::C::logos_blockchain_Key_t>() }; let ptr__ = sdk__::arena::present(ptr__)?; let v__ = unsafe { sdk__::convert::run_in(sdk__::convert::InFrame::new(c_in_logos_blockchain_Key_t, ptr__.cast(), 1))? }; entries__.entry("change_public_key", v__);
                    let lp__: *const t__::C::logos_blockchain_Key_t = unsafe { *params[2].cast::<*const t__::C::logos_blockchain_Key_t>() }; let lc__: usize = unsafe { *params[3].cast::<usize>() }; let n__ = sdk__::arena::counted(lp__, lc__)?; let mut xs__ = sdk__::convert::PartialArray::new(n__); for i__ in 0..n__ { let v__ = unsafe { sdk__::convert::run_in(sdk__::convert::InFrame::new(c_in_logos_blockchain_Key_t, lp__.add(i__).cast(), 2))? }; xs__.push(v__); } entries__.entry("funding_public_keys", xs__.finish());
                    let ptr__: *const t__::C::logos_blockchain_Key_t = unsafe { *params[4].cast::<*const t__::C::logos_blockchain_Key_t>() }; let ptr__ = sdk__::arena::present(ptr__)?; let v__ = unsafe { sdk__::convert::run_in(sdk__::convert::InFrame::new(c_in_logos_blockchain_Key_t, ptr__.cast(), 1))? }; entries__.entry("recipient_public_key", v__);
                    let ptr__: *const t__::C::logos_blockchain_Request_id_t = unsafe { *params[5].cast::<*const t__::C::logos_blockchain_Request_id_t>() }; let ptr__ = sdk__::arena::present(ptr__)?; let v__ = unsafe { sdk__::convert::run_in(sdk__::convert::InFrame::new(c_in_logos_blockchain_Request_id_t, ptr__.cast(), 1))? }; entries__.entry("request_id", v__);
                    let pres__ = unsafe { *params[6].cast::<bool>() }; if pres__ { let ptr__: *const t__::C::logos_blockchain_Header_id_t = unsafe { *params[7].cast::<*const t__::C::logos_blockchain_Header_id_t>() }; let ptr__ = sdk__::arena::present(ptr__)?; let v__ = unsafe { sdk__::convert::run_in(sdk__::convert::InFrame::new(c_in_logos_blockchain_Header_id_t, ptr__.cast(), 1))? }; entries__.entry("tip", v__); }
                    ::core::result::Result::Ok(entries__.finish())
                })();
                let mut req_val__ = match req_res__ {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(e__) => return sdk__::diag::fail(sdk__::failure::ErrorCode::InvalidParams, &e__),
                };
                let req__ = match sdk__::provider::validate_request_value::<t__::blockchain::TransferFundsRequest>(&mut req_val__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let resp__ = match instance.transfer_funds(req__) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut resp_val__ = match sdk__::provider::response_to_checked_value::<t__::blockchain::TransferFundsResponse>(&resp__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut arena__ = sdk__::arena::CallArena::new();
                let mut loc_8__: t__::C::logos_blockchain_Transfer_funds_response_t = unsafe { ::core::mem::zeroed() };
                let out_res__: ::core::result::Result<(), ::std::string::String> = (|a__: &mut sdk__::arena::CallArena| -> ::core::result::Result<(), ::std::string::String> {
                    unsafe { sdk__::convert::run_out(a__, sdk__::convert::OutFrame::new(c_out_logos_blockchain_Transfer_funds_response_t, &resp_val__, (&raw mut loc_8__).cast(), 0)) }
                })(&mut arena__);
                if false { sdk__::wipe::Wipe::wipe(&mut resp_val__); }
                if let ::core::result::Result::Err(e__) = out_res__ {
                    return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, &e__);
                }
                unsafe { *out_8__ = loc_8__; }
                unsafe { *response_owner = arena__.into_owner(); }
                sdk__::diag::ok_result()
            }
            36 => {
                let out_10__: *mut t__::C::logos_blockchain_Wallet_fund_tx_response_t = unsafe { *params[10].cast::<*mut t__::C::logos_blockchain_Wallet_fund_tx_response_t>() };
                if out_10__.is_null() { return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter"); }
                let req_res__: ::core::result::Result<sdk__::cbor::Value, ::std::string::String> = (|| -> ::core::result::Result<sdk__::cbor::Value, ::std::string::String> {
                    let mut entries__ = sdk__::convert::PartialMap::new(6);
                    let ptr__: *const t__::C::logos_blockchain_Key_t = unsafe { *params[0].cast::<*const t__::C::logos_blockchain_Key_t>() }; let ptr__ = sdk__::arena::present(ptr__)?; let v__ = unsafe { sdk__::convert::run_in(sdk__::convert::InFrame::new(c_in_logos_blockchain_Key_t, ptr__.cast(), 1))? }; entries__.entry("change_public_key", v__);
                    let lp__: *const t__::C::logos_blockchain_Key_t = unsafe { *params[1].cast::<*const t__::C::logos_blockchain_Key_t>() }; let lc__: usize = unsafe { *params[2].cast::<usize>() }; let n__ = sdk__::arena::counted(lp__, lc__)?; let mut xs__ = sdk__::convert::PartialArray::new(n__); for i__ in 0..n__ { let v__ = unsafe { sdk__::convert::run_in(sdk__::convert::InFrame::new(c_in_logos_blockchain_Key_t, lp__.add(i__).cast(), 2))? }; xs__.push(v__); } entries__.entry("funding_public_keys", xs__.finish());
                    let val__: u64 = unsafe { *params[3].cast::<u64>() }; entries__.entry("max_tx_fee", sdk__::cbor::Value::Uint(val__));
                    let lp__: *const t__::C::logos_blockchain_Op_t = unsafe { *params[4].cast::<*const t__::C::logos_blockchain_Op_t>() }; let lc__: usize = unsafe { *params[5].cast::<usize>() }; let n__ = sdk__::arena::counted(lp__, lc__)?; let mut xs__ = sdk__::convert::PartialArray::new(n__); for i__ in 0..n__ { let v__ = unsafe { sdk__::convert::run_in(sdk__::convert::InFrame::new(c_in_logos_blockchain_Op_t, lp__.add(i__).cast(), 2))? }; xs__.push(v__); } entries__.entry("ops", xs__.finish());
                    let pres__ = unsafe { *params[6].cast::<bool>() }; if pres__ { let val__: u64 = unsafe { *params[7].cast::<u64>() }; entries__.entry("priority_fee_percent", sdk__::cbor::Value::Uint(val__)); }
                    let pres__ = unsafe { *params[8].cast::<bool>() }; if pres__ { let ptr__: *const t__::C::logos_blockchain_Header_id_t = unsafe { *params[9].cast::<*const t__::C::logos_blockchain_Header_id_t>() }; let ptr__ = sdk__::arena::present(ptr__)?; let v__ = unsafe { sdk__::convert::run_in(sdk__::convert::InFrame::new(c_in_logos_blockchain_Header_id_t, ptr__.cast(), 1))? }; entries__.entry("tip", v__); }
                    ::core::result::Result::Ok(entries__.finish())
                })();
                let mut req_val__ = match req_res__ {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(e__) => return sdk__::diag::fail(sdk__::failure::ErrorCode::InvalidParams, &e__),
                };
                let req__ = match sdk__::provider::validate_request_value::<t__::blockchain::WalletFundTxRequest>(&mut req_val__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let resp__ = match instance.wallet_fund_tx(req__) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut resp_val__ = match sdk__::provider::response_to_checked_value::<t__::blockchain::WalletFundTxResponse>(&resp__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut arena__ = sdk__::arena::CallArena::new();
                let mut loc_10__: t__::C::logos_blockchain_Wallet_fund_tx_response_t = unsafe { ::core::mem::zeroed() };
                let out_res__: ::core::result::Result<(), ::std::string::String> = (|a__: &mut sdk__::arena::CallArena| -> ::core::result::Result<(), ::std::string::String> {
                    unsafe { sdk__::convert::run_out(a__, sdk__::convert::OutFrame::new(c_out_logos_blockchain_Wallet_fund_tx_response_t, &resp_val__, (&raw mut loc_10__).cast(), 0)) }
                })(&mut arena__);
                if false { sdk__::wipe::Wipe::wipe(&mut resp_val__); }
                if let ::core::result::Result::Err(e__) = out_res__ {
                    return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, &e__);
                }
                unsafe { *out_10__ = loc_10__; }
                unsafe { *response_owner = arena__.into_owner(); }
                sdk__::diag::ok_result()
            }
            37 => {
                let out_3__: *mut t__::C::logos_blockchain_Wallet_notes_response_t = unsafe { *params[3].cast::<*mut t__::C::logos_blockchain_Wallet_notes_response_t>() };
                if out_3__.is_null() { return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter"); }
                let req_res__: ::core::result::Result<sdk__::cbor::Value, ::std::string::String> = (|| -> ::core::result::Result<sdk__::cbor::Value, ::std::string::String> {
                    let mut entries__ = sdk__::convert::PartialMap::new(2);
                    let ptr__: *const t__::C::logos_blockchain_Key_t = unsafe { *params[0].cast::<*const t__::C::logos_blockchain_Key_t>() }; let ptr__ = sdk__::arena::present(ptr__)?; let v__ = unsafe { sdk__::convert::run_in(sdk__::convert::InFrame::new(c_in_logos_blockchain_Key_t, ptr__.cast(), 1))? }; entries__.entry("address", v__);
                    let pres__ = unsafe { *params[1].cast::<bool>() }; if pres__ { let ptr__: *const t__::C::logos_blockchain_Header_id_t = unsafe { *params[2].cast::<*const t__::C::logos_blockchain_Header_id_t>() }; let ptr__ = sdk__::arena::present(ptr__)?; let v__ = unsafe { sdk__::convert::run_in(sdk__::convert::InFrame::new(c_in_logos_blockchain_Header_id_t, ptr__.cast(), 1))? }; entries__.entry("tip", v__); }
                    ::core::result::Result::Ok(entries__.finish())
                })();
                let mut req_val__ = match req_res__ {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(e__) => return sdk__::diag::fail(sdk__::failure::ErrorCode::InvalidParams, &e__),
                };
                let req__ = match sdk__::provider::validate_request_value::<t__::blockchain::WalletNotesRequest>(&mut req_val__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let resp__ = match instance.wallet_notes(req__) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut resp_val__ = match sdk__::provider::response_to_checked_value::<t__::blockchain::WalletNotesResponse>(&resp__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut arena__ = sdk__::arena::CallArena::new();
                let mut loc_3__: t__::C::logos_blockchain_Wallet_notes_response_t = unsafe { ::core::mem::zeroed() };
                let out_res__: ::core::result::Result<(), ::std::string::String> = (|a__: &mut sdk__::arena::CallArena| -> ::core::result::Result<(), ::std::string::String> {
                    unsafe { sdk__::convert::run_out(a__, sdk__::convert::OutFrame::new(c_out_logos_blockchain_Wallet_notes_response_t, &resp_val__, (&raw mut loc_3__).cast(), 0)) }
                })(&mut arena__);
                if false { sdk__::wipe::Wipe::wipe(&mut resp_val__); }
                if let ::core::result::Result::Err(e__) = out_res__ {
                    return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, &e__);
                }
                unsafe { *out_3__ = loc_3__; }
                unsafe { *response_owner = arena__.into_owner(); }
                sdk__::diag::ok_result()
            }
            38 => {
                let out_0__: *mut t__::C::logos_lcn_NS_metrics_source_Collect_metrics_response_t = unsafe { *params[0].cast::<*mut t__::C::logos_lcn_NS_metrics_source_Collect_metrics_response_t>() };
                if out_0__.is_null() { return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter"); }
                let req_res__: ::core::result::Result<sdk__::cbor::Value, ::std::string::String> = (|| -> ::core::result::Result<sdk__::cbor::Value, ::std::string::String> {
                    ::core::result::Result::Ok(sdk__::cbor::Value::Map(::std::vec::Vec::new()))
                })();
                let mut req_val__ = match req_res__ {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(e__) => return sdk__::diag::fail(sdk__::failure::ErrorCode::InvalidParams, &e__),
                };
                let req__ = match sdk__::provider::validate_request_value::<t__::lcn::metrics_source::CollectMetricsRequest>(&mut req_val__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let resp__ = match instance.collect_metrics(req__) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut resp_val__ = match sdk__::provider::response_to_checked_value::<t__::lcn::metrics_source::CollectMetricsResponse>(&resp__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut arena__ = sdk__::arena::CallArena::new();
                let mut loc_0__: t__::C::logos_lcn_NS_metrics_source_Collect_metrics_response_t = unsafe { ::core::mem::zeroed() };
                let out_res__: ::core::result::Result<(), ::std::string::String> = (|a__: &mut sdk__::arena::CallArena| -> ::core::result::Result<(), ::std::string::String> {
                    unsafe { sdk__::convert::run_out(a__, sdk__::convert::OutFrame::new(c_out_logos_lcn_NS_metrics_source_Collect_metrics_response_t, &resp_val__, (&raw mut loc_0__).cast(), 0)) }
                })(&mut arena__);
                if false { sdk__::wipe::Wipe::wipe(&mut resp_val__); }
                if let ::core::result::Result::Err(e__) = out_res__ {
                    return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, &e__);
                }
                unsafe { *out_0__ = loc_0__; }
                unsafe { *response_owner = arena__.into_owner(); }
                sdk__::diag::ok_result()
            }
            39 => {
                let out_0__: *mut t__::C::logos_lcn_NS_metrics_source_Collect_open_metrics_text_response_t = unsafe { *params[0].cast::<*mut t__::C::logos_lcn_NS_metrics_source_Collect_open_metrics_text_response_t>() };
                if out_0__.is_null() { return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter"); }
                let req_res__: ::core::result::Result<sdk__::cbor::Value, ::std::string::String> = (|| -> ::core::result::Result<sdk__::cbor::Value, ::std::string::String> {
                    ::core::result::Result::Ok(sdk__::cbor::Value::Map(::std::vec::Vec::new()))
                })();
                let mut req_val__ = match req_res__ {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(e__) => return sdk__::diag::fail(sdk__::failure::ErrorCode::InvalidParams, &e__),
                };
                let req__ = match sdk__::provider::validate_request_value::<t__::lcn::metrics_source::CollectOpenMetricsTextRequest>(&mut req_val__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let resp__ = match instance.collect_open_metrics_text(req__) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut resp_val__ = match sdk__::provider::response_to_checked_value::<t__::lcn::metrics_source::CollectOpenMetricsTextResponse>(&resp__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut arena__ = sdk__::arena::CallArena::new();
                let mut loc_0__: t__::C::logos_lcn_NS_metrics_source_Collect_open_metrics_text_response_t = unsafe { ::core::mem::zeroed() };
                let out_res__: ::core::result::Result<(), ::std::string::String> = (|a__: &mut sdk__::arena::CallArena| -> ::core::result::Result<(), ::std::string::String> {
                    unsafe { sdk__::convert::run_out(a__, sdk__::convert::OutFrame::new(c_out_logos_lcn_NS_metrics_source_Collect_open_metrics_text_response_t, &resp_val__, (&raw mut loc_0__).cast(), 0)) }
                })(&mut arena__);
                if false { sdk__::wipe::Wipe::wipe(&mut resp_val__); }
                if let ::core::result::Result::Err(e__) = out_res__ {
                    return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, &e__);
                }
                unsafe { *out_0__ = loc_0__; }
                unsafe { *response_owner = arena__.into_owner(); }
                sdk__::diag::ok_result()
            }
            _ => sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "unknown typed method index"),
        }
    }
}

/// Confined-mode runtime bridge for `logos_sdk::async_provider::ConfinedHooks<ConfinedRuntime<M>>`.
pub struct ConfinedRuntime<M>(::std::rc::Rc<M>);

#[rustfmt::skip]
impl<M: ConfinedProvider> sdk__::async_provider::ConfinedRuntime for ConfinedRuntime<M> {
    const HAS_EVENTS: bool = true;
    const ACCEPTS_ADMISSION_REFERENCE: bool = false;
    const CONFIG_ROOTS: ::core::option::Option<sdk__::provider::ConfigurationRoots> = ::core::option::Option::Some(t__::configuration::ROOTS);
    const CONFIG_LIVE: bool = false;

    fn init(mut init: sdk__::async_provider::ConfinedModuleInit) -> ::core::result::Result<Self, sdk__::failure::Failure> {
        let raw__ = init.configuration.as_deref().ok_or_else(|| sdk__::failure::Failure::new(sdk__::failure::ErrorCode::InvalidParams, "the module declares a configuration"))?;
        let (cfg__, rev__) = sdk__::provider::check_configuration_input::<t__::configuration::blockchain_config::Root>(raw__, &t__::configuration::ROOTS)?;
        init.configuration_revision = ::core::option::Option::Some(rev__);
        M::init(init, cfg__).map(|m__| ConfinedRuntime(::std::rc::Rc::new(m__)))
    }

    fn destroy(&self) { self.0.destroy(); }

    fn dispatch_async(self: ::std::rc::Rc<Self>, method: ::std::string::String, params: ::std::vec::Vec<u8>, inv: sdk__::async_provider::Invocation) -> ::std::pin::Pin<::std::boxed::Box<dyn ::core::future::Future<Output = ::core::result::Result<(::std::vec::Vec<u8>, bool), sdk__::failure::Failure>> + 'static>> {
        ::std::boxed::Box::pin(async move {
            match method.as_str() {
                "add_placed_key" => {
                    let req__ = sdk__::provider::decode_request::<t__::blockchain::AddPlacedKeyRequest>(&params, false)?;
                    let resp__ = M::add_placed_key(::std::rc::Rc::clone(&self.0), inv, req__).await?;
                    let bytes__ = sdk__::provider::encode_checked_response::<t__::blockchain::AddPlacedKeyResponse>(&resp__, false)?;
                    ::core::result::Result::Ok((bytes__, false))
                }
                "balance" => {
                    let req__ = sdk__::provider::decode_request::<t__::blockchain::BalanceRequest>(&params, false)?;
                    let resp__ = M::balance(::std::rc::Rc::clone(&self.0), inv, req__).await?;
                    let bytes__ = sdk__::provider::encode_checked_response::<t__::blockchain::BalanceResponse>(&resp__, false)?;
                    ::core::result::Result::Ok((bytes__, false))
                }
                "blend_info" => {
                    let req__ = sdk__::provider::decode_request::<t__::blockchain::BlendInfoRequest>(&params, false)?;
                    let resp__ = M::blend_info(::std::rc::Rc::clone(&self.0), inv, req__).await?;
                    let bytes__ = sdk__::provider::encode_checked_response::<t__::blockchain::BlendInfoResponse>(&resp__, false)?;
                    ::core::result::Result::Ok((bytes__, false))
                }
                "blend_join_as_core_node" => {
                    let req__ = sdk__::provider::decode_request::<t__::blockchain::BlendJoinAsCoreNodeRequest>(&params, false)?;
                    let resp__ = M::blend_join_as_core_node(::std::rc::Rc::clone(&self.0), inv, req__).await?;
                    let bytes__ = sdk__::provider::encode_checked_response::<t__::blockchain::BlendJoinAsCoreNodeResponse>(&resp__, false)?;
                    ::core::result::Result::Ok((bytes__, false))
                }
                "blend_requirements" => {
                    let req__ = sdk__::provider::decode_request::<t__::blockchain::BlendRequirementsRequest>(&params, false)?;
                    let resp__ = M::blend_requirements(::std::rc::Rc::clone(&self.0), inv, req__).await?;
                    let bytes__ = sdk__::provider::encode_checked_response::<t__::blockchain::BlendRequirementsResponse>(&resp__, false)?;
                    ::core::result::Result::Ok((bytes__, false))
                }
                "blend_rewards" => {
                    let req__ = sdk__::provider::decode_request::<t__::blockchain::BlendRewardsRequest>(&params, false)?;
                    let resp__ = M::blend_rewards(::std::rc::Rc::clone(&self.0), inv, req__).await?;
                    let bytes__ = sdk__::provider::encode_checked_response::<t__::blockchain::BlendRewardsResponse>(&resp__, false)?;
                    ::core::result::Result::Ok((bytes__, false))
                }
                "blend_status" => {
                    let req__ = sdk__::provider::decode_request::<t__::blockchain::BlendStatusRequest>(&params, false)?;
                    let resp__ = M::blend_status(::std::rc::Rc::clone(&self.0), inv, req__).await?;
                    let bytes__ = sdk__::provider::encode_checked_response::<t__::blockchain::BlendStatusResponse>(&resp__, false)?;
                    ::core::result::Result::Ok((bytes__, false))
                }
                "blend_withdraw" => {
                    let req__ = sdk__::provider::decode_request::<t__::blockchain::BlendWithdrawRequest>(&params, false)?;
                    let resp__ = M::blend_withdraw(::std::rc::Rc::clone(&self.0), inv, req__).await?;
                    let bytes__ = sdk__::provider::encode_checked_response::<t__::blockchain::BlendWithdrawResponse>(&resp__, false)?;
                    ::core::result::Result::Ok((bytes__, false))
                }
                "block" => {
                    let req__ = sdk__::provider::decode_request::<t__::blockchain::BlockRequest>(&params, false)?;
                    let resp__ = M::block(::std::rc::Rc::clone(&self.0), inv, req__).await?;
                    let bytes__ = sdk__::provider::encode_checked_response::<t__::blockchain::BlockResponse>(&resp__, false)?;
                    ::core::result::Result::Ok((bytes__, false))
                }
                "block_events" => {
                    let req__ = sdk__::provider::decode_request::<t__::blockchain::BlockEventsRequest>(&params, false)?;
                    let resp__ = M::block_events(::std::rc::Rc::clone(&self.0), inv, req__).await?;
                    let bytes__ = sdk__::provider::encode_checked_response::<t__::blockchain::BlockEventsResponse>(&resp__, false)?;
                    ::core::result::Result::Ok((bytes__, false))
                }
                "blocks" => {
                    let req__ = sdk__::provider::decode_request::<t__::blockchain::BlocksRequest>(&params, false)?;
                    let resp__ = M::blocks(::std::rc::Rc::clone(&self.0), inv, req__).await?;
                    let bytes__ = sdk__::provider::encode_checked_response::<t__::blockchain::BlocksResponse>(&resp__, false)?;
                    ::core::result::Result::Ok((bytes__, false))
                }
                "channel_deposit" => {
                    let req__ = sdk__::provider::decode_request::<t__::blockchain::ChannelDepositRequest>(&params, false)?;
                    let resp__ = M::channel_deposit(::std::rc::Rc::clone(&self.0), inv, req__).await?;
                    let bytes__ = sdk__::provider::encode_checked_response::<t__::blockchain::ChannelDepositResponse>(&resp__, false)?;
                    ::core::result::Result::Ok((bytes__, false))
                }
                "channel_deposit_with_notes" => {
                    let req__ = sdk__::provider::decode_request::<t__::blockchain::ChannelDepositWithNotesRequest>(&params, false)?;
                    let resp__ = M::channel_deposit_with_notes(::std::rc::Rc::clone(&self.0), inv, req__).await?;
                    let bytes__ = sdk__::provider::encode_checked_response::<t__::blockchain::ChannelDepositWithNotesResponse>(&resp__, false)?;
                    ::core::result::Result::Ok((bytes__, false))
                }
                "channel_state" => {
                    let req__ = sdk__::provider::decode_request::<t__::blockchain::ChannelStateRequest>(&params, false)?;
                    let resp__ = M::channel_state(::std::rc::Rc::clone(&self.0), inv, req__).await?;
                    let bytes__ = sdk__::provider::encode_checked_response::<t__::blockchain::ChannelStateResponse>(&resp__, false)?;
                    ::core::result::Result::Ok((bytes__, false))
                }
                "claimable_vouchers" => {
                    let req__ = sdk__::provider::decode_request::<t__::blockchain::ClaimableVouchersRequest>(&params, false)?;
                    let resp__ = M::claimable_vouchers(::std::rc::Rc::clone(&self.0), inv, req__).await?;
                    let bytes__ = sdk__::provider::encode_checked_response::<t__::blockchain::ClaimableVouchersResponse>(&resp__, false)?;
                    ::core::result::Result::Ok((bytes__, false))
                }
                "collect_metrics" => {
                    let req__ = sdk__::provider::decode_request::<t__::lcn::metrics_source::CollectMetricsRequest>(&params, false)?;
                    let resp__ = M::collect_metrics(::std::rc::Rc::clone(&self.0), inv, req__).await?;
                    let bytes__ = sdk__::provider::encode_checked_response::<t__::lcn::metrics_source::CollectMetricsResponse>(&resp__, false)?;
                    ::core::result::Result::Ok((bytes__, false))
                }
                "collect_open_metrics_text" => {
                    let req__ = sdk__::provider::decode_request::<t__::lcn::metrics_source::CollectOpenMetricsTextRequest>(&params, false)?;
                    let resp__ = M::collect_open_metrics_text(::std::rc::Rc::clone(&self.0), inv, req__).await?;
                    let bytes__ = sdk__::provider::encode_checked_response::<t__::lcn::metrics_source::CollectOpenMetricsTextResponse>(&resp__, false)?;
                    ::core::result::Result::Ok((bytes__, false))
                }
                "cryptarchia_info" => {
                    let req__ = sdk__::provider::decode_request::<t__::blockchain::CryptarchiaInfoRequest>(&params, false)?;
                    let resp__ = M::cryptarchia_info(::std::rc::Rc::clone(&self.0), inv, req__).await?;
                    let bytes__ = sdk__::provider::encode_checked_response::<t__::blockchain::CryptarchiaInfoResponse>(&resp__, false)?;
                    ::core::result::Result::Ok((bytes__, false))
                }
                "deployment_info" => {
                    let req__ = sdk__::provider::decode_request::<t__::blockchain::DeploymentInfoRequest>(&params, false)?;
                    let resp__ = M::deployment_info(::std::rc::Rc::clone(&self.0), inv, req__).await?;
                    let bytes__ = sdk__::provider::encode_checked_response::<t__::blockchain::DeploymentInfoResponse>(&resp__, false)?;
                    ::core::result::Result::Ok((bytes__, false))
                }
                "fork_digest" => {
                    let req__ = sdk__::provider::decode_request::<t__::blockchain::ForkDigestRequest>(&params, false)?;
                    let resp__ = M::fork_digest(::std::rc::Rc::clone(&self.0), inv, req__).await?;
                    let bytes__ = sdk__::provider::encode_checked_response::<t__::blockchain::ForkDigestResponse>(&resp__, false)?;
                    ::core::result::Result::Ok((bytes__, false))
                }
                "generate_key" => {
                    let req__ = sdk__::provider::decode_request::<t__::blockchain::GenerateKeyRequest>(&params, false)?;
                    let resp__ = M::generate_key(::std::rc::Rc::clone(&self.0), inv, req__).await?;
                    let bytes__ = sdk__::provider::encode_checked_response::<t__::blockchain::GenerateKeyResponse>(&resp__, false)?;
                    ::core::result::Result::Ok((bytes__, false))
                }
                "known_addresses" => {
                    let req__ = sdk__::provider::decode_request::<t__::blockchain::KnownAddressesRequest>(&params, false)?;
                    let resp__ = M::known_addresses(::std::rc::Rc::clone(&self.0), inv, req__).await?;
                    let bytes__ = sdk__::provider::encode_checked_response::<t__::blockchain::KnownAddressesResponse>(&resp__, false)?;
                    ::core::result::Result::Ok((bytes__, false))
                }
                "leader_aged_notes" => {
                    let req__ = sdk__::provider::decode_request::<t__::blockchain::LeaderAgedNotesRequest>(&params, false)?;
                    let resp__ = M::leader_aged_notes(::std::rc::Rc::clone(&self.0), inv, req__).await?;
                    let bytes__ = sdk__::provider::encode_checked_response::<t__::blockchain::LeaderAgedNotesResponse>(&resp__, false)?;
                    ::core::result::Result::Ok((bytes__, false))
                }
                "leader_claim" => {
                    let req__ = sdk__::provider::decode_request::<t__::blockchain::LeaderClaimRequest>(&params, false)?;
                    let resp__ = M::leader_claim(::std::rc::Rc::clone(&self.0), inv, req__).await?;
                    let bytes__ = sdk__::provider::encode_checked_response::<t__::blockchain::LeaderClaimResponse>(&resp__, false)?;
                    ::core::result::Result::Ok((bytes__, false))
                }
                "network_info" => {
                    let req__ = sdk__::provider::decode_request::<t__::blockchain::NetworkInfoRequest>(&params, false)?;
                    let resp__ = M::network_info(::std::rc::Rc::clone(&self.0), inv, req__).await?;
                    let bytes__ = sdk__::provider::encode_checked_response::<t__::blockchain::NetworkInfoResponse>(&resp__, false)?;
                    ::core::result::Result::Ok((bytes__, false))
                }
                "node_info" => {
                    let req__ = sdk__::provider::decode_request::<t__::blockchain::NodeInfoRequest>(&params, false)?;
                    let resp__ = M::node_info(::std::rc::Rc::clone(&self.0), inv, req__).await?;
                    let bytes__ = sdk__::provider::encode_checked_response::<t__::blockchain::NodeInfoResponse>(&resp__, false)?;
                    ::core::result::Result::Ok((bytes__, false))
                }
                "open_metrics" => {
                    let req__ = sdk__::provider::decode_request::<t__::blockchain::OpenMetricsRequest>(&params, false)?;
                    let resp__ = M::open_metrics(::std::rc::Rc::clone(&self.0), inv, req__).await?;
                    let bytes__ = sdk__::provider::encode_checked_response::<t__::blockchain::OpenMetricsResponse>(&resp__, false)?;
                    ::core::result::Result::Ok((bytes__, false))
                }
                "participation_data" => {
                    let req__ = sdk__::provider::decode_request::<t__::blockchain::ParticipationDataRequest>(&params, false)?;
                    let resp__ = M::participation_data(::std::rc::Rc::clone(&self.0), inv, req__).await?;
                    let bytes__ = sdk__::provider::encode_checked_response::<t__::blockchain::ParticipationDataResponse>(&resp__, false)?;
                    ::core::result::Result::Ok((bytes__, false))
                }
                "pow_claim" => {
                    let req__ = sdk__::provider::decode_request::<t__::blockchain::PowClaimRequest>(&params, false)?;
                    let resp__ = M::pow_claim(::std::rc::Rc::clone(&self.0), inv, req__).await?;
                    let bytes__ = sdk__::provider::encode_checked_response::<t__::blockchain::PowClaimResponse>(&resp__, false)?;
                    ::core::result::Result::Ok((bytes__, false))
                }
                "pow_claimable_rewards" => {
                    let req__ = sdk__::provider::decode_request::<t__::blockchain::PowClaimableRewardsRequest>(&params, false)?;
                    let resp__ = M::pow_claimable_rewards(::std::rc::Rc::clone(&self.0), inv, req__).await?;
                    let bytes__ = sdk__::provider::encode_checked_response::<t__::blockchain::PowClaimableRewardsResponse>(&resp__, false)?;
                    ::core::result::Result::Ok((bytes__, false))
                }
                "pow_start_mining" => {
                    let req__ = sdk__::provider::decode_request::<t__::blockchain::PowStartMiningRequest>(&params, false)?;
                    let resp__ = M::pow_start_mining(::std::rc::Rc::clone(&self.0), inv, req__).await?;
                    let bytes__ = sdk__::provider::encode_checked_response::<t__::blockchain::PowStartMiningResponse>(&resp__, false)?;
                    ::core::result::Result::Ok((bytes__, false))
                }
                "pow_status" => {
                    let req__ = sdk__::provider::decode_request::<t__::blockchain::PowStatusRequest>(&params, false)?;
                    let resp__ = M::pow_status(::std::rc::Rc::clone(&self.0), inv, req__).await?;
                    let bytes__ = sdk__::provider::encode_checked_response::<t__::blockchain::PowStatusResponse>(&resp__, false)?;
                    ::core::result::Result::Ok((bytes__, false))
                }
                "pow_stop_mining" => {
                    let req__ = sdk__::provider::decode_request::<t__::blockchain::PowStopMiningRequest>(&params, false)?;
                    let resp__ = M::pow_stop_mining(::std::rc::Rc::clone(&self.0), inv, req__).await?;
                    let bytes__ = sdk__::provider::encode_checked_response::<t__::blockchain::PowStopMiningResponse>(&resp__, false)?;
                    ::core::result::Result::Ok((bytes__, false))
                }
                "spend_status" => {
                    let req__ = sdk__::provider::decode_request::<t__::blockchain::SpendStatusRequest>(&params, false)?;
                    let resp__ = M::spend_status(::std::rc::Rc::clone(&self.0), inv, req__).await?;
                    let bytes__ = sdk__::provider::encode_checked_response::<t__::blockchain::SpendStatusResponse>(&resp__, false)?;
                    ::core::result::Result::Ok((bytes__, false))
                }
                "submit_signed_transaction" => {
                    let req__ = sdk__::provider::decode_request::<t__::blockchain::SubmitSignedTransactionRequest>(&params, false)?;
                    let resp__ = M::submit_signed_transaction(::std::rc::Rc::clone(&self.0), inv, req__).await?;
                    let bytes__ = sdk__::provider::encode_checked_response::<t__::blockchain::SubmitSignedTransactionResponse>(&resp__, false)?;
                    ::core::result::Result::Ok((bytes__, false))
                }
                "time_info" => {
                    let req__ = sdk__::provider::decode_request::<t__::blockchain::TimeInfoRequest>(&params, false)?;
                    let resp__ = M::time_info(::std::rc::Rc::clone(&self.0), inv, req__).await?;
                    let bytes__ = sdk__::provider::encode_checked_response::<t__::blockchain::TimeInfoResponse>(&resp__, false)?;
                    ::core::result::Result::Ok((bytes__, false))
                }
                "transaction" => {
                    let req__ = sdk__::provider::decode_request::<t__::blockchain::TransactionRequest>(&params, false)?;
                    let resp__ = M::transaction(::std::rc::Rc::clone(&self.0), inv, req__).await?;
                    let bytes__ = sdk__::provider::encode_checked_response::<t__::blockchain::TransactionResponse>(&resp__, false)?;
                    ::core::result::Result::Ok((bytes__, false))
                }
                "transfer_funds" => {
                    let req__ = sdk__::provider::decode_request::<t__::blockchain::TransferFundsRequest>(&params, false)?;
                    let resp__ = M::transfer_funds(::std::rc::Rc::clone(&self.0), inv, req__).await?;
                    let bytes__ = sdk__::provider::encode_checked_response::<t__::blockchain::TransferFundsResponse>(&resp__, false)?;
                    ::core::result::Result::Ok((bytes__, false))
                }
                "wallet_fund_tx" => {
                    let req__ = sdk__::provider::decode_request::<t__::blockchain::WalletFundTxRequest>(&params, false)?;
                    let resp__ = M::wallet_fund_tx(::std::rc::Rc::clone(&self.0), inv, req__).await?;
                    let bytes__ = sdk__::provider::encode_checked_response::<t__::blockchain::WalletFundTxResponse>(&resp__, false)?;
                    ::core::result::Result::Ok((bytes__, false))
                }
                "wallet_notes" => {
                    let req__ = sdk__::provider::decode_request::<t__::blockchain::WalletNotesRequest>(&params, false)?;
                    let resp__ = M::wallet_notes(::std::rc::Rc::clone(&self.0), inv, req__).await?;
                    let bytes__ = sdk__::provider::encode_checked_response::<t__::blockchain::WalletNotesResponse>(&resp__, false)?;
                    ::core::result::Result::Ok((bytes__, false))
                }
                _ => ::core::result::Result::Err(sdk__::failure::Failure::new(sdk__::failure::ErrorCode::MethodNotFound, ::std::format!("unknown method {method}"))),
            }
        })
    }

    unsafe fn call_typed(self: ::std::rc::Rc<Self>, method: usize, inv: sdk__::async_provider::Invocation, response_owner: *mut sdk__::abi::LogosResponseOwner, params: &[*const ::core::ffi::c_void]) -> ::std::pin::Pin<::std::boxed::Box<dyn ::core::future::Future<Output = sdk__::abi::LogosResult> + 'static>> {
        match method {
            0 => {
                let out_2__: *mut t__::C::logos_blockchain_Add_placed_key_response_t = unsafe { *params[2].cast::<*mut t__::C::logos_blockchain_Add_placed_key_response_t>() };
                if out_2__.is_null() { return ::std::boxed::Box::pin(async { sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter") }); }
                let req_res__: ::core::result::Result<sdk__::cbor::Value, ::std::string::String> = (|| -> ::core::result::Result<sdk__::cbor::Value, ::std::string::String> {
                    let mut entries__ = sdk__::convert::PartialMap::new(2);
                    let ptr__: *const t__::C::logos_blockchain_Key_type_t = unsafe { *params[0].cast::<*const t__::C::logos_blockchain_Key_type_t>() }; let ptr__ = sdk__::arena::present(ptr__)?; let v__ = unsafe { sdk__::convert::run_in(sdk__::convert::InFrame::new(c_in_logos_blockchain_Key_type_t, ptr__.cast(), 1))? }; entries__.entry("key_type", v__);
                    let val__: t__::C::logos_blockchain_Key_title_t = unsafe { *params[1].cast::<t__::C::logos_blockchain_Key_title_t>() }; entries__.entry("title", unsafe { sdk__::arena::in_text(val__)? });
                    ::core::result::Result::Ok(entries__.finish())
                })();
                let mut req_val__ = match req_res__ {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(e__) => return ::std::boxed::Box::pin(async move { sdk__::diag::fail(sdk__::failure::ErrorCode::InvalidParams, &e__) }),
                };
                let req__ = match sdk__::provider::validate_request_value::<t__::blockchain::AddPlacedKeyRequest>(&mut req_val__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return ::std::boxed::Box::pin(async move { sdk__::diag::failure_result(&f__) }),
                };
                let owner_addr__ = response_owner as usize;
                let out_2_addr__ = out_2__ as usize;
                let m__ = ::std::rc::Rc::clone(&self.0);
                let live__ = inv.clone();
                ::std::boxed::Box::pin(async move {
                let resp__ = match M::add_placed_key(m__, inv, req__).await {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut resp_val__ = match sdk__::provider::response_to_checked_value::<t__::blockchain::AddPlacedKeyResponse>(&resp__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut arena__ = sdk__::arena::CallArena::new();
                let mut loc_2__: t__::C::logos_blockchain_Add_placed_key_response_t = unsafe { ::core::mem::zeroed() };
                let out_res__: ::core::result::Result<(), ::std::string::String> = (|a__: &mut sdk__::arena::CallArena| -> ::core::result::Result<(), ::std::string::String> {
                    unsafe { sdk__::convert::run_out(a__, sdk__::convert::OutFrame::new(c_out_logos_blockchain_Add_placed_key_response_t, &resp_val__, (&raw mut loc_2__).cast(), 0)) }
                })(&mut arena__);
                if false { sdk__::wipe::Wipe::wipe(&mut resp_val__); }
                if let ::core::result::Result::Err(e__) = out_res__ {
                    return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, &e__);
                }
                if let ::core::result::Result::Err(f__) = live__.check_instance() { return sdk__::diag::failure_result(&f__); }
                unsafe { *(out_2_addr__ as *mut t__::C::logos_blockchain_Add_placed_key_response_t) = loc_2__; }
                unsafe { *(owner_addr__ as *mut sdk__::abi::LogosResponseOwner) = arena__.into_owner(); }
                sdk__::diag::ok_result()
                })
            }
            1 => {
                let out_3__: *mut t__::C::logos_blockchain_Balance_response_t = unsafe { *params[3].cast::<*mut t__::C::logos_blockchain_Balance_response_t>() };
                if out_3__.is_null() { return ::std::boxed::Box::pin(async { sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter") }); }
                let req_res__: ::core::result::Result<sdk__::cbor::Value, ::std::string::String> = (|| -> ::core::result::Result<sdk__::cbor::Value, ::std::string::String> {
                    let mut entries__ = sdk__::convert::PartialMap::new(2);
                    let ptr__: *const t__::C::logos_blockchain_Key_t = unsafe { *params[0].cast::<*const t__::C::logos_blockchain_Key_t>() }; let ptr__ = sdk__::arena::present(ptr__)?; let v__ = unsafe { sdk__::convert::run_in(sdk__::convert::InFrame::new(c_in_logos_blockchain_Key_t, ptr__.cast(), 1))? }; entries__.entry("address", v__);
                    let pres__ = unsafe { *params[1].cast::<bool>() }; if pres__ { let ptr__: *const t__::C::logos_blockchain_Header_id_t = unsafe { *params[2].cast::<*const t__::C::logos_blockchain_Header_id_t>() }; let ptr__ = sdk__::arena::present(ptr__)?; let v__ = unsafe { sdk__::convert::run_in(sdk__::convert::InFrame::new(c_in_logos_blockchain_Header_id_t, ptr__.cast(), 1))? }; entries__.entry("tip", v__); }
                    ::core::result::Result::Ok(entries__.finish())
                })();
                let mut req_val__ = match req_res__ {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(e__) => return ::std::boxed::Box::pin(async move { sdk__::diag::fail(sdk__::failure::ErrorCode::InvalidParams, &e__) }),
                };
                let req__ = match sdk__::provider::validate_request_value::<t__::blockchain::BalanceRequest>(&mut req_val__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return ::std::boxed::Box::pin(async move { sdk__::diag::failure_result(&f__) }),
                };
                let owner_addr__ = response_owner as usize;
                let out_3_addr__ = out_3__ as usize;
                let m__ = ::std::rc::Rc::clone(&self.0);
                let live__ = inv.clone();
                ::std::boxed::Box::pin(async move {
                let resp__ = match M::balance(m__, inv, req__).await {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut resp_val__ = match sdk__::provider::response_to_checked_value::<t__::blockchain::BalanceResponse>(&resp__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut arena__ = sdk__::arena::CallArena::new();
                let mut loc_3__: t__::C::logos_blockchain_Balance_response_t = unsafe { ::core::mem::zeroed() };
                let out_res__: ::core::result::Result<(), ::std::string::String> = (|a__: &mut sdk__::arena::CallArena| -> ::core::result::Result<(), ::std::string::String> {
                    unsafe { sdk__::convert::run_out(a__, sdk__::convert::OutFrame::new(c_out_logos_blockchain_Balance_response_t, &resp_val__, (&raw mut loc_3__).cast(), 0)) }
                })(&mut arena__);
                if false { sdk__::wipe::Wipe::wipe(&mut resp_val__); }
                if let ::core::result::Result::Err(e__) = out_res__ {
                    return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, &e__);
                }
                if let ::core::result::Result::Err(f__) = live__.check_instance() { return sdk__::diag::failure_result(&f__); }
                unsafe { *(out_3_addr__ as *mut t__::C::logos_blockchain_Balance_response_t) = loc_3__; }
                unsafe { *(owner_addr__ as *mut sdk__::abi::LogosResponseOwner) = arena__.into_owner(); }
                sdk__::diag::ok_result()
                })
            }
            2 => {
                let out_0__: *mut t__::C::logos_blockchain_Blend_info_response_t = unsafe { *params[0].cast::<*mut t__::C::logos_blockchain_Blend_info_response_t>() };
                if out_0__.is_null() { return ::std::boxed::Box::pin(async { sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter") }); }
                let req_res__: ::core::result::Result<sdk__::cbor::Value, ::std::string::String> = (|| -> ::core::result::Result<sdk__::cbor::Value, ::std::string::String> {
                    ::core::result::Result::Ok(sdk__::cbor::Value::Map(::std::vec::Vec::new()))
                })();
                let mut req_val__ = match req_res__ {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(e__) => return ::std::boxed::Box::pin(async move { sdk__::diag::fail(sdk__::failure::ErrorCode::InvalidParams, &e__) }),
                };
                let req__ = match sdk__::provider::validate_request_value::<t__::blockchain::BlendInfoRequest>(&mut req_val__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return ::std::boxed::Box::pin(async move { sdk__::diag::failure_result(&f__) }),
                };
                let owner_addr__ = response_owner as usize;
                let out_0_addr__ = out_0__ as usize;
                let m__ = ::std::rc::Rc::clone(&self.0);
                let live__ = inv.clone();
                ::std::boxed::Box::pin(async move {
                let resp__ = match M::blend_info(m__, inv, req__).await {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut resp_val__ = match sdk__::provider::response_to_checked_value::<t__::blockchain::BlendInfoResponse>(&resp__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut arena__ = sdk__::arena::CallArena::new();
                let mut loc_0__: t__::C::logos_blockchain_Blend_info_response_t = unsafe { ::core::mem::zeroed() };
                let out_res__: ::core::result::Result<(), ::std::string::String> = (|a__: &mut sdk__::arena::CallArena| -> ::core::result::Result<(), ::std::string::String> {
                    unsafe { sdk__::convert::run_out(a__, sdk__::convert::OutFrame::new(c_out_logos_blockchain_Blend_info_response_t, &resp_val__, (&raw mut loc_0__).cast(), 0)) }
                })(&mut arena__);
                if false { sdk__::wipe::Wipe::wipe(&mut resp_val__); }
                if let ::core::result::Result::Err(e__) = out_res__ {
                    return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, &e__);
                }
                if let ::core::result::Result::Err(f__) = live__.check_instance() { return sdk__::diag::failure_result(&f__); }
                unsafe { *(out_0_addr__ as *mut t__::C::logos_blockchain_Blend_info_response_t) = loc_0__; }
                unsafe { *(owner_addr__ as *mut sdk__::abi::LogosResponseOwner) = arena__.into_owner(); }
                sdk__::diag::ok_result()
                })
            }
            3 => {
                let out_4__: *mut t__::C::logos_blockchain_Blend_join_as_core_node_response_t = unsafe { *params[4].cast::<*mut t__::C::logos_blockchain_Blend_join_as_core_node_response_t>() };
                if out_4__.is_null() { return ::std::boxed::Box::pin(async { sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter") }); }
                let req_res__: ::core::result::Result<sdk__::cbor::Value, ::std::string::String> = (|| -> ::core::result::Result<sdk__::cbor::Value, ::std::string::String> {
                    let mut entries__ = sdk__::convert::PartialMap::new(3);
                    let val__: t__::C::logos_tstr_size_1_512_t = unsafe { *params[0].cast::<t__::C::logos_tstr_size_1_512_t>() }; entries__.entry("locator", unsafe { sdk__::arena::in_text(val__)? });
                    let ptr__: *const t__::C::logos_blockchain_Request_id_t = unsafe { *params[1].cast::<*const t__::C::logos_blockchain_Request_id_t>() }; let ptr__ = sdk__::arena::present(ptr__)?; let v__ = unsafe { sdk__::convert::run_in(sdk__::convert::InFrame::new(c_in_logos_blockchain_Request_id_t, ptr__.cast(), 1))? }; entries__.entry("request_id", v__);
                    let pres__ = unsafe { *params[2].cast::<bool>() }; if pres__ { let ptr__: *const t__::C::logos_blockchain_Note_id_t = unsafe { *params[3].cast::<*const t__::C::logos_blockchain_Note_id_t>() }; let ptr__ = sdk__::arena::present(ptr__)?; let v__ = unsafe { sdk__::convert::run_in(sdk__::convert::InFrame::new(c_in_logos_blockchain_Note_id_t, ptr__.cast(), 1))? }; entries__.entry("service_note_id", v__); }
                    ::core::result::Result::Ok(entries__.finish())
                })();
                let mut req_val__ = match req_res__ {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(e__) => return ::std::boxed::Box::pin(async move { sdk__::diag::fail(sdk__::failure::ErrorCode::InvalidParams, &e__) }),
                };
                let req__ = match sdk__::provider::validate_request_value::<t__::blockchain::BlendJoinAsCoreNodeRequest>(&mut req_val__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return ::std::boxed::Box::pin(async move { sdk__::diag::failure_result(&f__) }),
                };
                let owner_addr__ = response_owner as usize;
                let out_4_addr__ = out_4__ as usize;
                let m__ = ::std::rc::Rc::clone(&self.0);
                let live__ = inv.clone();
                ::std::boxed::Box::pin(async move {
                let resp__ = match M::blend_join_as_core_node(m__, inv, req__).await {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut resp_val__ = match sdk__::provider::response_to_checked_value::<t__::blockchain::BlendJoinAsCoreNodeResponse>(&resp__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut arena__ = sdk__::arena::CallArena::new();
                let mut loc_4__: t__::C::logos_blockchain_Blend_join_as_core_node_response_t = unsafe { ::core::mem::zeroed() };
                let out_res__: ::core::result::Result<(), ::std::string::String> = (|a__: &mut sdk__::arena::CallArena| -> ::core::result::Result<(), ::std::string::String> {
                    unsafe { sdk__::convert::run_out(a__, sdk__::convert::OutFrame::new(c_out_logos_blockchain_Blend_join_as_core_node_response_t, &resp_val__, (&raw mut loc_4__).cast(), 0)) }
                })(&mut arena__);
                if false { sdk__::wipe::Wipe::wipe(&mut resp_val__); }
                if let ::core::result::Result::Err(e__) = out_res__ {
                    return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, &e__);
                }
                if let ::core::result::Result::Err(f__) = live__.check_instance() { return sdk__::diag::failure_result(&f__); }
                unsafe { *(out_4_addr__ as *mut t__::C::logos_blockchain_Blend_join_as_core_node_response_t) = loc_4__; }
                unsafe { *(owner_addr__ as *mut sdk__::abi::LogosResponseOwner) = arena__.into_owner(); }
                sdk__::diag::ok_result()
                })
            }
            4 => {
                let out_0__: *mut t__::C::logos_blockchain_Blend_requirements_response_t = unsafe { *params[0].cast::<*mut t__::C::logos_blockchain_Blend_requirements_response_t>() };
                if out_0__.is_null() { return ::std::boxed::Box::pin(async { sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter") }); }
                let req_res__: ::core::result::Result<sdk__::cbor::Value, ::std::string::String> = (|| -> ::core::result::Result<sdk__::cbor::Value, ::std::string::String> {
                    ::core::result::Result::Ok(sdk__::cbor::Value::Map(::std::vec::Vec::new()))
                })();
                let mut req_val__ = match req_res__ {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(e__) => return ::std::boxed::Box::pin(async move { sdk__::diag::fail(sdk__::failure::ErrorCode::InvalidParams, &e__) }),
                };
                let req__ = match sdk__::provider::validate_request_value::<t__::blockchain::BlendRequirementsRequest>(&mut req_val__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return ::std::boxed::Box::pin(async move { sdk__::diag::failure_result(&f__) }),
                };
                let owner_addr__ = response_owner as usize;
                let out_0_addr__ = out_0__ as usize;
                let m__ = ::std::rc::Rc::clone(&self.0);
                let live__ = inv.clone();
                ::std::boxed::Box::pin(async move {
                let resp__ = match M::blend_requirements(m__, inv, req__).await {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut resp_val__ = match sdk__::provider::response_to_checked_value::<t__::blockchain::BlendRequirementsResponse>(&resp__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut arena__ = sdk__::arena::CallArena::new();
                let mut loc_0__: t__::C::logos_blockchain_Blend_requirements_response_t = unsafe { ::core::mem::zeroed() };
                let out_res__: ::core::result::Result<(), ::std::string::String> = (|a__: &mut sdk__::arena::CallArena| -> ::core::result::Result<(), ::std::string::String> {
                    unsafe { sdk__::convert::run_out(a__, sdk__::convert::OutFrame::new(c_out_logos_blockchain_Blend_requirements_response_t, &resp_val__, (&raw mut loc_0__).cast(), 0)) }
                })(&mut arena__);
                if false { sdk__::wipe::Wipe::wipe(&mut resp_val__); }
                if let ::core::result::Result::Err(e__) = out_res__ {
                    return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, &e__);
                }
                if let ::core::result::Result::Err(f__) = live__.check_instance() { return sdk__::diag::failure_result(&f__); }
                unsafe { *(out_0_addr__ as *mut t__::C::logos_blockchain_Blend_requirements_response_t) = loc_0__; }
                unsafe { *(owner_addr__ as *mut sdk__::abi::LogosResponseOwner) = arena__.into_owner(); }
                sdk__::diag::ok_result()
                })
            }
            5 => {
                let out_0__: *mut t__::C::logos_blockchain_Blend_rewards_response_t = unsafe { *params[0].cast::<*mut t__::C::logos_blockchain_Blend_rewards_response_t>() };
                if out_0__.is_null() { return ::std::boxed::Box::pin(async { sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter") }); }
                let req_res__: ::core::result::Result<sdk__::cbor::Value, ::std::string::String> = (|| -> ::core::result::Result<sdk__::cbor::Value, ::std::string::String> {
                    ::core::result::Result::Ok(sdk__::cbor::Value::Map(::std::vec::Vec::new()))
                })();
                let mut req_val__ = match req_res__ {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(e__) => return ::std::boxed::Box::pin(async move { sdk__::diag::fail(sdk__::failure::ErrorCode::InvalidParams, &e__) }),
                };
                let req__ = match sdk__::provider::validate_request_value::<t__::blockchain::BlendRewardsRequest>(&mut req_val__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return ::std::boxed::Box::pin(async move { sdk__::diag::failure_result(&f__) }),
                };
                let owner_addr__ = response_owner as usize;
                let out_0_addr__ = out_0__ as usize;
                let m__ = ::std::rc::Rc::clone(&self.0);
                let live__ = inv.clone();
                ::std::boxed::Box::pin(async move {
                let resp__ = match M::blend_rewards(m__, inv, req__).await {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut resp_val__ = match sdk__::provider::response_to_checked_value::<t__::blockchain::BlendRewardsResponse>(&resp__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut arena__ = sdk__::arena::CallArena::new();
                let mut loc_0__: t__::C::logos_blockchain_Blend_rewards_response_t = unsafe { ::core::mem::zeroed() };
                let out_res__: ::core::result::Result<(), ::std::string::String> = (|a__: &mut sdk__::arena::CallArena| -> ::core::result::Result<(), ::std::string::String> {
                    unsafe { sdk__::convert::run_out(a__, sdk__::convert::OutFrame::new(c_out_logos_blockchain_Blend_rewards_response_t, &resp_val__, (&raw mut loc_0__).cast(), 0)) }
                })(&mut arena__);
                if false { sdk__::wipe::Wipe::wipe(&mut resp_val__); }
                if let ::core::result::Result::Err(e__) = out_res__ {
                    return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, &e__);
                }
                if let ::core::result::Result::Err(f__) = live__.check_instance() { return sdk__::diag::failure_result(&f__); }
                unsafe { *(out_0_addr__ as *mut t__::C::logos_blockchain_Blend_rewards_response_t) = loc_0__; }
                unsafe { *(owner_addr__ as *mut sdk__::abi::LogosResponseOwner) = arena__.into_owner(); }
                sdk__::diag::ok_result()
                })
            }
            6 => {
                let out_0__: *mut t__::C::logos_blockchain_Blend_status_response_t = unsafe { *params[0].cast::<*mut t__::C::logos_blockchain_Blend_status_response_t>() };
                if out_0__.is_null() { return ::std::boxed::Box::pin(async { sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter") }); }
                let req_res__: ::core::result::Result<sdk__::cbor::Value, ::std::string::String> = (|| -> ::core::result::Result<sdk__::cbor::Value, ::std::string::String> {
                    ::core::result::Result::Ok(sdk__::cbor::Value::Map(::std::vec::Vec::new()))
                })();
                let mut req_val__ = match req_res__ {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(e__) => return ::std::boxed::Box::pin(async move { sdk__::diag::fail(sdk__::failure::ErrorCode::InvalidParams, &e__) }),
                };
                let req__ = match sdk__::provider::validate_request_value::<t__::blockchain::BlendStatusRequest>(&mut req_val__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return ::std::boxed::Box::pin(async move { sdk__::diag::failure_result(&f__) }),
                };
                let owner_addr__ = response_owner as usize;
                let out_0_addr__ = out_0__ as usize;
                let m__ = ::std::rc::Rc::clone(&self.0);
                let live__ = inv.clone();
                ::std::boxed::Box::pin(async move {
                let resp__ = match M::blend_status(m__, inv, req__).await {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut resp_val__ = match sdk__::provider::response_to_checked_value::<t__::blockchain::BlendStatusResponse>(&resp__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut arena__ = sdk__::arena::CallArena::new();
                let mut loc_0__: t__::C::logos_blockchain_Blend_status_response_t = unsafe { ::core::mem::zeroed() };
                let out_res__: ::core::result::Result<(), ::std::string::String> = (|a__: &mut sdk__::arena::CallArena| -> ::core::result::Result<(), ::std::string::String> {
                    unsafe { sdk__::convert::run_out(a__, sdk__::convert::OutFrame::new(c_out_logos_blockchain_Blend_status_response_t, &resp_val__, (&raw mut loc_0__).cast(), 0)) }
                })(&mut arena__);
                if false { sdk__::wipe::Wipe::wipe(&mut resp_val__); }
                if let ::core::result::Result::Err(e__) = out_res__ {
                    return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, &e__);
                }
                if let ::core::result::Result::Err(f__) = live__.check_instance() { return sdk__::diag::failure_result(&f__); }
                unsafe { *(out_0_addr__ as *mut t__::C::logos_blockchain_Blend_status_response_t) = loc_0__; }
                unsafe { *(owner_addr__ as *mut sdk__::abi::LogosResponseOwner) = arena__.into_owner(); }
                sdk__::diag::ok_result()
                })
            }
            7 => {
                let out_1__: *mut t__::C::logos_blockchain_Blend_withdraw_response_t = unsafe { *params[1].cast::<*mut t__::C::logos_blockchain_Blend_withdraw_response_t>() };
                if out_1__.is_null() { return ::std::boxed::Box::pin(async { sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter") }); }
                let req_res__: ::core::result::Result<sdk__::cbor::Value, ::std::string::String> = (|| -> ::core::result::Result<sdk__::cbor::Value, ::std::string::String> {
                    let mut entries__ = sdk__::convert::PartialMap::new(1);
                    let ptr__: *const t__::C::logos_blockchain_Request_id_t = unsafe { *params[0].cast::<*const t__::C::logos_blockchain_Request_id_t>() }; let ptr__ = sdk__::arena::present(ptr__)?; let v__ = unsafe { sdk__::convert::run_in(sdk__::convert::InFrame::new(c_in_logos_blockchain_Request_id_t, ptr__.cast(), 1))? }; entries__.entry("request_id", v__);
                    ::core::result::Result::Ok(entries__.finish())
                })();
                let mut req_val__ = match req_res__ {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(e__) => return ::std::boxed::Box::pin(async move { sdk__::diag::fail(sdk__::failure::ErrorCode::InvalidParams, &e__) }),
                };
                let req__ = match sdk__::provider::validate_request_value::<t__::blockchain::BlendWithdrawRequest>(&mut req_val__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return ::std::boxed::Box::pin(async move { sdk__::diag::failure_result(&f__) }),
                };
                let owner_addr__ = response_owner as usize;
                let out_1_addr__ = out_1__ as usize;
                let m__ = ::std::rc::Rc::clone(&self.0);
                let live__ = inv.clone();
                ::std::boxed::Box::pin(async move {
                let resp__ = match M::blend_withdraw(m__, inv, req__).await {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut resp_val__ = match sdk__::provider::response_to_checked_value::<t__::blockchain::BlendWithdrawResponse>(&resp__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut arena__ = sdk__::arena::CallArena::new();
                let mut loc_1__: t__::C::logos_blockchain_Blend_withdraw_response_t = unsafe { ::core::mem::zeroed() };
                let out_res__: ::core::result::Result<(), ::std::string::String> = (|a__: &mut sdk__::arena::CallArena| -> ::core::result::Result<(), ::std::string::String> {
                    unsafe { sdk__::convert::run_out(a__, sdk__::convert::OutFrame::new(c_out_logos_blockchain_Blend_withdraw_response_t, &resp_val__, (&raw mut loc_1__).cast(), 0)) }
                })(&mut arena__);
                if false { sdk__::wipe::Wipe::wipe(&mut resp_val__); }
                if let ::core::result::Result::Err(e__) = out_res__ {
                    return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, &e__);
                }
                if let ::core::result::Result::Err(f__) = live__.check_instance() { return sdk__::diag::failure_result(&f__); }
                unsafe { *(out_1_addr__ as *mut t__::C::logos_blockchain_Blend_withdraw_response_t) = loc_1__; }
                unsafe { *(owner_addr__ as *mut sdk__::abi::LogosResponseOwner) = arena__.into_owner(); }
                sdk__::diag::ok_result()
                })
            }
            8 => {
                let out_1__: *mut t__::C::logos_blockchain_Block_response_t = unsafe { *params[1].cast::<*mut t__::C::logos_blockchain_Block_response_t>() };
                if out_1__.is_null() { return ::std::boxed::Box::pin(async { sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter") }); }
                let req_res__: ::core::result::Result<sdk__::cbor::Value, ::std::string::String> = (|| -> ::core::result::Result<sdk__::cbor::Value, ::std::string::String> {
                    let mut entries__ = sdk__::convert::PartialMap::new(1);
                    let ptr__: *const t__::C::logos_blockchain_Header_id_t = unsafe { *params[0].cast::<*const t__::C::logos_blockchain_Header_id_t>() }; let ptr__ = sdk__::arena::present(ptr__)?; let v__ = unsafe { sdk__::convert::run_in(sdk__::convert::InFrame::new(c_in_logos_blockchain_Header_id_t, ptr__.cast(), 1))? }; entries__.entry("header_id", v__);
                    ::core::result::Result::Ok(entries__.finish())
                })();
                let mut req_val__ = match req_res__ {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(e__) => return ::std::boxed::Box::pin(async move { sdk__::diag::fail(sdk__::failure::ErrorCode::InvalidParams, &e__) }),
                };
                let req__ = match sdk__::provider::validate_request_value::<t__::blockchain::BlockRequest>(&mut req_val__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return ::std::boxed::Box::pin(async move { sdk__::diag::failure_result(&f__) }),
                };
                let owner_addr__ = response_owner as usize;
                let out_1_addr__ = out_1__ as usize;
                let m__ = ::std::rc::Rc::clone(&self.0);
                let live__ = inv.clone();
                ::std::boxed::Box::pin(async move {
                let resp__ = match M::block(m__, inv, req__).await {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut resp_val__ = match sdk__::provider::response_to_checked_value::<t__::blockchain::BlockResponse>(&resp__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut arena__ = sdk__::arena::CallArena::new();
                let mut loc_1__: t__::C::logos_blockchain_Block_response_t = unsafe { ::core::mem::zeroed() };
                let out_res__: ::core::result::Result<(), ::std::string::String> = (|a__: &mut sdk__::arena::CallArena| -> ::core::result::Result<(), ::std::string::String> {
                    unsafe { sdk__::convert::run_out(a__, sdk__::convert::OutFrame::new(c_out_logos_blockchain_Block_response_t, &resp_val__, (&raw mut loc_1__).cast(), 0)) }
                })(&mut arena__);
                if false { sdk__::wipe::Wipe::wipe(&mut resp_val__); }
                if let ::core::result::Result::Err(e__) = out_res__ {
                    return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, &e__);
                }
                if let ::core::result::Result::Err(f__) = live__.check_instance() { return sdk__::diag::failure_result(&f__); }
                unsafe { *(out_1_addr__ as *mut t__::C::logos_blockchain_Block_response_t) = loc_1__; }
                unsafe { *(owner_addr__ as *mut sdk__::abi::LogosResponseOwner) = arena__.into_owner(); }
                sdk__::diag::ok_result()
                })
            }
            9 => {
                let out_1__: *mut t__::C::logos_blockchain_Block_events_response_t = unsafe { *params[1].cast::<*mut t__::C::logos_blockchain_Block_events_response_t>() };
                if out_1__.is_null() { return ::std::boxed::Box::pin(async { sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter") }); }
                let req_res__: ::core::result::Result<sdk__::cbor::Value, ::std::string::String> = (|| -> ::core::result::Result<sdk__::cbor::Value, ::std::string::String> {
                    let mut entries__ = sdk__::convert::PartialMap::new(1);
                    let ptr__: *const t__::C::logos_blockchain_Header_id_t = unsafe { *params[0].cast::<*const t__::C::logos_blockchain_Header_id_t>() }; let ptr__ = sdk__::arena::present(ptr__)?; let v__ = unsafe { sdk__::convert::run_in(sdk__::convert::InFrame::new(c_in_logos_blockchain_Header_id_t, ptr__.cast(), 1))? }; entries__.entry("header_id", v__);
                    ::core::result::Result::Ok(entries__.finish())
                })();
                let mut req_val__ = match req_res__ {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(e__) => return ::std::boxed::Box::pin(async move { sdk__::diag::fail(sdk__::failure::ErrorCode::InvalidParams, &e__) }),
                };
                let req__ = match sdk__::provider::validate_request_value::<t__::blockchain::BlockEventsRequest>(&mut req_val__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return ::std::boxed::Box::pin(async move { sdk__::diag::failure_result(&f__) }),
                };
                let owner_addr__ = response_owner as usize;
                let out_1_addr__ = out_1__ as usize;
                let m__ = ::std::rc::Rc::clone(&self.0);
                let live__ = inv.clone();
                ::std::boxed::Box::pin(async move {
                let resp__ = match M::block_events(m__, inv, req__).await {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut resp_val__ = match sdk__::provider::response_to_checked_value::<t__::blockchain::BlockEventsResponse>(&resp__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut arena__ = sdk__::arena::CallArena::new();
                let mut loc_1__: t__::C::logos_blockchain_Block_events_response_t = unsafe { ::core::mem::zeroed() };
                let out_res__: ::core::result::Result<(), ::std::string::String> = (|a__: &mut sdk__::arena::CallArena| -> ::core::result::Result<(), ::std::string::String> {
                    unsafe { sdk__::convert::run_out(a__, sdk__::convert::OutFrame::new(c_out_logos_blockchain_Block_events_response_t, &resp_val__, (&raw mut loc_1__).cast(), 0)) }
                })(&mut arena__);
                if false { sdk__::wipe::Wipe::wipe(&mut resp_val__); }
                if let ::core::result::Result::Err(e__) = out_res__ {
                    return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, &e__);
                }
                if let ::core::result::Result::Err(f__) = live__.check_instance() { return sdk__::diag::failure_result(&f__); }
                unsafe { *(out_1_addr__ as *mut t__::C::logos_blockchain_Block_events_response_t) = loc_1__; }
                unsafe { *(owner_addr__ as *mut sdk__::abi::LogosResponseOwner) = arena__.into_owner(); }
                sdk__::diag::ok_result()
                })
            }
            10 => {
                let out_2__: *mut t__::C::logos_blockchain_Blocks_response_t = unsafe { *params[2].cast::<*mut t__::C::logos_blockchain_Blocks_response_t>() };
                if out_2__.is_null() { return ::std::boxed::Box::pin(async { sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter") }); }
                let req_res__: ::core::result::Result<sdk__::cbor::Value, ::std::string::String> = (|| -> ::core::result::Result<sdk__::cbor::Value, ::std::string::String> {
                    let mut entries__ = sdk__::convert::PartialMap::new(2);
                    let val__: u64 = unsafe { *params[0].cast::<u64>() }; entries__.entry("from_slot", sdk__::cbor::Value::Uint(val__));
                    let val__: u64 = unsafe { *params[1].cast::<u64>() }; entries__.entry("to_slot", sdk__::cbor::Value::Uint(val__));
                    ::core::result::Result::Ok(entries__.finish())
                })();
                let mut req_val__ = match req_res__ {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(e__) => return ::std::boxed::Box::pin(async move { sdk__::diag::fail(sdk__::failure::ErrorCode::InvalidParams, &e__) }),
                };
                let req__ = match sdk__::provider::validate_request_value::<t__::blockchain::BlocksRequest>(&mut req_val__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return ::std::boxed::Box::pin(async move { sdk__::diag::failure_result(&f__) }),
                };
                let owner_addr__ = response_owner as usize;
                let out_2_addr__ = out_2__ as usize;
                let m__ = ::std::rc::Rc::clone(&self.0);
                let live__ = inv.clone();
                ::std::boxed::Box::pin(async move {
                let resp__ = match M::blocks(m__, inv, req__).await {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut resp_val__ = match sdk__::provider::response_to_checked_value::<t__::blockchain::BlocksResponse>(&resp__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut arena__ = sdk__::arena::CallArena::new();
                let mut loc_2__: t__::C::logos_blockchain_Blocks_response_t = unsafe { ::core::mem::zeroed() };
                let out_res__: ::core::result::Result<(), ::std::string::String> = (|a__: &mut sdk__::arena::CallArena| -> ::core::result::Result<(), ::std::string::String> {
                    unsafe { sdk__::convert::run_out(a__, sdk__::convert::OutFrame::new(c_out_logos_blockchain_Blocks_response_t, &resp_val__, (&raw mut loc_2__).cast(), 0)) }
                })(&mut arena__);
                if false { sdk__::wipe::Wipe::wipe(&mut resp_val__); }
                if let ::core::result::Result::Err(e__) = out_res__ {
                    return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, &e__);
                }
                if let ::core::result::Result::Err(f__) = live__.check_instance() { return sdk__::diag::failure_result(&f__); }
                unsafe { *(out_2_addr__ as *mut t__::C::logos_blockchain_Blocks_response_t) = loc_2__; }
                unsafe { *(owner_addr__ as *mut sdk__::abi::LogosResponseOwner) = arena__.into_owner(); }
                sdk__::diag::ok_result()
                })
            }
            11 => {
                let out_8__: *mut t__::C::logos_blockchain_Channel_deposit_response_t = unsafe { *params[8].cast::<*mut t__::C::logos_blockchain_Channel_deposit_response_t>() };
                if out_8__.is_null() { return ::std::boxed::Box::pin(async { sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter") }); }
                let req_res__: ::core::result::Result<sdk__::cbor::Value, ::std::string::String> = (|| -> ::core::result::Result<sdk__::cbor::Value, ::std::string::String> {
                    let mut entries__ = sdk__::convert::PartialMap::new(6);
                    let val__: u64 = unsafe { *params[0].cast::<u64>() }; entries__.entry("amount", sdk__::cbor::Value::Uint(val__));
                    let ptr__: *const t__::C::logos_blockchain_Hash_t = unsafe { *params[1].cast::<*const t__::C::logos_blockchain_Hash_t>() }; let ptr__ = sdk__::arena::present(ptr__)?; let v__ = unsafe { sdk__::convert::run_in(sdk__::convert::InFrame::new(c_in_logos_blockchain_Hash_t, ptr__.cast(), 1))? }; entries__.entry("channel_id", v__);
                    let ptr__: *const t__::C::logos_blockchain_Key_t = unsafe { *params[2].cast::<*const t__::C::logos_blockchain_Key_t>() }; let ptr__ = sdk__::arena::present(ptr__)?; let v__ = unsafe { sdk__::convert::run_in(sdk__::convert::InFrame::new(c_in_logos_blockchain_Key_t, ptr__.cast(), 1))? }; entries__.entry("funding_public_key", v__);
                    let bp__: t__::C::logos_bstr_size_0_1024_t = unsafe { *params[3].cast::<t__::C::logos_bstr_size_0_1024_t>() }; let bl__: usize = unsafe { *params[4].cast::<usize>() }; entries__.entry("metadata", unsafe { sdk__::arena::in_bytes(bp__, bl__)? });
                    let ptr__: *const t__::C::logos_blockchain_Request_id_t = unsafe { *params[5].cast::<*const t__::C::logos_blockchain_Request_id_t>() }; let ptr__ = sdk__::arena::present(ptr__)?; let v__ = unsafe { sdk__::convert::run_in(sdk__::convert::InFrame::new(c_in_logos_blockchain_Request_id_t, ptr__.cast(), 1))? }; entries__.entry("request_id", v__);
                    let pres__ = unsafe { *params[6].cast::<bool>() }; if pres__ { let ptr__: *const t__::C::logos_blockchain_Header_id_t = unsafe { *params[7].cast::<*const t__::C::logos_blockchain_Header_id_t>() }; let ptr__ = sdk__::arena::present(ptr__)?; let v__ = unsafe { sdk__::convert::run_in(sdk__::convert::InFrame::new(c_in_logos_blockchain_Header_id_t, ptr__.cast(), 1))? }; entries__.entry("tip", v__); }
                    ::core::result::Result::Ok(entries__.finish())
                })();
                let mut req_val__ = match req_res__ {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(e__) => return ::std::boxed::Box::pin(async move { sdk__::diag::fail(sdk__::failure::ErrorCode::InvalidParams, &e__) }),
                };
                let req__ = match sdk__::provider::validate_request_value::<t__::blockchain::ChannelDepositRequest>(&mut req_val__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return ::std::boxed::Box::pin(async move { sdk__::diag::failure_result(&f__) }),
                };
                let owner_addr__ = response_owner as usize;
                let out_8_addr__ = out_8__ as usize;
                let m__ = ::std::rc::Rc::clone(&self.0);
                let live__ = inv.clone();
                ::std::boxed::Box::pin(async move {
                let resp__ = match M::channel_deposit(m__, inv, req__).await {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut resp_val__ = match sdk__::provider::response_to_checked_value::<t__::blockchain::ChannelDepositResponse>(&resp__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut arena__ = sdk__::arena::CallArena::new();
                let mut loc_8__: t__::C::logos_blockchain_Channel_deposit_response_t = unsafe { ::core::mem::zeroed() };
                let out_res__: ::core::result::Result<(), ::std::string::String> = (|a__: &mut sdk__::arena::CallArena| -> ::core::result::Result<(), ::std::string::String> {
                    unsafe { sdk__::convert::run_out(a__, sdk__::convert::OutFrame::new(c_out_logos_blockchain_Channel_deposit_response_t, &resp_val__, (&raw mut loc_8__).cast(), 0)) }
                })(&mut arena__);
                if false { sdk__::wipe::Wipe::wipe(&mut resp_val__); }
                if let ::core::result::Result::Err(e__) = out_res__ {
                    return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, &e__);
                }
                if let ::core::result::Result::Err(f__) = live__.check_instance() { return sdk__::diag::failure_result(&f__); }
                unsafe { *(out_8_addr__ as *mut t__::C::logos_blockchain_Channel_deposit_response_t) = loc_8__; }
                unsafe { *(owner_addr__ as *mut sdk__::abi::LogosResponseOwner) = arena__.into_owner(); }
                sdk__::diag::ok_result()
                })
            }
            12 => {
                let out_12__: *mut t__::C::logos_blockchain_Channel_deposit_with_notes_response_t = unsafe { *params[12].cast::<*mut t__::C::logos_blockchain_Channel_deposit_with_notes_response_t>() };
                if out_12__.is_null() { return ::std::boxed::Box::pin(async { sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter") }); }
                let req_res__: ::core::result::Result<sdk__::cbor::Value, ::std::string::String> = (|| -> ::core::result::Result<sdk__::cbor::Value, ::std::string::String> {
                    let mut entries__ = sdk__::convert::PartialMap::new(8);
                    let ptr__: *const t__::C::logos_blockchain_Key_t = unsafe { *params[0].cast::<*const t__::C::logos_blockchain_Key_t>() }; let ptr__ = sdk__::arena::present(ptr__)?; let v__ = unsafe { sdk__::convert::run_in(sdk__::convert::InFrame::new(c_in_logos_blockchain_Key_t, ptr__.cast(), 1))? }; entries__.entry("change_public_key", v__);
                    let ptr__: *const t__::C::logos_blockchain_Hash_t = unsafe { *params[1].cast::<*const t__::C::logos_blockchain_Hash_t>() }; let ptr__ = sdk__::arena::present(ptr__)?; let v__ = unsafe { sdk__::convert::run_in(sdk__::convert::InFrame::new(c_in_logos_blockchain_Hash_t, ptr__.cast(), 1))? }; entries__.entry("channel_id", v__);
                    let lp__: *const t__::C::logos_blockchain_Key_t = unsafe { *params[2].cast::<*const t__::C::logos_blockchain_Key_t>() }; let lc__: usize = unsafe { *params[3].cast::<usize>() }; let n__ = sdk__::arena::counted(lp__, lc__)?; let mut xs__ = sdk__::convert::PartialArray::new(n__); for i__ in 0..n__ { let v__ = unsafe { sdk__::convert::run_in(sdk__::convert::InFrame::new(c_in_logos_blockchain_Key_t, lp__.add(i__).cast(), 2))? }; xs__.push(v__); } entries__.entry("funding_public_keys", xs__.finish());
                    let lp__: *const t__::C::logos_blockchain_Note_id_t = unsafe { *params[4].cast::<*const t__::C::logos_blockchain_Note_id_t>() }; let lc__: usize = unsafe { *params[5].cast::<usize>() }; let n__ = sdk__::arena::counted(lp__, lc__)?; let mut xs__ = sdk__::convert::PartialArray::new(n__); for i__ in 0..n__ { let v__ = unsafe { sdk__::convert::run_in(sdk__::convert::InFrame::new(c_in_logos_blockchain_Note_id_t, lp__.add(i__).cast(), 2))? }; xs__.push(v__); } entries__.entry("input_note_ids", xs__.finish());
                    let val__: u64 = unsafe { *params[6].cast::<u64>() }; entries__.entry("max_tx_fee", sdk__::cbor::Value::Uint(val__));
                    let bp__: t__::C::logos_bstr_size_0_1024_t = unsafe { *params[7].cast::<t__::C::logos_bstr_size_0_1024_t>() }; let bl__: usize = unsafe { *params[8].cast::<usize>() }; entries__.entry("metadata", unsafe { sdk__::arena::in_bytes(bp__, bl__)? });
                    let ptr__: *const t__::C::logos_blockchain_Request_id_t = unsafe { *params[9].cast::<*const t__::C::logos_blockchain_Request_id_t>() }; let ptr__ = sdk__::arena::present(ptr__)?; let v__ = unsafe { sdk__::convert::run_in(sdk__::convert::InFrame::new(c_in_logos_blockchain_Request_id_t, ptr__.cast(), 1))? }; entries__.entry("request_id", v__);
                    let pres__ = unsafe { *params[10].cast::<bool>() }; if pres__ { let ptr__: *const t__::C::logos_blockchain_Header_id_t = unsafe { *params[11].cast::<*const t__::C::logos_blockchain_Header_id_t>() }; let ptr__ = sdk__::arena::present(ptr__)?; let v__ = unsafe { sdk__::convert::run_in(sdk__::convert::InFrame::new(c_in_logos_blockchain_Header_id_t, ptr__.cast(), 1))? }; entries__.entry("tip", v__); }
                    ::core::result::Result::Ok(entries__.finish())
                })();
                let mut req_val__ = match req_res__ {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(e__) => return ::std::boxed::Box::pin(async move { sdk__::diag::fail(sdk__::failure::ErrorCode::InvalidParams, &e__) }),
                };
                let req__ = match sdk__::provider::validate_request_value::<t__::blockchain::ChannelDepositWithNotesRequest>(&mut req_val__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return ::std::boxed::Box::pin(async move { sdk__::diag::failure_result(&f__) }),
                };
                let owner_addr__ = response_owner as usize;
                let out_12_addr__ = out_12__ as usize;
                let m__ = ::std::rc::Rc::clone(&self.0);
                let live__ = inv.clone();
                ::std::boxed::Box::pin(async move {
                let resp__ = match M::channel_deposit_with_notes(m__, inv, req__).await {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut resp_val__ = match sdk__::provider::response_to_checked_value::<t__::blockchain::ChannelDepositWithNotesResponse>(&resp__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut arena__ = sdk__::arena::CallArena::new();
                let mut loc_12__: t__::C::logos_blockchain_Channel_deposit_with_notes_response_t = unsafe { ::core::mem::zeroed() };
                let out_res__: ::core::result::Result<(), ::std::string::String> = (|a__: &mut sdk__::arena::CallArena| -> ::core::result::Result<(), ::std::string::String> {
                    unsafe { sdk__::convert::run_out(a__, sdk__::convert::OutFrame::new(c_out_logos_blockchain_Channel_deposit_with_notes_response_t, &resp_val__, (&raw mut loc_12__).cast(), 0)) }
                })(&mut arena__);
                if false { sdk__::wipe::Wipe::wipe(&mut resp_val__); }
                if let ::core::result::Result::Err(e__) = out_res__ {
                    return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, &e__);
                }
                if let ::core::result::Result::Err(f__) = live__.check_instance() { return sdk__::diag::failure_result(&f__); }
                unsafe { *(out_12_addr__ as *mut t__::C::logos_blockchain_Channel_deposit_with_notes_response_t) = loc_12__; }
                unsafe { *(owner_addr__ as *mut sdk__::abi::LogosResponseOwner) = arena__.into_owner(); }
                sdk__::diag::ok_result()
                })
            }
            13 => {
                let out_1__: *mut t__::C::logos_blockchain_Channel_state_response_t = unsafe { *params[1].cast::<*mut t__::C::logos_blockchain_Channel_state_response_t>() };
                if out_1__.is_null() { return ::std::boxed::Box::pin(async { sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter") }); }
                let req_res__: ::core::result::Result<sdk__::cbor::Value, ::std::string::String> = (|| -> ::core::result::Result<sdk__::cbor::Value, ::std::string::String> {
                    let mut entries__ = sdk__::convert::PartialMap::new(1);
                    let ptr__: *const t__::C::logos_blockchain_Hash_t = unsafe { *params[0].cast::<*const t__::C::logos_blockchain_Hash_t>() }; let ptr__ = sdk__::arena::present(ptr__)?; let v__ = unsafe { sdk__::convert::run_in(sdk__::convert::InFrame::new(c_in_logos_blockchain_Hash_t, ptr__.cast(), 1))? }; entries__.entry("channel_id", v__);
                    ::core::result::Result::Ok(entries__.finish())
                })();
                let mut req_val__ = match req_res__ {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(e__) => return ::std::boxed::Box::pin(async move { sdk__::diag::fail(sdk__::failure::ErrorCode::InvalidParams, &e__) }),
                };
                let req__ = match sdk__::provider::validate_request_value::<t__::blockchain::ChannelStateRequest>(&mut req_val__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return ::std::boxed::Box::pin(async move { sdk__::diag::failure_result(&f__) }),
                };
                let owner_addr__ = response_owner as usize;
                let out_1_addr__ = out_1__ as usize;
                let m__ = ::std::rc::Rc::clone(&self.0);
                let live__ = inv.clone();
                ::std::boxed::Box::pin(async move {
                let resp__ = match M::channel_state(m__, inv, req__).await {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut resp_val__ = match sdk__::provider::response_to_checked_value::<t__::blockchain::ChannelStateResponse>(&resp__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut arena__ = sdk__::arena::CallArena::new();
                let mut loc_1__: t__::C::logos_blockchain_Channel_state_response_t = unsafe { ::core::mem::zeroed() };
                let out_res__: ::core::result::Result<(), ::std::string::String> = (|a__: &mut sdk__::arena::CallArena| -> ::core::result::Result<(), ::std::string::String> {
                    unsafe { sdk__::convert::run_out(a__, sdk__::convert::OutFrame::new(c_out_logos_blockchain_Channel_state_response_t, &resp_val__, (&raw mut loc_1__).cast(), 0)) }
                })(&mut arena__);
                if false { sdk__::wipe::Wipe::wipe(&mut resp_val__); }
                if let ::core::result::Result::Err(e__) = out_res__ {
                    return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, &e__);
                }
                if let ::core::result::Result::Err(f__) = live__.check_instance() { return sdk__::diag::failure_result(&f__); }
                unsafe { *(out_1_addr__ as *mut t__::C::logos_blockchain_Channel_state_response_t) = loc_1__; }
                unsafe { *(owner_addr__ as *mut sdk__::abi::LogosResponseOwner) = arena__.into_owner(); }
                sdk__::diag::ok_result()
                })
            }
            14 => {
                let out_2__: *mut t__::C::logos_blockchain_Claimable_vouchers_response_t = unsafe { *params[2].cast::<*mut t__::C::logos_blockchain_Claimable_vouchers_response_t>() };
                if out_2__.is_null() { return ::std::boxed::Box::pin(async { sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter") }); }
                let req_res__: ::core::result::Result<sdk__::cbor::Value, ::std::string::String> = (|| -> ::core::result::Result<sdk__::cbor::Value, ::std::string::String> {
                    let mut entries__ = sdk__::convert::PartialMap::new(1);
                    let pres__ = unsafe { *params[0].cast::<bool>() }; if pres__ { let ptr__: *const t__::C::logos_blockchain_Header_id_t = unsafe { *params[1].cast::<*const t__::C::logos_blockchain_Header_id_t>() }; let ptr__ = sdk__::arena::present(ptr__)?; let v__ = unsafe { sdk__::convert::run_in(sdk__::convert::InFrame::new(c_in_logos_blockchain_Header_id_t, ptr__.cast(), 1))? }; entries__.entry("tip", v__); }
                    ::core::result::Result::Ok(entries__.finish())
                })();
                let mut req_val__ = match req_res__ {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(e__) => return ::std::boxed::Box::pin(async move { sdk__::diag::fail(sdk__::failure::ErrorCode::InvalidParams, &e__) }),
                };
                let req__ = match sdk__::provider::validate_request_value::<t__::blockchain::ClaimableVouchersRequest>(&mut req_val__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return ::std::boxed::Box::pin(async move { sdk__::diag::failure_result(&f__) }),
                };
                let owner_addr__ = response_owner as usize;
                let out_2_addr__ = out_2__ as usize;
                let m__ = ::std::rc::Rc::clone(&self.0);
                let live__ = inv.clone();
                ::std::boxed::Box::pin(async move {
                let resp__ = match M::claimable_vouchers(m__, inv, req__).await {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut resp_val__ = match sdk__::provider::response_to_checked_value::<t__::blockchain::ClaimableVouchersResponse>(&resp__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut arena__ = sdk__::arena::CallArena::new();
                let mut loc_2__: t__::C::logos_blockchain_Claimable_vouchers_response_t = unsafe { ::core::mem::zeroed() };
                let out_res__: ::core::result::Result<(), ::std::string::String> = (|a__: &mut sdk__::arena::CallArena| -> ::core::result::Result<(), ::std::string::String> {
                    unsafe { sdk__::convert::run_out(a__, sdk__::convert::OutFrame::new(c_out_logos_blockchain_Claimable_vouchers_response_t, &resp_val__, (&raw mut loc_2__).cast(), 0)) }
                })(&mut arena__);
                if false { sdk__::wipe::Wipe::wipe(&mut resp_val__); }
                if let ::core::result::Result::Err(e__) = out_res__ {
                    return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, &e__);
                }
                if let ::core::result::Result::Err(f__) = live__.check_instance() { return sdk__::diag::failure_result(&f__); }
                unsafe { *(out_2_addr__ as *mut t__::C::logos_blockchain_Claimable_vouchers_response_t) = loc_2__; }
                unsafe { *(owner_addr__ as *mut sdk__::abi::LogosResponseOwner) = arena__.into_owner(); }
                sdk__::diag::ok_result()
                })
            }
            15 => {
                let out_0__: *mut t__::C::logos_blockchain_Cryptarchia_info_response_t = unsafe { *params[0].cast::<*mut t__::C::logos_blockchain_Cryptarchia_info_response_t>() };
                if out_0__.is_null() { return ::std::boxed::Box::pin(async { sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter") }); }
                let req_res__: ::core::result::Result<sdk__::cbor::Value, ::std::string::String> = (|| -> ::core::result::Result<sdk__::cbor::Value, ::std::string::String> {
                    ::core::result::Result::Ok(sdk__::cbor::Value::Map(::std::vec::Vec::new()))
                })();
                let mut req_val__ = match req_res__ {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(e__) => return ::std::boxed::Box::pin(async move { sdk__::diag::fail(sdk__::failure::ErrorCode::InvalidParams, &e__) }),
                };
                let req__ = match sdk__::provider::validate_request_value::<t__::blockchain::CryptarchiaInfoRequest>(&mut req_val__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return ::std::boxed::Box::pin(async move { sdk__::diag::failure_result(&f__) }),
                };
                let owner_addr__ = response_owner as usize;
                let out_0_addr__ = out_0__ as usize;
                let m__ = ::std::rc::Rc::clone(&self.0);
                let live__ = inv.clone();
                ::std::boxed::Box::pin(async move {
                let resp__ = match M::cryptarchia_info(m__, inv, req__).await {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut resp_val__ = match sdk__::provider::response_to_checked_value::<t__::blockchain::CryptarchiaInfoResponse>(&resp__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut arena__ = sdk__::arena::CallArena::new();
                let mut loc_0__: t__::C::logos_blockchain_Cryptarchia_info_response_t = unsafe { ::core::mem::zeroed() };
                let out_res__: ::core::result::Result<(), ::std::string::String> = (|a__: &mut sdk__::arena::CallArena| -> ::core::result::Result<(), ::std::string::String> {
                    unsafe { sdk__::convert::run_out(a__, sdk__::convert::OutFrame::new(c_out_logos_blockchain_Cryptarchia_info_response_t, &resp_val__, (&raw mut loc_0__).cast(), 0)) }
                })(&mut arena__);
                if false { sdk__::wipe::Wipe::wipe(&mut resp_val__); }
                if let ::core::result::Result::Err(e__) = out_res__ {
                    return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, &e__);
                }
                if let ::core::result::Result::Err(f__) = live__.check_instance() { return sdk__::diag::failure_result(&f__); }
                unsafe { *(out_0_addr__ as *mut t__::C::logos_blockchain_Cryptarchia_info_response_t) = loc_0__; }
                unsafe { *(owner_addr__ as *mut sdk__::abi::LogosResponseOwner) = arena__.into_owner(); }
                sdk__::diag::ok_result()
                })
            }
            16 => {
                let out_0__: *mut t__::C::logos_blockchain_Deployment_info_response_t = unsafe { *params[0].cast::<*mut t__::C::logos_blockchain_Deployment_info_response_t>() };
                if out_0__.is_null() { return ::std::boxed::Box::pin(async { sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter") }); }
                let req_res__: ::core::result::Result<sdk__::cbor::Value, ::std::string::String> = (|| -> ::core::result::Result<sdk__::cbor::Value, ::std::string::String> {
                    ::core::result::Result::Ok(sdk__::cbor::Value::Map(::std::vec::Vec::new()))
                })();
                let mut req_val__ = match req_res__ {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(e__) => return ::std::boxed::Box::pin(async move { sdk__::diag::fail(sdk__::failure::ErrorCode::InvalidParams, &e__) }),
                };
                let req__ = match sdk__::provider::validate_request_value::<t__::blockchain::DeploymentInfoRequest>(&mut req_val__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return ::std::boxed::Box::pin(async move { sdk__::diag::failure_result(&f__) }),
                };
                let owner_addr__ = response_owner as usize;
                let out_0_addr__ = out_0__ as usize;
                let m__ = ::std::rc::Rc::clone(&self.0);
                let live__ = inv.clone();
                ::std::boxed::Box::pin(async move {
                let resp__ = match M::deployment_info(m__, inv, req__).await {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut resp_val__ = match sdk__::provider::response_to_checked_value::<t__::blockchain::DeploymentInfoResponse>(&resp__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut arena__ = sdk__::arena::CallArena::new();
                let mut loc_0__: t__::C::logos_blockchain_Deployment_info_response_t = unsafe { ::core::mem::zeroed() };
                let out_res__: ::core::result::Result<(), ::std::string::String> = (|a__: &mut sdk__::arena::CallArena| -> ::core::result::Result<(), ::std::string::String> {
                    unsafe { sdk__::convert::run_out(a__, sdk__::convert::OutFrame::new(c_out_logos_blockchain_Deployment_info_response_t, &resp_val__, (&raw mut loc_0__).cast(), 0)) }
                })(&mut arena__);
                if false { sdk__::wipe::Wipe::wipe(&mut resp_val__); }
                if let ::core::result::Result::Err(e__) = out_res__ {
                    return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, &e__);
                }
                if let ::core::result::Result::Err(f__) = live__.check_instance() { return sdk__::diag::failure_result(&f__); }
                unsafe { *(out_0_addr__ as *mut t__::C::logos_blockchain_Deployment_info_response_t) = loc_0__; }
                unsafe { *(owner_addr__ as *mut sdk__::abi::LogosResponseOwner) = arena__.into_owner(); }
                sdk__::diag::ok_result()
                })
            }
            17 => {
                let out_0__: *mut t__::C::logos_blockchain_Fork_digest_response_t = unsafe { *params[0].cast::<*mut t__::C::logos_blockchain_Fork_digest_response_t>() };
                if out_0__.is_null() { return ::std::boxed::Box::pin(async { sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter") }); }
                let req_res__: ::core::result::Result<sdk__::cbor::Value, ::std::string::String> = (|| -> ::core::result::Result<sdk__::cbor::Value, ::std::string::String> {
                    ::core::result::Result::Ok(sdk__::cbor::Value::Map(::std::vec::Vec::new()))
                })();
                let mut req_val__ = match req_res__ {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(e__) => return ::std::boxed::Box::pin(async move { sdk__::diag::fail(sdk__::failure::ErrorCode::InvalidParams, &e__) }),
                };
                let req__ = match sdk__::provider::validate_request_value::<t__::blockchain::ForkDigestRequest>(&mut req_val__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return ::std::boxed::Box::pin(async move { sdk__::diag::failure_result(&f__) }),
                };
                let owner_addr__ = response_owner as usize;
                let out_0_addr__ = out_0__ as usize;
                let m__ = ::std::rc::Rc::clone(&self.0);
                let live__ = inv.clone();
                ::std::boxed::Box::pin(async move {
                let resp__ = match M::fork_digest(m__, inv, req__).await {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut resp_val__ = match sdk__::provider::response_to_checked_value::<t__::blockchain::ForkDigestResponse>(&resp__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut arena__ = sdk__::arena::CallArena::new();
                let mut loc_0__: t__::C::logos_blockchain_Fork_digest_response_t = unsafe { ::core::mem::zeroed() };
                let out_res__: ::core::result::Result<(), ::std::string::String> = (|a__: &mut sdk__::arena::CallArena| -> ::core::result::Result<(), ::std::string::String> {
                    unsafe { sdk__::convert::run_out(a__, sdk__::convert::OutFrame::new(c_out_logos_blockchain_Fork_digest_response_t, &resp_val__, (&raw mut loc_0__).cast(), 0)) }
                })(&mut arena__);
                if false { sdk__::wipe::Wipe::wipe(&mut resp_val__); }
                if let ::core::result::Result::Err(e__) = out_res__ {
                    return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, &e__);
                }
                if let ::core::result::Result::Err(f__) = live__.check_instance() { return sdk__::diag::failure_result(&f__); }
                unsafe { *(out_0_addr__ as *mut t__::C::logos_blockchain_Fork_digest_response_t) = loc_0__; }
                unsafe { *(owner_addr__ as *mut sdk__::abi::LogosResponseOwner) = arena__.into_owner(); }
                sdk__::diag::ok_result()
                })
            }
            18 => {
                let out_2__: *mut t__::C::logos_blockchain_Generate_key_response_t = unsafe { *params[2].cast::<*mut t__::C::logos_blockchain_Generate_key_response_t>() };
                if out_2__.is_null() { return ::std::boxed::Box::pin(async { sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter") }); }
                let req_res__: ::core::result::Result<sdk__::cbor::Value, ::std::string::String> = (|| -> ::core::result::Result<sdk__::cbor::Value, ::std::string::String> {
                    let mut entries__ = sdk__::convert::PartialMap::new(2);
                    let ptr__: *const t__::C::logos_blockchain_Key_type_t = unsafe { *params[0].cast::<*const t__::C::logos_blockchain_Key_type_t>() }; let ptr__ = sdk__::arena::present(ptr__)?; let v__ = unsafe { sdk__::convert::run_in(sdk__::convert::InFrame::new(c_in_logos_blockchain_Key_type_t, ptr__.cast(), 1))? }; entries__.entry("key_type", v__);
                    let val__: t__::C::logos_blockchain_Key_title_t = unsafe { *params[1].cast::<t__::C::logos_blockchain_Key_title_t>() }; entries__.entry("title", unsafe { sdk__::arena::in_text(val__)? });
                    ::core::result::Result::Ok(entries__.finish())
                })();
                let mut req_val__ = match req_res__ {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(e__) => return ::std::boxed::Box::pin(async move { sdk__::diag::fail(sdk__::failure::ErrorCode::InvalidParams, &e__) }),
                };
                let req__ = match sdk__::provider::validate_request_value::<t__::blockchain::GenerateKeyRequest>(&mut req_val__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return ::std::boxed::Box::pin(async move { sdk__::diag::failure_result(&f__) }),
                };
                let owner_addr__ = response_owner as usize;
                let out_2_addr__ = out_2__ as usize;
                let m__ = ::std::rc::Rc::clone(&self.0);
                let live__ = inv.clone();
                ::std::boxed::Box::pin(async move {
                let resp__ = match M::generate_key(m__, inv, req__).await {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut resp_val__ = match sdk__::provider::response_to_checked_value::<t__::blockchain::GenerateKeyResponse>(&resp__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut arena__ = sdk__::arena::CallArena::new();
                let mut loc_2__: t__::C::logos_blockchain_Generate_key_response_t = unsafe { ::core::mem::zeroed() };
                let out_res__: ::core::result::Result<(), ::std::string::String> = (|a__: &mut sdk__::arena::CallArena| -> ::core::result::Result<(), ::std::string::String> {
                    unsafe { sdk__::convert::run_out(a__, sdk__::convert::OutFrame::new(c_out_logos_blockchain_Generate_key_response_t, &resp_val__, (&raw mut loc_2__).cast(), 0)) }
                })(&mut arena__);
                if false { sdk__::wipe::Wipe::wipe(&mut resp_val__); }
                if let ::core::result::Result::Err(e__) = out_res__ {
                    return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, &e__);
                }
                if let ::core::result::Result::Err(f__) = live__.check_instance() { return sdk__::diag::failure_result(&f__); }
                unsafe { *(out_2_addr__ as *mut t__::C::logos_blockchain_Generate_key_response_t) = loc_2__; }
                unsafe { *(owner_addr__ as *mut sdk__::abi::LogosResponseOwner) = arena__.into_owner(); }
                sdk__::diag::ok_result()
                })
            }
            19 => {
                let out_0__: *mut t__::C::logos_blockchain_Known_addresses_response_t = unsafe { *params[0].cast::<*mut t__::C::logos_blockchain_Known_addresses_response_t>() };
                if out_0__.is_null() { return ::std::boxed::Box::pin(async { sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter") }); }
                let req_res__: ::core::result::Result<sdk__::cbor::Value, ::std::string::String> = (|| -> ::core::result::Result<sdk__::cbor::Value, ::std::string::String> {
                    ::core::result::Result::Ok(sdk__::cbor::Value::Map(::std::vec::Vec::new()))
                })();
                let mut req_val__ = match req_res__ {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(e__) => return ::std::boxed::Box::pin(async move { sdk__::diag::fail(sdk__::failure::ErrorCode::InvalidParams, &e__) }),
                };
                let req__ = match sdk__::provider::validate_request_value::<t__::blockchain::KnownAddressesRequest>(&mut req_val__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return ::std::boxed::Box::pin(async move { sdk__::diag::failure_result(&f__) }),
                };
                let owner_addr__ = response_owner as usize;
                let out_0_addr__ = out_0__ as usize;
                let m__ = ::std::rc::Rc::clone(&self.0);
                let live__ = inv.clone();
                ::std::boxed::Box::pin(async move {
                let resp__ = match M::known_addresses(m__, inv, req__).await {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut resp_val__ = match sdk__::provider::response_to_checked_value::<t__::blockchain::KnownAddressesResponse>(&resp__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut arena__ = sdk__::arena::CallArena::new();
                let mut loc_0__: t__::C::logos_blockchain_Known_addresses_response_t = unsafe { ::core::mem::zeroed() };
                let out_res__: ::core::result::Result<(), ::std::string::String> = (|a__: &mut sdk__::arena::CallArena| -> ::core::result::Result<(), ::std::string::String> {
                    unsafe { sdk__::convert::run_out(a__, sdk__::convert::OutFrame::new(c_out_logos_blockchain_Known_addresses_response_t, &resp_val__, (&raw mut loc_0__).cast(), 0)) }
                })(&mut arena__);
                if false { sdk__::wipe::Wipe::wipe(&mut resp_val__); }
                if let ::core::result::Result::Err(e__) = out_res__ {
                    return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, &e__);
                }
                if let ::core::result::Result::Err(f__) = live__.check_instance() { return sdk__::diag::failure_result(&f__); }
                unsafe { *(out_0_addr__ as *mut t__::C::logos_blockchain_Known_addresses_response_t) = loc_0__; }
                unsafe { *(owner_addr__ as *mut sdk__::abi::LogosResponseOwner) = arena__.into_owner(); }
                sdk__::diag::ok_result()
                })
            }
            20 => {
                let out_2__: *mut t__::C::logos_blockchain_Leader_aged_notes_response_t = unsafe { *params[2].cast::<*mut t__::C::logos_blockchain_Leader_aged_notes_response_t>() };
                if out_2__.is_null() { return ::std::boxed::Box::pin(async { sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter") }); }
                let req_res__: ::core::result::Result<sdk__::cbor::Value, ::std::string::String> = (|| -> ::core::result::Result<sdk__::cbor::Value, ::std::string::String> {
                    let mut entries__ = sdk__::convert::PartialMap::new(1);
                    let pres__ = unsafe { *params[0].cast::<bool>() }; if pres__ { let ptr__: *const t__::C::logos_blockchain_Header_id_t = unsafe { *params[1].cast::<*const t__::C::logos_blockchain_Header_id_t>() }; let ptr__ = sdk__::arena::present(ptr__)?; let v__ = unsafe { sdk__::convert::run_in(sdk__::convert::InFrame::new(c_in_logos_blockchain_Header_id_t, ptr__.cast(), 1))? }; entries__.entry("tip", v__); }
                    ::core::result::Result::Ok(entries__.finish())
                })();
                let mut req_val__ = match req_res__ {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(e__) => return ::std::boxed::Box::pin(async move { sdk__::diag::fail(sdk__::failure::ErrorCode::InvalidParams, &e__) }),
                };
                let req__ = match sdk__::provider::validate_request_value::<t__::blockchain::LeaderAgedNotesRequest>(&mut req_val__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return ::std::boxed::Box::pin(async move { sdk__::diag::failure_result(&f__) }),
                };
                let owner_addr__ = response_owner as usize;
                let out_2_addr__ = out_2__ as usize;
                let m__ = ::std::rc::Rc::clone(&self.0);
                let live__ = inv.clone();
                ::std::boxed::Box::pin(async move {
                let resp__ = match M::leader_aged_notes(m__, inv, req__).await {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut resp_val__ = match sdk__::provider::response_to_checked_value::<t__::blockchain::LeaderAgedNotesResponse>(&resp__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut arena__ = sdk__::arena::CallArena::new();
                let mut loc_2__: t__::C::logos_blockchain_Leader_aged_notes_response_t = unsafe { ::core::mem::zeroed() };
                let out_res__: ::core::result::Result<(), ::std::string::String> = (|a__: &mut sdk__::arena::CallArena| -> ::core::result::Result<(), ::std::string::String> {
                    unsafe { sdk__::convert::run_out(a__, sdk__::convert::OutFrame::new(c_out_logos_blockchain_Leader_aged_notes_response_t, &resp_val__, (&raw mut loc_2__).cast(), 0)) }
                })(&mut arena__);
                if false { sdk__::wipe::Wipe::wipe(&mut resp_val__); }
                if let ::core::result::Result::Err(e__) = out_res__ {
                    return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, &e__);
                }
                if let ::core::result::Result::Err(f__) = live__.check_instance() { return sdk__::diag::failure_result(&f__); }
                unsafe { *(out_2_addr__ as *mut t__::C::logos_blockchain_Leader_aged_notes_response_t) = loc_2__; }
                unsafe { *(owner_addr__ as *mut sdk__::abi::LogosResponseOwner) = arena__.into_owner(); }
                sdk__::diag::ok_result()
                })
            }
            21 => {
                let out_1__: *mut t__::C::logos_blockchain_Leader_claim_response_t = unsafe { *params[1].cast::<*mut t__::C::logos_blockchain_Leader_claim_response_t>() };
                if out_1__.is_null() { return ::std::boxed::Box::pin(async { sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter") }); }
                let req_res__: ::core::result::Result<sdk__::cbor::Value, ::std::string::String> = (|| -> ::core::result::Result<sdk__::cbor::Value, ::std::string::String> {
                    let mut entries__ = sdk__::convert::PartialMap::new(1);
                    let ptr__: *const t__::C::logos_blockchain_Request_id_t = unsafe { *params[0].cast::<*const t__::C::logos_blockchain_Request_id_t>() }; let ptr__ = sdk__::arena::present(ptr__)?; let v__ = unsafe { sdk__::convert::run_in(sdk__::convert::InFrame::new(c_in_logos_blockchain_Request_id_t, ptr__.cast(), 1))? }; entries__.entry("request_id", v__);
                    ::core::result::Result::Ok(entries__.finish())
                })();
                let mut req_val__ = match req_res__ {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(e__) => return ::std::boxed::Box::pin(async move { sdk__::diag::fail(sdk__::failure::ErrorCode::InvalidParams, &e__) }),
                };
                let req__ = match sdk__::provider::validate_request_value::<t__::blockchain::LeaderClaimRequest>(&mut req_val__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return ::std::boxed::Box::pin(async move { sdk__::diag::failure_result(&f__) }),
                };
                let owner_addr__ = response_owner as usize;
                let out_1_addr__ = out_1__ as usize;
                let m__ = ::std::rc::Rc::clone(&self.0);
                let live__ = inv.clone();
                ::std::boxed::Box::pin(async move {
                let resp__ = match M::leader_claim(m__, inv, req__).await {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut resp_val__ = match sdk__::provider::response_to_checked_value::<t__::blockchain::LeaderClaimResponse>(&resp__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut arena__ = sdk__::arena::CallArena::new();
                let mut loc_1__: t__::C::logos_blockchain_Leader_claim_response_t = unsafe { ::core::mem::zeroed() };
                let out_res__: ::core::result::Result<(), ::std::string::String> = (|a__: &mut sdk__::arena::CallArena| -> ::core::result::Result<(), ::std::string::String> {
                    unsafe { sdk__::convert::run_out(a__, sdk__::convert::OutFrame::new(c_out_logos_blockchain_Leader_claim_response_t, &resp_val__, (&raw mut loc_1__).cast(), 0)) }
                })(&mut arena__);
                if false { sdk__::wipe::Wipe::wipe(&mut resp_val__); }
                if let ::core::result::Result::Err(e__) = out_res__ {
                    return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, &e__);
                }
                if let ::core::result::Result::Err(f__) = live__.check_instance() { return sdk__::diag::failure_result(&f__); }
                unsafe { *(out_1_addr__ as *mut t__::C::logos_blockchain_Leader_claim_response_t) = loc_1__; }
                unsafe { *(owner_addr__ as *mut sdk__::abi::LogosResponseOwner) = arena__.into_owner(); }
                sdk__::diag::ok_result()
                })
            }
            22 => {
                let out_0__: *mut t__::C::logos_blockchain_Network_info_response_t = unsafe { *params[0].cast::<*mut t__::C::logos_blockchain_Network_info_response_t>() };
                if out_0__.is_null() { return ::std::boxed::Box::pin(async { sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter") }); }
                let req_res__: ::core::result::Result<sdk__::cbor::Value, ::std::string::String> = (|| -> ::core::result::Result<sdk__::cbor::Value, ::std::string::String> {
                    ::core::result::Result::Ok(sdk__::cbor::Value::Map(::std::vec::Vec::new()))
                })();
                let mut req_val__ = match req_res__ {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(e__) => return ::std::boxed::Box::pin(async move { sdk__::diag::fail(sdk__::failure::ErrorCode::InvalidParams, &e__) }),
                };
                let req__ = match sdk__::provider::validate_request_value::<t__::blockchain::NetworkInfoRequest>(&mut req_val__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return ::std::boxed::Box::pin(async move { sdk__::diag::failure_result(&f__) }),
                };
                let owner_addr__ = response_owner as usize;
                let out_0_addr__ = out_0__ as usize;
                let m__ = ::std::rc::Rc::clone(&self.0);
                let live__ = inv.clone();
                ::std::boxed::Box::pin(async move {
                let resp__ = match M::network_info(m__, inv, req__).await {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut resp_val__ = match sdk__::provider::response_to_checked_value::<t__::blockchain::NetworkInfoResponse>(&resp__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut arena__ = sdk__::arena::CallArena::new();
                let mut loc_0__: t__::C::logos_blockchain_Network_info_response_t = unsafe { ::core::mem::zeroed() };
                let out_res__: ::core::result::Result<(), ::std::string::String> = (|a__: &mut sdk__::arena::CallArena| -> ::core::result::Result<(), ::std::string::String> {
                    unsafe { sdk__::convert::run_out(a__, sdk__::convert::OutFrame::new(c_out_logos_blockchain_Network_info_response_t, &resp_val__, (&raw mut loc_0__).cast(), 0)) }
                })(&mut arena__);
                if false { sdk__::wipe::Wipe::wipe(&mut resp_val__); }
                if let ::core::result::Result::Err(e__) = out_res__ {
                    return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, &e__);
                }
                if let ::core::result::Result::Err(f__) = live__.check_instance() { return sdk__::diag::failure_result(&f__); }
                unsafe { *(out_0_addr__ as *mut t__::C::logos_blockchain_Network_info_response_t) = loc_0__; }
                unsafe { *(owner_addr__ as *mut sdk__::abi::LogosResponseOwner) = arena__.into_owner(); }
                sdk__::diag::ok_result()
                })
            }
            23 => {
                let out_0__: *mut t__::C::logos_blockchain_Node_info_response_t = unsafe { *params[0].cast::<*mut t__::C::logos_blockchain_Node_info_response_t>() };
                if out_0__.is_null() { return ::std::boxed::Box::pin(async { sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter") }); }
                let req_res__: ::core::result::Result<sdk__::cbor::Value, ::std::string::String> = (|| -> ::core::result::Result<sdk__::cbor::Value, ::std::string::String> {
                    ::core::result::Result::Ok(sdk__::cbor::Value::Map(::std::vec::Vec::new()))
                })();
                let mut req_val__ = match req_res__ {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(e__) => return ::std::boxed::Box::pin(async move { sdk__::diag::fail(sdk__::failure::ErrorCode::InvalidParams, &e__) }),
                };
                let req__ = match sdk__::provider::validate_request_value::<t__::blockchain::NodeInfoRequest>(&mut req_val__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return ::std::boxed::Box::pin(async move { sdk__::diag::failure_result(&f__) }),
                };
                let owner_addr__ = response_owner as usize;
                let out_0_addr__ = out_0__ as usize;
                let m__ = ::std::rc::Rc::clone(&self.0);
                let live__ = inv.clone();
                ::std::boxed::Box::pin(async move {
                let resp__ = match M::node_info(m__, inv, req__).await {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut resp_val__ = match sdk__::provider::response_to_checked_value::<t__::blockchain::NodeInfoResponse>(&resp__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut arena__ = sdk__::arena::CallArena::new();
                let mut loc_0__: t__::C::logos_blockchain_Node_info_response_t = unsafe { ::core::mem::zeroed() };
                let out_res__: ::core::result::Result<(), ::std::string::String> = (|a__: &mut sdk__::arena::CallArena| -> ::core::result::Result<(), ::std::string::String> {
                    unsafe { sdk__::convert::run_out(a__, sdk__::convert::OutFrame::new(c_out_logos_blockchain_Node_info_response_t, &resp_val__, (&raw mut loc_0__).cast(), 0)) }
                })(&mut arena__);
                if false { sdk__::wipe::Wipe::wipe(&mut resp_val__); }
                if let ::core::result::Result::Err(e__) = out_res__ {
                    return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, &e__);
                }
                if let ::core::result::Result::Err(f__) = live__.check_instance() { return sdk__::diag::failure_result(&f__); }
                unsafe { *(out_0_addr__ as *mut t__::C::logos_blockchain_Node_info_response_t) = loc_0__; }
                unsafe { *(owner_addr__ as *mut sdk__::abi::LogosResponseOwner) = arena__.into_owner(); }
                sdk__::diag::ok_result()
                })
            }
            24 => {
                let out_0__: *mut t__::C::logos_blockchain_Open_metrics_response_t = unsafe { *params[0].cast::<*mut t__::C::logos_blockchain_Open_metrics_response_t>() };
                if out_0__.is_null() { return ::std::boxed::Box::pin(async { sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter") }); }
                let req_res__: ::core::result::Result<sdk__::cbor::Value, ::std::string::String> = (|| -> ::core::result::Result<sdk__::cbor::Value, ::std::string::String> {
                    ::core::result::Result::Ok(sdk__::cbor::Value::Map(::std::vec::Vec::new()))
                })();
                let mut req_val__ = match req_res__ {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(e__) => return ::std::boxed::Box::pin(async move { sdk__::diag::fail(sdk__::failure::ErrorCode::InvalidParams, &e__) }),
                };
                let req__ = match sdk__::provider::validate_request_value::<t__::blockchain::OpenMetricsRequest>(&mut req_val__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return ::std::boxed::Box::pin(async move { sdk__::diag::failure_result(&f__) }),
                };
                let owner_addr__ = response_owner as usize;
                let out_0_addr__ = out_0__ as usize;
                let m__ = ::std::rc::Rc::clone(&self.0);
                let live__ = inv.clone();
                ::std::boxed::Box::pin(async move {
                let resp__ = match M::open_metrics(m__, inv, req__).await {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut resp_val__ = match sdk__::provider::response_to_checked_value::<t__::blockchain::OpenMetricsResponse>(&resp__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut arena__ = sdk__::arena::CallArena::new();
                let mut loc_0__: t__::C::logos_blockchain_Open_metrics_response_t = unsafe { ::core::mem::zeroed() };
                let out_res__: ::core::result::Result<(), ::std::string::String> = (|a__: &mut sdk__::arena::CallArena| -> ::core::result::Result<(), ::std::string::String> {
                    unsafe { sdk__::convert::run_out(a__, sdk__::convert::OutFrame::new(c_out_logos_blockchain_Open_metrics_response_t, &resp_val__, (&raw mut loc_0__).cast(), 0)) }
                })(&mut arena__);
                if false { sdk__::wipe::Wipe::wipe(&mut resp_val__); }
                if let ::core::result::Result::Err(e__) = out_res__ {
                    return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, &e__);
                }
                if let ::core::result::Result::Err(f__) = live__.check_instance() { return sdk__::diag::failure_result(&f__); }
                unsafe { *(out_0_addr__ as *mut t__::C::logos_blockchain_Open_metrics_response_t) = loc_0__; }
                unsafe { *(owner_addr__ as *mut sdk__::abi::LogosResponseOwner) = arena__.into_owner(); }
                sdk__::diag::ok_result()
                })
            }
            25 => {
                let out_0__: *mut t__::C::logos_blockchain_Participation_data_response_t = unsafe { *params[0].cast::<*mut t__::C::logos_blockchain_Participation_data_response_t>() };
                if out_0__.is_null() { return ::std::boxed::Box::pin(async { sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter") }); }
                let req_res__: ::core::result::Result<sdk__::cbor::Value, ::std::string::String> = (|| -> ::core::result::Result<sdk__::cbor::Value, ::std::string::String> {
                    ::core::result::Result::Ok(sdk__::cbor::Value::Map(::std::vec::Vec::new()))
                })();
                let mut req_val__ = match req_res__ {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(e__) => return ::std::boxed::Box::pin(async move { sdk__::diag::fail(sdk__::failure::ErrorCode::InvalidParams, &e__) }),
                };
                let req__ = match sdk__::provider::validate_request_value::<t__::blockchain::ParticipationDataRequest>(&mut req_val__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return ::std::boxed::Box::pin(async move { sdk__::diag::failure_result(&f__) }),
                };
                let owner_addr__ = response_owner as usize;
                let out_0_addr__ = out_0__ as usize;
                let m__ = ::std::rc::Rc::clone(&self.0);
                let live__ = inv.clone();
                ::std::boxed::Box::pin(async move {
                let resp__ = match M::participation_data(m__, inv, req__).await {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut resp_val__ = match sdk__::provider::response_to_checked_value::<t__::blockchain::ParticipationDataResponse>(&resp__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut arena__ = sdk__::arena::CallArena::new();
                let mut loc_0__: t__::C::logos_blockchain_Participation_data_response_t = unsafe { ::core::mem::zeroed() };
                let out_res__: ::core::result::Result<(), ::std::string::String> = (|a__: &mut sdk__::arena::CallArena| -> ::core::result::Result<(), ::std::string::String> {
                    unsafe { sdk__::convert::run_out(a__, sdk__::convert::OutFrame::new(c_out_logos_blockchain_Participation_data_response_t, &resp_val__, (&raw mut loc_0__).cast(), 0)) }
                })(&mut arena__);
                if false { sdk__::wipe::Wipe::wipe(&mut resp_val__); }
                if let ::core::result::Result::Err(e__) = out_res__ {
                    return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, &e__);
                }
                if let ::core::result::Result::Err(f__) = live__.check_instance() { return sdk__::diag::failure_result(&f__); }
                unsafe { *(out_0_addr__ as *mut t__::C::logos_blockchain_Participation_data_response_t) = loc_0__; }
                unsafe { *(owner_addr__ as *mut sdk__::abi::LogosResponseOwner) = arena__.into_owner(); }
                sdk__::diag::ok_result()
                })
            }
            26 => {
                let out_3__: *mut t__::C::logos_blockchain_Pow_claim_response_t = unsafe { *params[3].cast::<*mut t__::C::logos_blockchain_Pow_claim_response_t>() };
                if out_3__.is_null() { return ::std::boxed::Box::pin(async { sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter") }); }
                let req_res__: ::core::result::Result<sdk__::cbor::Value, ::std::string::String> = (|| -> ::core::result::Result<sdk__::cbor::Value, ::std::string::String> {
                    let mut entries__ = sdk__::convert::PartialMap::new(2);
                    let pres__ = unsafe { *params[0].cast::<bool>() }; if pres__ { let ptr__: *const t__::C::logos_blockchain_Key_t = unsafe { *params[1].cast::<*const t__::C::logos_blockchain_Key_t>() }; let ptr__ = sdk__::arena::present(ptr__)?; let v__ = unsafe { sdk__::convert::run_in(sdk__::convert::InFrame::new(c_in_logos_blockchain_Key_t, ptr__.cast(), 1))? }; entries__.entry("claim_address", v__); }
                    let ptr__: *const t__::C::logos_blockchain_Request_id_t = unsafe { *params[2].cast::<*const t__::C::logos_blockchain_Request_id_t>() }; let ptr__ = sdk__::arena::present(ptr__)?; let v__ = unsafe { sdk__::convert::run_in(sdk__::convert::InFrame::new(c_in_logos_blockchain_Request_id_t, ptr__.cast(), 1))? }; entries__.entry("request_id", v__);
                    ::core::result::Result::Ok(entries__.finish())
                })();
                let mut req_val__ = match req_res__ {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(e__) => return ::std::boxed::Box::pin(async move { sdk__::diag::fail(sdk__::failure::ErrorCode::InvalidParams, &e__) }),
                };
                let req__ = match sdk__::provider::validate_request_value::<t__::blockchain::PowClaimRequest>(&mut req_val__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return ::std::boxed::Box::pin(async move { sdk__::diag::failure_result(&f__) }),
                };
                let owner_addr__ = response_owner as usize;
                let out_3_addr__ = out_3__ as usize;
                let m__ = ::std::rc::Rc::clone(&self.0);
                let live__ = inv.clone();
                ::std::boxed::Box::pin(async move {
                let resp__ = match M::pow_claim(m__, inv, req__).await {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut resp_val__ = match sdk__::provider::response_to_checked_value::<t__::blockchain::PowClaimResponse>(&resp__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut arena__ = sdk__::arena::CallArena::new();
                let mut loc_3__: t__::C::logos_blockchain_Pow_claim_response_t = unsafe { ::core::mem::zeroed() };
                let out_res__: ::core::result::Result<(), ::std::string::String> = (|a__: &mut sdk__::arena::CallArena| -> ::core::result::Result<(), ::std::string::String> {
                    unsafe { sdk__::convert::run_out(a__, sdk__::convert::OutFrame::new(c_out_logos_blockchain_Pow_claim_response_t, &resp_val__, (&raw mut loc_3__).cast(), 0)) }
                })(&mut arena__);
                if false { sdk__::wipe::Wipe::wipe(&mut resp_val__); }
                if let ::core::result::Result::Err(e__) = out_res__ {
                    return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, &e__);
                }
                if let ::core::result::Result::Err(f__) = live__.check_instance() { return sdk__::diag::failure_result(&f__); }
                unsafe { *(out_3_addr__ as *mut t__::C::logos_blockchain_Pow_claim_response_t) = loc_3__; }
                unsafe { *(owner_addr__ as *mut sdk__::abi::LogosResponseOwner) = arena__.into_owner(); }
                sdk__::diag::ok_result()
                })
            }
            27 => {
                let out_0__: *mut t__::C::logos_blockchain_Pow_claimable_rewards_response_t = unsafe { *params[0].cast::<*mut t__::C::logos_blockchain_Pow_claimable_rewards_response_t>() };
                if out_0__.is_null() { return ::std::boxed::Box::pin(async { sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter") }); }
                let req_res__: ::core::result::Result<sdk__::cbor::Value, ::std::string::String> = (|| -> ::core::result::Result<sdk__::cbor::Value, ::std::string::String> {
                    ::core::result::Result::Ok(sdk__::cbor::Value::Map(::std::vec::Vec::new()))
                })();
                let mut req_val__ = match req_res__ {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(e__) => return ::std::boxed::Box::pin(async move { sdk__::diag::fail(sdk__::failure::ErrorCode::InvalidParams, &e__) }),
                };
                let req__ = match sdk__::provider::validate_request_value::<t__::blockchain::PowClaimableRewardsRequest>(&mut req_val__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return ::std::boxed::Box::pin(async move { sdk__::diag::failure_result(&f__) }),
                };
                let owner_addr__ = response_owner as usize;
                let out_0_addr__ = out_0__ as usize;
                let m__ = ::std::rc::Rc::clone(&self.0);
                let live__ = inv.clone();
                ::std::boxed::Box::pin(async move {
                let resp__ = match M::pow_claimable_rewards(m__, inv, req__).await {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut resp_val__ = match sdk__::provider::response_to_checked_value::<t__::blockchain::PowClaimableRewardsResponse>(&resp__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut arena__ = sdk__::arena::CallArena::new();
                let mut loc_0__: t__::C::logos_blockchain_Pow_claimable_rewards_response_t = unsafe { ::core::mem::zeroed() };
                let out_res__: ::core::result::Result<(), ::std::string::String> = (|a__: &mut sdk__::arena::CallArena| -> ::core::result::Result<(), ::std::string::String> {
                    unsafe { sdk__::convert::run_out(a__, sdk__::convert::OutFrame::new(c_out_logos_blockchain_Pow_claimable_rewards_response_t, &resp_val__, (&raw mut loc_0__).cast(), 0)) }
                })(&mut arena__);
                if false { sdk__::wipe::Wipe::wipe(&mut resp_val__); }
                if let ::core::result::Result::Err(e__) = out_res__ {
                    return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, &e__);
                }
                if let ::core::result::Result::Err(f__) = live__.check_instance() { return sdk__::diag::failure_result(&f__); }
                unsafe { *(out_0_addr__ as *mut t__::C::logos_blockchain_Pow_claimable_rewards_response_t) = loc_0__; }
                unsafe { *(owner_addr__ as *mut sdk__::abi::LogosResponseOwner) = arena__.into_owner(); }
                sdk__::diag::ok_result()
                })
            }
            28 => {
                let out_0__: *mut t__::C::logos_blockchain_Pow_start_mining_response_t = unsafe { *params[0].cast::<*mut t__::C::logos_blockchain_Pow_start_mining_response_t>() };
                if out_0__.is_null() { return ::std::boxed::Box::pin(async { sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter") }); }
                let req_res__: ::core::result::Result<sdk__::cbor::Value, ::std::string::String> = (|| -> ::core::result::Result<sdk__::cbor::Value, ::std::string::String> {
                    ::core::result::Result::Ok(sdk__::cbor::Value::Map(::std::vec::Vec::new()))
                })();
                let mut req_val__ = match req_res__ {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(e__) => return ::std::boxed::Box::pin(async move { sdk__::diag::fail(sdk__::failure::ErrorCode::InvalidParams, &e__) }),
                };
                let req__ = match sdk__::provider::validate_request_value::<t__::blockchain::PowStartMiningRequest>(&mut req_val__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return ::std::boxed::Box::pin(async move { sdk__::diag::failure_result(&f__) }),
                };
                let owner_addr__ = response_owner as usize;
                let out_0_addr__ = out_0__ as usize;
                let m__ = ::std::rc::Rc::clone(&self.0);
                let live__ = inv.clone();
                ::std::boxed::Box::pin(async move {
                let resp__ = match M::pow_start_mining(m__, inv, req__).await {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut resp_val__ = match sdk__::provider::response_to_checked_value::<t__::blockchain::PowStartMiningResponse>(&resp__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut arena__ = sdk__::arena::CallArena::new();
                let mut loc_0__: t__::C::logos_blockchain_Pow_start_mining_response_t = unsafe { ::core::mem::zeroed() };
                let out_res__: ::core::result::Result<(), ::std::string::String> = (|a__: &mut sdk__::arena::CallArena| -> ::core::result::Result<(), ::std::string::String> {
                    unsafe { sdk__::convert::run_out(a__, sdk__::convert::OutFrame::new(c_out_logos_blockchain_Pow_start_mining_response_t, &resp_val__, (&raw mut loc_0__).cast(), 0)) }
                })(&mut arena__);
                if false { sdk__::wipe::Wipe::wipe(&mut resp_val__); }
                if let ::core::result::Result::Err(e__) = out_res__ {
                    return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, &e__);
                }
                if let ::core::result::Result::Err(f__) = live__.check_instance() { return sdk__::diag::failure_result(&f__); }
                unsafe { *(out_0_addr__ as *mut t__::C::logos_blockchain_Pow_start_mining_response_t) = loc_0__; }
                unsafe { *(owner_addr__ as *mut sdk__::abi::LogosResponseOwner) = arena__.into_owner(); }
                sdk__::diag::ok_result()
                })
            }
            29 => {
                let out_0__: *mut t__::C::logos_blockchain_Pow_status_response_t = unsafe { *params[0].cast::<*mut t__::C::logos_blockchain_Pow_status_response_t>() };
                if out_0__.is_null() { return ::std::boxed::Box::pin(async { sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter") }); }
                let req_res__: ::core::result::Result<sdk__::cbor::Value, ::std::string::String> = (|| -> ::core::result::Result<sdk__::cbor::Value, ::std::string::String> {
                    ::core::result::Result::Ok(sdk__::cbor::Value::Map(::std::vec::Vec::new()))
                })();
                let mut req_val__ = match req_res__ {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(e__) => return ::std::boxed::Box::pin(async move { sdk__::diag::fail(sdk__::failure::ErrorCode::InvalidParams, &e__) }),
                };
                let req__ = match sdk__::provider::validate_request_value::<t__::blockchain::PowStatusRequest>(&mut req_val__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return ::std::boxed::Box::pin(async move { sdk__::diag::failure_result(&f__) }),
                };
                let owner_addr__ = response_owner as usize;
                let out_0_addr__ = out_0__ as usize;
                let m__ = ::std::rc::Rc::clone(&self.0);
                let live__ = inv.clone();
                ::std::boxed::Box::pin(async move {
                let resp__ = match M::pow_status(m__, inv, req__).await {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut resp_val__ = match sdk__::provider::response_to_checked_value::<t__::blockchain::PowStatusResponse>(&resp__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut arena__ = sdk__::arena::CallArena::new();
                let mut loc_0__: t__::C::logos_blockchain_Pow_status_response_t = unsafe { ::core::mem::zeroed() };
                let out_res__: ::core::result::Result<(), ::std::string::String> = (|a__: &mut sdk__::arena::CallArena| -> ::core::result::Result<(), ::std::string::String> {
                    unsafe { sdk__::convert::run_out(a__, sdk__::convert::OutFrame::new(c_out_logos_blockchain_Pow_status_response_t, &resp_val__, (&raw mut loc_0__).cast(), 0)) }
                })(&mut arena__);
                if false { sdk__::wipe::Wipe::wipe(&mut resp_val__); }
                if let ::core::result::Result::Err(e__) = out_res__ {
                    return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, &e__);
                }
                if let ::core::result::Result::Err(f__) = live__.check_instance() { return sdk__::diag::failure_result(&f__); }
                unsafe { *(out_0_addr__ as *mut t__::C::logos_blockchain_Pow_status_response_t) = loc_0__; }
                unsafe { *(owner_addr__ as *mut sdk__::abi::LogosResponseOwner) = arena__.into_owner(); }
                sdk__::diag::ok_result()
                })
            }
            30 => {
                let out_0__: *mut t__::C::logos_blockchain_Pow_stop_mining_response_t = unsafe { *params[0].cast::<*mut t__::C::logos_blockchain_Pow_stop_mining_response_t>() };
                if out_0__.is_null() { return ::std::boxed::Box::pin(async { sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter") }); }
                let req_res__: ::core::result::Result<sdk__::cbor::Value, ::std::string::String> = (|| -> ::core::result::Result<sdk__::cbor::Value, ::std::string::String> {
                    ::core::result::Result::Ok(sdk__::cbor::Value::Map(::std::vec::Vec::new()))
                })();
                let mut req_val__ = match req_res__ {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(e__) => return ::std::boxed::Box::pin(async move { sdk__::diag::fail(sdk__::failure::ErrorCode::InvalidParams, &e__) }),
                };
                let req__ = match sdk__::provider::validate_request_value::<t__::blockchain::PowStopMiningRequest>(&mut req_val__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return ::std::boxed::Box::pin(async move { sdk__::diag::failure_result(&f__) }),
                };
                let owner_addr__ = response_owner as usize;
                let out_0_addr__ = out_0__ as usize;
                let m__ = ::std::rc::Rc::clone(&self.0);
                let live__ = inv.clone();
                ::std::boxed::Box::pin(async move {
                let resp__ = match M::pow_stop_mining(m__, inv, req__).await {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut resp_val__ = match sdk__::provider::response_to_checked_value::<t__::blockchain::PowStopMiningResponse>(&resp__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut arena__ = sdk__::arena::CallArena::new();
                let mut loc_0__: t__::C::logos_blockchain_Pow_stop_mining_response_t = unsafe { ::core::mem::zeroed() };
                let out_res__: ::core::result::Result<(), ::std::string::String> = (|a__: &mut sdk__::arena::CallArena| -> ::core::result::Result<(), ::std::string::String> {
                    unsafe { sdk__::convert::run_out(a__, sdk__::convert::OutFrame::new(c_out_logos_blockchain_Pow_stop_mining_response_t, &resp_val__, (&raw mut loc_0__).cast(), 0)) }
                })(&mut arena__);
                if false { sdk__::wipe::Wipe::wipe(&mut resp_val__); }
                if let ::core::result::Result::Err(e__) = out_res__ {
                    return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, &e__);
                }
                if let ::core::result::Result::Err(f__) = live__.check_instance() { return sdk__::diag::failure_result(&f__); }
                unsafe { *(out_0_addr__ as *mut t__::C::logos_blockchain_Pow_stop_mining_response_t) = loc_0__; }
                unsafe { *(owner_addr__ as *mut sdk__::abi::LogosResponseOwner) = arena__.into_owner(); }
                sdk__::diag::ok_result()
                })
            }
            31 => {
                let out_1__: *mut t__::C::logos_blockchain_Spend_status_response_t = unsafe { *params[1].cast::<*mut t__::C::logos_blockchain_Spend_status_response_t>() };
                if out_1__.is_null() { return ::std::boxed::Box::pin(async { sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter") }); }
                let req_res__: ::core::result::Result<sdk__::cbor::Value, ::std::string::String> = (|| -> ::core::result::Result<sdk__::cbor::Value, ::std::string::String> {
                    let mut entries__ = sdk__::convert::PartialMap::new(1);
                    let ptr__: *const t__::C::logos_blockchain_Request_id_t = unsafe { *params[0].cast::<*const t__::C::logos_blockchain_Request_id_t>() }; let ptr__ = sdk__::arena::present(ptr__)?; let v__ = unsafe { sdk__::convert::run_in(sdk__::convert::InFrame::new(c_in_logos_blockchain_Request_id_t, ptr__.cast(), 1))? }; entries__.entry("request_id", v__);
                    ::core::result::Result::Ok(entries__.finish())
                })();
                let mut req_val__ = match req_res__ {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(e__) => return ::std::boxed::Box::pin(async move { sdk__::diag::fail(sdk__::failure::ErrorCode::InvalidParams, &e__) }),
                };
                let req__ = match sdk__::provider::validate_request_value::<t__::blockchain::SpendStatusRequest>(&mut req_val__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return ::std::boxed::Box::pin(async move { sdk__::diag::failure_result(&f__) }),
                };
                let owner_addr__ = response_owner as usize;
                let out_1_addr__ = out_1__ as usize;
                let m__ = ::std::rc::Rc::clone(&self.0);
                let live__ = inv.clone();
                ::std::boxed::Box::pin(async move {
                let resp__ = match M::spend_status(m__, inv, req__).await {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut resp_val__ = match sdk__::provider::response_to_checked_value::<t__::blockchain::SpendStatusResponse>(&resp__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut arena__ = sdk__::arena::CallArena::new();
                let mut loc_1__: t__::C::logos_blockchain_Spend_status_response_t = unsafe { ::core::mem::zeroed() };
                let out_res__: ::core::result::Result<(), ::std::string::String> = (|a__: &mut sdk__::arena::CallArena| -> ::core::result::Result<(), ::std::string::String> {
                    unsafe { sdk__::convert::run_out(a__, sdk__::convert::OutFrame::new(c_out_logos_blockchain_Spend_status_response_t, &resp_val__, (&raw mut loc_1__).cast(), 0)) }
                })(&mut arena__);
                if false { sdk__::wipe::Wipe::wipe(&mut resp_val__); }
                if let ::core::result::Result::Err(e__) = out_res__ {
                    return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, &e__);
                }
                if let ::core::result::Result::Err(f__) = live__.check_instance() { return sdk__::diag::failure_result(&f__); }
                unsafe { *(out_1_addr__ as *mut t__::C::logos_blockchain_Spend_status_response_t) = loc_1__; }
                unsafe { *(owner_addr__ as *mut sdk__::abi::LogosResponseOwner) = arena__.into_owner(); }
                sdk__::diag::ok_result()
                })
            }
            32 => {
                let out_1__: *mut t__::C::logos_blockchain_Submit_signed_transaction_response_t = unsafe { *params[1].cast::<*mut t__::C::logos_blockchain_Submit_signed_transaction_response_t>() };
                if out_1__.is_null() { return ::std::boxed::Box::pin(async { sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter") }); }
                let req_res__: ::core::result::Result<sdk__::cbor::Value, ::std::string::String> = (|| -> ::core::result::Result<sdk__::cbor::Value, ::std::string::String> {
                    let mut entries__ = sdk__::convert::PartialMap::new(1);
                    let ptr__: *const t__::C::logos_blockchain_Transaction_data_t = unsafe { *params[0].cast::<*const t__::C::logos_blockchain_Transaction_data_t>() }; let ptr__ = sdk__::arena::present(ptr__)?; let v__ = unsafe { sdk__::convert::run_in(sdk__::convert::InFrame::new(c_in_logos_blockchain_Transaction_data_t, ptr__.cast(), 1))? }; entries__.entry("transaction", v__);
                    ::core::result::Result::Ok(entries__.finish())
                })();
                let mut req_val__ = match req_res__ {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(e__) => return ::std::boxed::Box::pin(async move { sdk__::diag::fail(sdk__::failure::ErrorCode::InvalidParams, &e__) }),
                };
                let req__ = match sdk__::provider::validate_request_value::<t__::blockchain::SubmitSignedTransactionRequest>(&mut req_val__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return ::std::boxed::Box::pin(async move { sdk__::diag::failure_result(&f__) }),
                };
                let owner_addr__ = response_owner as usize;
                let out_1_addr__ = out_1__ as usize;
                let m__ = ::std::rc::Rc::clone(&self.0);
                let live__ = inv.clone();
                ::std::boxed::Box::pin(async move {
                let resp__ = match M::submit_signed_transaction(m__, inv, req__).await {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut resp_val__ = match sdk__::provider::response_to_checked_value::<t__::blockchain::SubmitSignedTransactionResponse>(&resp__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut arena__ = sdk__::arena::CallArena::new();
                let mut loc_1__: t__::C::logos_blockchain_Submit_signed_transaction_response_t = unsafe { ::core::mem::zeroed() };
                let out_res__: ::core::result::Result<(), ::std::string::String> = (|a__: &mut sdk__::arena::CallArena| -> ::core::result::Result<(), ::std::string::String> {
                    unsafe { sdk__::convert::run_out(a__, sdk__::convert::OutFrame::new(c_out_logos_blockchain_Submit_signed_transaction_response_t, &resp_val__, (&raw mut loc_1__).cast(), 0)) }
                })(&mut arena__);
                if false { sdk__::wipe::Wipe::wipe(&mut resp_val__); }
                if let ::core::result::Result::Err(e__) = out_res__ {
                    return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, &e__);
                }
                if let ::core::result::Result::Err(f__) = live__.check_instance() { return sdk__::diag::failure_result(&f__); }
                unsafe { *(out_1_addr__ as *mut t__::C::logos_blockchain_Submit_signed_transaction_response_t) = loc_1__; }
                unsafe { *(owner_addr__ as *mut sdk__::abi::LogosResponseOwner) = arena__.into_owner(); }
                sdk__::diag::ok_result()
                })
            }
            33 => {
                let out_0__: *mut t__::C::logos_blockchain_Time_info_response_t = unsafe { *params[0].cast::<*mut t__::C::logos_blockchain_Time_info_response_t>() };
                if out_0__.is_null() { return ::std::boxed::Box::pin(async { sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter") }); }
                let req_res__: ::core::result::Result<sdk__::cbor::Value, ::std::string::String> = (|| -> ::core::result::Result<sdk__::cbor::Value, ::std::string::String> {
                    ::core::result::Result::Ok(sdk__::cbor::Value::Map(::std::vec::Vec::new()))
                })();
                let mut req_val__ = match req_res__ {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(e__) => return ::std::boxed::Box::pin(async move { sdk__::diag::fail(sdk__::failure::ErrorCode::InvalidParams, &e__) }),
                };
                let req__ = match sdk__::provider::validate_request_value::<t__::blockchain::TimeInfoRequest>(&mut req_val__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return ::std::boxed::Box::pin(async move { sdk__::diag::failure_result(&f__) }),
                };
                let owner_addr__ = response_owner as usize;
                let out_0_addr__ = out_0__ as usize;
                let m__ = ::std::rc::Rc::clone(&self.0);
                let live__ = inv.clone();
                ::std::boxed::Box::pin(async move {
                let resp__ = match M::time_info(m__, inv, req__).await {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut resp_val__ = match sdk__::provider::response_to_checked_value::<t__::blockchain::TimeInfoResponse>(&resp__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut arena__ = sdk__::arena::CallArena::new();
                let mut loc_0__: t__::C::logos_blockchain_Time_info_response_t = unsafe { ::core::mem::zeroed() };
                let out_res__: ::core::result::Result<(), ::std::string::String> = (|a__: &mut sdk__::arena::CallArena| -> ::core::result::Result<(), ::std::string::String> {
                    unsafe { sdk__::convert::run_out(a__, sdk__::convert::OutFrame::new(c_out_logos_blockchain_Time_info_response_t, &resp_val__, (&raw mut loc_0__).cast(), 0)) }
                })(&mut arena__);
                if false { sdk__::wipe::Wipe::wipe(&mut resp_val__); }
                if let ::core::result::Result::Err(e__) = out_res__ {
                    return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, &e__);
                }
                if let ::core::result::Result::Err(f__) = live__.check_instance() { return sdk__::diag::failure_result(&f__); }
                unsafe { *(out_0_addr__ as *mut t__::C::logos_blockchain_Time_info_response_t) = loc_0__; }
                unsafe { *(owner_addr__ as *mut sdk__::abi::LogosResponseOwner) = arena__.into_owner(); }
                sdk__::diag::ok_result()
                })
            }
            34 => {
                let out_1__: *mut t__::C::logos_blockchain_Transaction_response_t = unsafe { *params[1].cast::<*mut t__::C::logos_blockchain_Transaction_response_t>() };
                if out_1__.is_null() { return ::std::boxed::Box::pin(async { sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter") }); }
                let req_res__: ::core::result::Result<sdk__::cbor::Value, ::std::string::String> = (|| -> ::core::result::Result<sdk__::cbor::Value, ::std::string::String> {
                    let mut entries__ = sdk__::convert::PartialMap::new(1);
                    let ptr__: *const t__::C::logos_blockchain_Hash_t = unsafe { *params[0].cast::<*const t__::C::logos_blockchain_Hash_t>() }; let ptr__ = sdk__::arena::present(ptr__)?; let v__ = unsafe { sdk__::convert::run_in(sdk__::convert::InFrame::new(c_in_logos_blockchain_Hash_t, ptr__.cast(), 1))? }; entries__.entry("hash", v__);
                    ::core::result::Result::Ok(entries__.finish())
                })();
                let mut req_val__ = match req_res__ {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(e__) => return ::std::boxed::Box::pin(async move { sdk__::diag::fail(sdk__::failure::ErrorCode::InvalidParams, &e__) }),
                };
                let req__ = match sdk__::provider::validate_request_value::<t__::blockchain::TransactionRequest>(&mut req_val__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return ::std::boxed::Box::pin(async move { sdk__::diag::failure_result(&f__) }),
                };
                let owner_addr__ = response_owner as usize;
                let out_1_addr__ = out_1__ as usize;
                let m__ = ::std::rc::Rc::clone(&self.0);
                let live__ = inv.clone();
                ::std::boxed::Box::pin(async move {
                let resp__ = match M::transaction(m__, inv, req__).await {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut resp_val__ = match sdk__::provider::response_to_checked_value::<t__::blockchain::TransactionResponse>(&resp__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut arena__ = sdk__::arena::CallArena::new();
                let mut loc_1__: t__::C::logos_blockchain_Transaction_response_t = unsafe { ::core::mem::zeroed() };
                let out_res__: ::core::result::Result<(), ::std::string::String> = (|a__: &mut sdk__::arena::CallArena| -> ::core::result::Result<(), ::std::string::String> {
                    unsafe { sdk__::convert::run_out(a__, sdk__::convert::OutFrame::new(c_out_logos_blockchain_Transaction_response_t, &resp_val__, (&raw mut loc_1__).cast(), 0)) }
                })(&mut arena__);
                if false { sdk__::wipe::Wipe::wipe(&mut resp_val__); }
                if let ::core::result::Result::Err(e__) = out_res__ {
                    return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, &e__);
                }
                if let ::core::result::Result::Err(f__) = live__.check_instance() { return sdk__::diag::failure_result(&f__); }
                unsafe { *(out_1_addr__ as *mut t__::C::logos_blockchain_Transaction_response_t) = loc_1__; }
                unsafe { *(owner_addr__ as *mut sdk__::abi::LogosResponseOwner) = arena__.into_owner(); }
                sdk__::diag::ok_result()
                })
            }
            35 => {
                let out_8__: *mut t__::C::logos_blockchain_Transfer_funds_response_t = unsafe { *params[8].cast::<*mut t__::C::logos_blockchain_Transfer_funds_response_t>() };
                if out_8__.is_null() { return ::std::boxed::Box::pin(async { sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter") }); }
                let req_res__: ::core::result::Result<sdk__::cbor::Value, ::std::string::String> = (|| -> ::core::result::Result<sdk__::cbor::Value, ::std::string::String> {
                    let mut entries__ = sdk__::convert::PartialMap::new(6);
                    let val__: u64 = unsafe { *params[0].cast::<u64>() }; entries__.entry("amount", sdk__::cbor::Value::Uint(val__));
                    let ptr__: *const t__::C::logos_blockchain_Key_t = unsafe { *params[1].cast::<*const t__::C::logos_blockchain_Key_t>() }; let ptr__ = sdk__::arena::present(ptr__)?; let v__ = unsafe { sdk__::convert::run_in(sdk__::convert::InFrame::new(c_in_logos_blockchain_Key_t, ptr__.cast(), 1))? }; entries__.entry("change_public_key", v__);
                    let lp__: *const t__::C::logos_blockchain_Key_t = unsafe { *params[2].cast::<*const t__::C::logos_blockchain_Key_t>() }; let lc__: usize = unsafe { *params[3].cast::<usize>() }; let n__ = sdk__::arena::counted(lp__, lc__)?; let mut xs__ = sdk__::convert::PartialArray::new(n__); for i__ in 0..n__ { let v__ = unsafe { sdk__::convert::run_in(sdk__::convert::InFrame::new(c_in_logos_blockchain_Key_t, lp__.add(i__).cast(), 2))? }; xs__.push(v__); } entries__.entry("funding_public_keys", xs__.finish());
                    let ptr__: *const t__::C::logos_blockchain_Key_t = unsafe { *params[4].cast::<*const t__::C::logos_blockchain_Key_t>() }; let ptr__ = sdk__::arena::present(ptr__)?; let v__ = unsafe { sdk__::convert::run_in(sdk__::convert::InFrame::new(c_in_logos_blockchain_Key_t, ptr__.cast(), 1))? }; entries__.entry("recipient_public_key", v__);
                    let ptr__: *const t__::C::logos_blockchain_Request_id_t = unsafe { *params[5].cast::<*const t__::C::logos_blockchain_Request_id_t>() }; let ptr__ = sdk__::arena::present(ptr__)?; let v__ = unsafe { sdk__::convert::run_in(sdk__::convert::InFrame::new(c_in_logos_blockchain_Request_id_t, ptr__.cast(), 1))? }; entries__.entry("request_id", v__);
                    let pres__ = unsafe { *params[6].cast::<bool>() }; if pres__ { let ptr__: *const t__::C::logos_blockchain_Header_id_t = unsafe { *params[7].cast::<*const t__::C::logos_blockchain_Header_id_t>() }; let ptr__ = sdk__::arena::present(ptr__)?; let v__ = unsafe { sdk__::convert::run_in(sdk__::convert::InFrame::new(c_in_logos_blockchain_Header_id_t, ptr__.cast(), 1))? }; entries__.entry("tip", v__); }
                    ::core::result::Result::Ok(entries__.finish())
                })();
                let mut req_val__ = match req_res__ {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(e__) => return ::std::boxed::Box::pin(async move { sdk__::diag::fail(sdk__::failure::ErrorCode::InvalidParams, &e__) }),
                };
                let req__ = match sdk__::provider::validate_request_value::<t__::blockchain::TransferFundsRequest>(&mut req_val__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return ::std::boxed::Box::pin(async move { sdk__::diag::failure_result(&f__) }),
                };
                let owner_addr__ = response_owner as usize;
                let out_8_addr__ = out_8__ as usize;
                let m__ = ::std::rc::Rc::clone(&self.0);
                let live__ = inv.clone();
                ::std::boxed::Box::pin(async move {
                let resp__ = match M::transfer_funds(m__, inv, req__).await {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut resp_val__ = match sdk__::provider::response_to_checked_value::<t__::blockchain::TransferFundsResponse>(&resp__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut arena__ = sdk__::arena::CallArena::new();
                let mut loc_8__: t__::C::logos_blockchain_Transfer_funds_response_t = unsafe { ::core::mem::zeroed() };
                let out_res__: ::core::result::Result<(), ::std::string::String> = (|a__: &mut sdk__::arena::CallArena| -> ::core::result::Result<(), ::std::string::String> {
                    unsafe { sdk__::convert::run_out(a__, sdk__::convert::OutFrame::new(c_out_logos_blockchain_Transfer_funds_response_t, &resp_val__, (&raw mut loc_8__).cast(), 0)) }
                })(&mut arena__);
                if false { sdk__::wipe::Wipe::wipe(&mut resp_val__); }
                if let ::core::result::Result::Err(e__) = out_res__ {
                    return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, &e__);
                }
                if let ::core::result::Result::Err(f__) = live__.check_instance() { return sdk__::diag::failure_result(&f__); }
                unsafe { *(out_8_addr__ as *mut t__::C::logos_blockchain_Transfer_funds_response_t) = loc_8__; }
                unsafe { *(owner_addr__ as *mut sdk__::abi::LogosResponseOwner) = arena__.into_owner(); }
                sdk__::diag::ok_result()
                })
            }
            36 => {
                let out_10__: *mut t__::C::logos_blockchain_Wallet_fund_tx_response_t = unsafe { *params[10].cast::<*mut t__::C::logos_blockchain_Wallet_fund_tx_response_t>() };
                if out_10__.is_null() { return ::std::boxed::Box::pin(async { sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter") }); }
                let req_res__: ::core::result::Result<sdk__::cbor::Value, ::std::string::String> = (|| -> ::core::result::Result<sdk__::cbor::Value, ::std::string::String> {
                    let mut entries__ = sdk__::convert::PartialMap::new(6);
                    let ptr__: *const t__::C::logos_blockchain_Key_t = unsafe { *params[0].cast::<*const t__::C::logos_blockchain_Key_t>() }; let ptr__ = sdk__::arena::present(ptr__)?; let v__ = unsafe { sdk__::convert::run_in(sdk__::convert::InFrame::new(c_in_logos_blockchain_Key_t, ptr__.cast(), 1))? }; entries__.entry("change_public_key", v__);
                    let lp__: *const t__::C::logos_blockchain_Key_t = unsafe { *params[1].cast::<*const t__::C::logos_blockchain_Key_t>() }; let lc__: usize = unsafe { *params[2].cast::<usize>() }; let n__ = sdk__::arena::counted(lp__, lc__)?; let mut xs__ = sdk__::convert::PartialArray::new(n__); for i__ in 0..n__ { let v__ = unsafe { sdk__::convert::run_in(sdk__::convert::InFrame::new(c_in_logos_blockchain_Key_t, lp__.add(i__).cast(), 2))? }; xs__.push(v__); } entries__.entry("funding_public_keys", xs__.finish());
                    let val__: u64 = unsafe { *params[3].cast::<u64>() }; entries__.entry("max_tx_fee", sdk__::cbor::Value::Uint(val__));
                    let lp__: *const t__::C::logos_blockchain_Op_t = unsafe { *params[4].cast::<*const t__::C::logos_blockchain_Op_t>() }; let lc__: usize = unsafe { *params[5].cast::<usize>() }; let n__ = sdk__::arena::counted(lp__, lc__)?; let mut xs__ = sdk__::convert::PartialArray::new(n__); for i__ in 0..n__ { let v__ = unsafe { sdk__::convert::run_in(sdk__::convert::InFrame::new(c_in_logos_blockchain_Op_t, lp__.add(i__).cast(), 2))? }; xs__.push(v__); } entries__.entry("ops", xs__.finish());
                    let pres__ = unsafe { *params[6].cast::<bool>() }; if pres__ { let val__: u64 = unsafe { *params[7].cast::<u64>() }; entries__.entry("priority_fee_percent", sdk__::cbor::Value::Uint(val__)); }
                    let pres__ = unsafe { *params[8].cast::<bool>() }; if pres__ { let ptr__: *const t__::C::logos_blockchain_Header_id_t = unsafe { *params[9].cast::<*const t__::C::logos_blockchain_Header_id_t>() }; let ptr__ = sdk__::arena::present(ptr__)?; let v__ = unsafe { sdk__::convert::run_in(sdk__::convert::InFrame::new(c_in_logos_blockchain_Header_id_t, ptr__.cast(), 1))? }; entries__.entry("tip", v__); }
                    ::core::result::Result::Ok(entries__.finish())
                })();
                let mut req_val__ = match req_res__ {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(e__) => return ::std::boxed::Box::pin(async move { sdk__::diag::fail(sdk__::failure::ErrorCode::InvalidParams, &e__) }),
                };
                let req__ = match sdk__::provider::validate_request_value::<t__::blockchain::WalletFundTxRequest>(&mut req_val__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return ::std::boxed::Box::pin(async move { sdk__::diag::failure_result(&f__) }),
                };
                let owner_addr__ = response_owner as usize;
                let out_10_addr__ = out_10__ as usize;
                let m__ = ::std::rc::Rc::clone(&self.0);
                let live__ = inv.clone();
                ::std::boxed::Box::pin(async move {
                let resp__ = match M::wallet_fund_tx(m__, inv, req__).await {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut resp_val__ = match sdk__::provider::response_to_checked_value::<t__::blockchain::WalletFundTxResponse>(&resp__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut arena__ = sdk__::arena::CallArena::new();
                let mut loc_10__: t__::C::logos_blockchain_Wallet_fund_tx_response_t = unsafe { ::core::mem::zeroed() };
                let out_res__: ::core::result::Result<(), ::std::string::String> = (|a__: &mut sdk__::arena::CallArena| -> ::core::result::Result<(), ::std::string::String> {
                    unsafe { sdk__::convert::run_out(a__, sdk__::convert::OutFrame::new(c_out_logos_blockchain_Wallet_fund_tx_response_t, &resp_val__, (&raw mut loc_10__).cast(), 0)) }
                })(&mut arena__);
                if false { sdk__::wipe::Wipe::wipe(&mut resp_val__); }
                if let ::core::result::Result::Err(e__) = out_res__ {
                    return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, &e__);
                }
                if let ::core::result::Result::Err(f__) = live__.check_instance() { return sdk__::diag::failure_result(&f__); }
                unsafe { *(out_10_addr__ as *mut t__::C::logos_blockchain_Wallet_fund_tx_response_t) = loc_10__; }
                unsafe { *(owner_addr__ as *mut sdk__::abi::LogosResponseOwner) = arena__.into_owner(); }
                sdk__::diag::ok_result()
                })
            }
            37 => {
                let out_3__: *mut t__::C::logos_blockchain_Wallet_notes_response_t = unsafe { *params[3].cast::<*mut t__::C::logos_blockchain_Wallet_notes_response_t>() };
                if out_3__.is_null() { return ::std::boxed::Box::pin(async { sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter") }); }
                let req_res__: ::core::result::Result<sdk__::cbor::Value, ::std::string::String> = (|| -> ::core::result::Result<sdk__::cbor::Value, ::std::string::String> {
                    let mut entries__ = sdk__::convert::PartialMap::new(2);
                    let ptr__: *const t__::C::logos_blockchain_Key_t = unsafe { *params[0].cast::<*const t__::C::logos_blockchain_Key_t>() }; let ptr__ = sdk__::arena::present(ptr__)?; let v__ = unsafe { sdk__::convert::run_in(sdk__::convert::InFrame::new(c_in_logos_blockchain_Key_t, ptr__.cast(), 1))? }; entries__.entry("address", v__);
                    let pres__ = unsafe { *params[1].cast::<bool>() }; if pres__ { let ptr__: *const t__::C::logos_blockchain_Header_id_t = unsafe { *params[2].cast::<*const t__::C::logos_blockchain_Header_id_t>() }; let ptr__ = sdk__::arena::present(ptr__)?; let v__ = unsafe { sdk__::convert::run_in(sdk__::convert::InFrame::new(c_in_logos_blockchain_Header_id_t, ptr__.cast(), 1))? }; entries__.entry("tip", v__); }
                    ::core::result::Result::Ok(entries__.finish())
                })();
                let mut req_val__ = match req_res__ {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(e__) => return ::std::boxed::Box::pin(async move { sdk__::diag::fail(sdk__::failure::ErrorCode::InvalidParams, &e__) }),
                };
                let req__ = match sdk__::provider::validate_request_value::<t__::blockchain::WalletNotesRequest>(&mut req_val__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return ::std::boxed::Box::pin(async move { sdk__::diag::failure_result(&f__) }),
                };
                let owner_addr__ = response_owner as usize;
                let out_3_addr__ = out_3__ as usize;
                let m__ = ::std::rc::Rc::clone(&self.0);
                let live__ = inv.clone();
                ::std::boxed::Box::pin(async move {
                let resp__ = match M::wallet_notes(m__, inv, req__).await {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut resp_val__ = match sdk__::provider::response_to_checked_value::<t__::blockchain::WalletNotesResponse>(&resp__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut arena__ = sdk__::arena::CallArena::new();
                let mut loc_3__: t__::C::logos_blockchain_Wallet_notes_response_t = unsafe { ::core::mem::zeroed() };
                let out_res__: ::core::result::Result<(), ::std::string::String> = (|a__: &mut sdk__::arena::CallArena| -> ::core::result::Result<(), ::std::string::String> {
                    unsafe { sdk__::convert::run_out(a__, sdk__::convert::OutFrame::new(c_out_logos_blockchain_Wallet_notes_response_t, &resp_val__, (&raw mut loc_3__).cast(), 0)) }
                })(&mut arena__);
                if false { sdk__::wipe::Wipe::wipe(&mut resp_val__); }
                if let ::core::result::Result::Err(e__) = out_res__ {
                    return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, &e__);
                }
                if let ::core::result::Result::Err(f__) = live__.check_instance() { return sdk__::diag::failure_result(&f__); }
                unsafe { *(out_3_addr__ as *mut t__::C::logos_blockchain_Wallet_notes_response_t) = loc_3__; }
                unsafe { *(owner_addr__ as *mut sdk__::abi::LogosResponseOwner) = arena__.into_owner(); }
                sdk__::diag::ok_result()
                })
            }
            38 => {
                let out_0__: *mut t__::C::logos_lcn_NS_metrics_source_Collect_metrics_response_t = unsafe { *params[0].cast::<*mut t__::C::logos_lcn_NS_metrics_source_Collect_metrics_response_t>() };
                if out_0__.is_null() { return ::std::boxed::Box::pin(async { sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter") }); }
                let req_res__: ::core::result::Result<sdk__::cbor::Value, ::std::string::String> = (|| -> ::core::result::Result<sdk__::cbor::Value, ::std::string::String> {
                    ::core::result::Result::Ok(sdk__::cbor::Value::Map(::std::vec::Vec::new()))
                })();
                let mut req_val__ = match req_res__ {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(e__) => return ::std::boxed::Box::pin(async move { sdk__::diag::fail(sdk__::failure::ErrorCode::InvalidParams, &e__) }),
                };
                let req__ = match sdk__::provider::validate_request_value::<t__::lcn::metrics_source::CollectMetricsRequest>(&mut req_val__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return ::std::boxed::Box::pin(async move { sdk__::diag::failure_result(&f__) }),
                };
                let owner_addr__ = response_owner as usize;
                let out_0_addr__ = out_0__ as usize;
                let m__ = ::std::rc::Rc::clone(&self.0);
                let live__ = inv.clone();
                ::std::boxed::Box::pin(async move {
                let resp__ = match M::collect_metrics(m__, inv, req__).await {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut resp_val__ = match sdk__::provider::response_to_checked_value::<t__::lcn::metrics_source::CollectMetricsResponse>(&resp__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut arena__ = sdk__::arena::CallArena::new();
                let mut loc_0__: t__::C::logos_lcn_NS_metrics_source_Collect_metrics_response_t = unsafe { ::core::mem::zeroed() };
                let out_res__: ::core::result::Result<(), ::std::string::String> = (|a__: &mut sdk__::arena::CallArena| -> ::core::result::Result<(), ::std::string::String> {
                    unsafe { sdk__::convert::run_out(a__, sdk__::convert::OutFrame::new(c_out_logos_lcn_NS_metrics_source_Collect_metrics_response_t, &resp_val__, (&raw mut loc_0__).cast(), 0)) }
                })(&mut arena__);
                if false { sdk__::wipe::Wipe::wipe(&mut resp_val__); }
                if let ::core::result::Result::Err(e__) = out_res__ {
                    return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, &e__);
                }
                if let ::core::result::Result::Err(f__) = live__.check_instance() { return sdk__::diag::failure_result(&f__); }
                unsafe { *(out_0_addr__ as *mut t__::C::logos_lcn_NS_metrics_source_Collect_metrics_response_t) = loc_0__; }
                unsafe { *(owner_addr__ as *mut sdk__::abi::LogosResponseOwner) = arena__.into_owner(); }
                sdk__::diag::ok_result()
                })
            }
            39 => {
                let out_0__: *mut t__::C::logos_lcn_NS_metrics_source_Collect_open_metrics_text_response_t = unsafe { *params[0].cast::<*mut t__::C::logos_lcn_NS_metrics_source_Collect_open_metrics_text_response_t>() };
                if out_0__.is_null() { return ::std::boxed::Box::pin(async { sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter") }); }
                let req_res__: ::core::result::Result<sdk__::cbor::Value, ::std::string::String> = (|| -> ::core::result::Result<sdk__::cbor::Value, ::std::string::String> {
                    ::core::result::Result::Ok(sdk__::cbor::Value::Map(::std::vec::Vec::new()))
                })();
                let mut req_val__ = match req_res__ {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(e__) => return ::std::boxed::Box::pin(async move { sdk__::diag::fail(sdk__::failure::ErrorCode::InvalidParams, &e__) }),
                };
                let req__ = match sdk__::provider::validate_request_value::<t__::lcn::metrics_source::CollectOpenMetricsTextRequest>(&mut req_val__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return ::std::boxed::Box::pin(async move { sdk__::diag::failure_result(&f__) }),
                };
                let owner_addr__ = response_owner as usize;
                let out_0_addr__ = out_0__ as usize;
                let m__ = ::std::rc::Rc::clone(&self.0);
                let live__ = inv.clone();
                ::std::boxed::Box::pin(async move {
                let resp__ = match M::collect_open_metrics_text(m__, inv, req__).await {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut resp_val__ = match sdk__::provider::response_to_checked_value::<t__::lcn::metrics_source::CollectOpenMetricsTextResponse>(&resp__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut arena__ = sdk__::arena::CallArena::new();
                let mut loc_0__: t__::C::logos_lcn_NS_metrics_source_Collect_open_metrics_text_response_t = unsafe { ::core::mem::zeroed() };
                let out_res__: ::core::result::Result<(), ::std::string::String> = (|a__: &mut sdk__::arena::CallArena| -> ::core::result::Result<(), ::std::string::String> {
                    unsafe { sdk__::convert::run_out(a__, sdk__::convert::OutFrame::new(c_out_logos_lcn_NS_metrics_source_Collect_open_metrics_text_response_t, &resp_val__, (&raw mut loc_0__).cast(), 0)) }
                })(&mut arena__);
                if false { sdk__::wipe::Wipe::wipe(&mut resp_val__); }
                if let ::core::result::Result::Err(e__) = out_res__ {
                    return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, &e__);
                }
                if let ::core::result::Result::Err(f__) = live__.check_instance() { return sdk__::diag::failure_result(&f__); }
                unsafe { *(out_0_addr__ as *mut t__::C::logos_lcn_NS_metrics_source_Collect_open_metrics_text_response_t) = loc_0__; }
                unsafe { *(owner_addr__ as *mut sdk__::abi::LogosResponseOwner) = arena__.into_owner(); }
                sdk__::diag::ok_result()
                })
            }
            _ => ::std::boxed::Box::pin(async { sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "unknown typed method index") }),
        }
    }
}
