#![allow(unsafe_code, warnings)]

pub mod blockchain_module_types;
pub mod blockchain_module_provider;
pub mod blockchain_module_module;

pub type Hooks = ::logos_sdk::async_provider::ConfinedHooks<
    blockchain_module_provider::ConfinedRuntime<crate::module::BlockchainModule>,
>;
