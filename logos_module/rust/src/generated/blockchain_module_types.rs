// blockchain_module_types.rs: the Rust types, codec and schema of the blockchain_module description,
// rendered by logos-sdk-gen from description format version 1. Do not edit.
#![allow(dead_code, missing_docs, missing_debug_implementations, missing_copy_implementations, non_camel_case_types, non_snake_case, non_upper_case_globals, unreachable_pub, unused_braces, unused_imports, unused_mut, unused_parens, unused_unsafe, unused_qualifications, unused_results, unused_variables, trivial_casts, trivial_numeric_casts, clippy::all, clippy::pedantic, clippy::nursery, clippy::restriction)]

/// The pins the description was described under.
#[rustfmt::skip]
pub static CONTEXT: ::logos_sdk::schema::Context = ::logos_sdk::schema::Context { spec_revision: "513c8faaeac02b35eb091ba41b5ee12f9cb6262e", commitment_model: "logos.commitment-model.2026-10", hash_profile: "logos.hash-profile.2026-08.choice-index", hash_suite: "logos.hash-suite.blake3-256", common_root: [0x10, 0x58, 0xe9, 0xbc, 0x16, 0x4d, 0xcc, 0xb4, 0xad, 0xa7, 0x98, 0xbe, 0xd8, 0x93, 0xd9, 0xf7, 0xf0, 0xdb, 0x70, 0xed, 0x4c, 0x76, 0xfb, 0xa6, 0x09, 0xb9, 0x55, 0x89, 0xa7, 0x2f, 0x0d, 0x8f], c_mapping_revision: 7 };

/// The primary contract's schema root (COMMITMENT §9.1).
#[rustfmt::skip]
pub const PRIMARY_ROOT: [u8; 32] = [0x62, 0xb5, 0x2e, 0x95, 0x16, 0xae, 0x74, 0xb3, 0x80, 0x89, 0x32, 0xc1, 0x12, 0x81, 0xe3, 0x42, 0x05, 0x9d, 0x0b, 0x44, 0xf9, 0xbd, 0xf4, 0x47, 0x08, 0x39, 0x0b, 0x45, 0xa7, 0xd1, 0x93, 0x9e];

/// The module blockchain_module's exported symbols, by kind, in order (INTERFACE §2.4, §2.6).
#[rustfmt::skip]
pub const EXPORTS: &[(&str, &str)] = &[("name", "logos_blockchain_module_MODULE_name"), ("init", "logos_blockchain_module_MODULE_init"), ("destroy", "logos_blockchain_module_MODULE_destroy"), ("call_surface", "logos_blockchain_module_MODULE_call_surface"), ("free", "logos_blockchain_module_MODULE_free"), ("dispatch", "logos_blockchain_module_MODULE_dispatch"), ("call", "logos_blockchain_module_CALL_blockchain_Add_placed_key"), ("call", "logos_blockchain_module_CALL_blockchain_Balance"), ("call", "logos_blockchain_module_CALL_blockchain_Blend_info"), ("call", "logos_blockchain_module_CALL_blockchain_Blend_join_as_core_node"), ("call", "logos_blockchain_module_CALL_blockchain_Blend_requirements"), ("call", "logos_blockchain_module_CALL_blockchain_Blend_rewards"), ("call", "logos_blockchain_module_CALL_blockchain_Blend_status"), ("call", "logos_blockchain_module_CALL_blockchain_Blend_withdraw"), ("call", "logos_blockchain_module_CALL_blockchain_Block"), ("call", "logos_blockchain_module_CALL_blockchain_Block_events"), ("call", "logos_blockchain_module_CALL_blockchain_Blocks"), ("call", "logos_blockchain_module_CALL_blockchain_Channel_deposit"), ("call", "logos_blockchain_module_CALL_blockchain_Channel_deposit_with_notes"), ("call", "logos_blockchain_module_CALL_blockchain_Channel_state"), ("call", "logos_blockchain_module_CALL_blockchain_Claimable_vouchers"), ("call", "logos_blockchain_module_CALL_blockchain_Cryptarchia_info"), ("call", "logos_blockchain_module_CALL_blockchain_Deployment_info"), ("call", "logos_blockchain_module_CALL_blockchain_Fork_digest"), ("call", "logos_blockchain_module_CALL_blockchain_Generate_key"), ("call", "logos_blockchain_module_CALL_blockchain_Known_addresses"), ("call", "logos_blockchain_module_CALL_blockchain_Leader_aged_notes"), ("call", "logos_blockchain_module_CALL_blockchain_Leader_claim"), ("call", "logos_blockchain_module_CALL_blockchain_Network_info"), ("call", "logos_blockchain_module_CALL_blockchain_Node_info"), ("call", "logos_blockchain_module_CALL_blockchain_Open_metrics"), ("call", "logos_blockchain_module_CALL_blockchain_Participation_data"), ("call", "logos_blockchain_module_CALL_blockchain_Pow_claim"), ("call", "logos_blockchain_module_CALL_blockchain_Pow_claimable_rewards"), ("call", "logos_blockchain_module_CALL_blockchain_Pow_start_mining"), ("call", "logos_blockchain_module_CALL_blockchain_Pow_status"), ("call", "logos_blockchain_module_CALL_blockchain_Pow_stop_mining"), ("call", "logos_blockchain_module_CALL_blockchain_Spend_status"), ("call", "logos_blockchain_module_CALL_blockchain_Submit_signed_transaction"), ("call", "logos_blockchain_module_CALL_blockchain_Time_info"), ("call", "logos_blockchain_module_CALL_blockchain_Transaction"), ("call", "logos_blockchain_module_CALL_blockchain_Transfer_funds"), ("call", "logos_blockchain_module_CALL_blockchain_Wallet_fund_tx"), ("call", "logos_blockchain_module_CALL_blockchain_Wallet_notes"), ("call", "logos_blockchain_module_CALL_lcn_NS_metrics_source_Collect_metrics"), ("call", "logos_blockchain_module_CALL_lcn_NS_metrics_source_Collect_open_metrics_text"), ("call", "logos_blockchain_module_CALL_blockchain_public_send_Send_terms"), ("call", "logos_blockchain_module_CALL_blockchain_public_send_Send_transaction"), ("call", "logos_blockchain_module_CALL_blockchain_public_read_Chain_effects"), ("call", "logos_blockchain_module_CALL_blockchain_public_read_Channel_view"), ("call", "logos_blockchain_module_CALL_blockchain_public_read_Raw_transaction"), ("call", "logos_blockchain_module_CALL_blockchain_public_read_Transaction_terms")];

#[rustfmt::skip]
pub mod blockchain {
use ::logos_sdk as sdk__;
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AddPlacedKeyRequest {
    pub key_type: KeyType,
    pub title: KeyTitle,
}
impl sdk__::typed::Encode for AddPlacedKeyRequest { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 2usize); sdk__::cbor::write_text(s__, "title"); sdk__::typed::Encode::encode(&self.title, s__); sdk__::cbor::write_text(s__, "key_type"); sdk__::typed::Encode::encode(&self.key_type, s__);  } }
impl sdk__::typed::FromValid for AddPlacedKeyRequest { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { key_type: <KeyType as sdk__::typed::FromValid>::from_valid(v__.get("key_type")?)?, title: <KeyTitle as sdk__::typed::FromValid>::from_valid(v__.get("title")?)?, }) } }
impl sdk__::wipe::Wipe for AddPlacedKeyRequest { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.key_type); sdk__::wipe::Wipe::wipe(&mut self.title); } }
impl sdk__::typed::Typed for AddPlacedKeyRequest { fn schema() -> &'static sdk__::schema::Node { &S__AddPlacedKeyRequest } }
pub static S__AddPlacedKeyRequest: sdk__::schema::Node = sdk__::schema::Node::Map(&F__1);
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum AddPlacedKeyResponse {
    Unavailable(AddPlacedKeyResponse_Unavailable),
    NextStartOk(AddPlacedKeyResponse_NextStartOk),
}
impl sdk__::typed::Encode for AddPlacedKeyResponse { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { match self { Self::Unavailable(x1__) => { sdk__::typed::Encode::encode(x1__, s__); } Self::NextStartOk(x1__) => { sdk__::typed::Encode::encode(x1__, s__); } } } }
impl sdk__::typed::FromValid for AddPlacedKeyResponse { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { match sdk__::schema::select_arm(&S__AddPlacedKeyResponse, v__)? { 0 => ::core::option::Option::Some(Self::Unavailable(<AddPlacedKeyResponse_Unavailable as sdk__::typed::FromValid>::from_valid(v__)?)), 1 => ::core::option::Option::Some(Self::NextStartOk(<AddPlacedKeyResponse_NextStartOk as sdk__::typed::FromValid>::from_valid(v__)?)), _ => ::core::option::Option::None } } }
impl sdk__::wipe::Wipe for AddPlacedKeyResponse { fn wipe(&mut self) { match self { Self::Unavailable(x1__) => { sdk__::wipe::Wipe::wipe(x1__); } Self::NextStartOk(x1__) => { sdk__::wipe::Wipe::wipe(x1__); } }} }
impl sdk__::typed::Typed for AddPlacedKeyResponse { fn schema() -> &'static sdk__::schema::Node { &S__AddPlacedKeyResponse } }
pub static S__AddPlacedKeyResponse: sdk__::schema::Node = sdk__::schema::Node::Choice(&I__2, &P__6);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AddPlacedKeyResponse_Unavailable {
    pub code: Code,
    pub reason: Reason,
}
impl sdk__::typed::Encode for AddPlacedKeyResponse_Unavailable { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 3usize); sdk__::cbor::write_text(s__, "code"); sdk__::typed::Encode::encode(&self.code, s__); sdk__::cbor::write_text(s__, "reason"); sdk__::typed::Encode::encode(&self.reason, s__); sdk__::cbor::write_text(s__, "status"); sdk__::cbor::write_text(s__, "unavailable");  } }
impl sdk__::typed::FromValid for AddPlacedKeyResponse_Unavailable { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { code: <Code as sdk__::typed::FromValid>::from_valid(v__.get("code")?)?, reason: <Reason as sdk__::typed::FromValid>::from_valid(v__.get("reason")?)?, }) } }
impl sdk__::wipe::Wipe for AddPlacedKeyResponse_Unavailable { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.code); sdk__::wipe::Wipe::wipe(&mut self.reason); } }
impl sdk__::typed::Typed for AddPlacedKeyResponse_Unavailable { fn schema() -> &'static sdk__::schema::Node { &S__AddPlacedKeyResponse_Unavailable } }
static S__AddPlacedKeyResponse_Unavailable: sdk__::schema::Node = sdk__::schema::Node::Map(&F__8);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AddPlacedKeyResponse_NextStartOk {
    pub public_key: Key,
    pub title: KeyTitle,
}
impl sdk__::typed::Encode for AddPlacedKeyResponse_NextStartOk { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 4usize); sdk__::cbor::write_text(s__, "title"); sdk__::typed::Encode::encode(&self.title, s__); sdk__::cbor::write_text(s__, "status"); sdk__::cbor::write_text(s__, "ok"); sdk__::cbor::write_text(s__, "applies"); sdk__::cbor::write_text(s__, "next-start"); sdk__::cbor::write_text(s__, "public_key"); sdk__::typed::Encode::encode(&self.public_key, s__);  } }
impl sdk__::typed::FromValid for AddPlacedKeyResponse_NextStartOk { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { public_key: <Key as sdk__::typed::FromValid>::from_valid(v__.get("public_key")?)?, title: <KeyTitle as sdk__::typed::FromValid>::from_valid(v__.get("title")?)?, }) } }
impl sdk__::wipe::Wipe for AddPlacedKeyResponse_NextStartOk { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.public_key); sdk__::wipe::Wipe::wipe(&mut self.title); } }
impl sdk__::typed::Typed for AddPlacedKeyResponse_NextStartOk { fn schema() -> &'static sdk__::schema::Node { &S__AddPlacedKeyResponse_NextStartOk } }
static S__AddPlacedKeyResponse_NextStartOk: sdk__::schema::Node = sdk__::schema::Node::Map(&F__11);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BalanceRequest {
    pub address: Key,
    pub tip: ::core::option::Option<HeaderId>,
}
impl sdk__::typed::Encode for BalanceRequest { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 1usize + usize::from(self.tip.is_some())); if let ::core::option::Option::Some(x1__) = &self.tip { sdk__::cbor::write_text(s__, "tip"); sdk__::typed::Encode::encode(x1__, s__); } sdk__::cbor::write_text(s__, "address"); sdk__::typed::Encode::encode(&self.address, s__);  } }
impl sdk__::typed::FromValid for BalanceRequest { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { address: <Key as sdk__::typed::FromValid>::from_valid(v__.get("address")?)?, tip: match v__.get("tip") { ::core::option::Option::Some(x1__) => ::core::option::Option::Some(<HeaderId as sdk__::typed::FromValid>::from_valid(x1__)?), ::core::option::Option::None => ::core::option::Option::None }, }) } }
impl sdk__::wipe::Wipe for BalanceRequest { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.address); if let ::core::option::Option::Some(x1__) = &mut self.tip { sdk__::wipe::Wipe::wipe(x1__); } self.tip = ::core::option::Option::None; } }
impl sdk__::typed::Typed for BalanceRequest { fn schema() -> &'static sdk__::schema::Node { &S__BalanceRequest } }
pub static S__BalanceRequest: sdk__::schema::Node = sdk__::schema::Node::Map(&F__12);
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum BalanceResponse {
    NotFound(BalanceResponse_NotFound),
    Unavailable(BalanceResponse_Unavailable),
    Ok(BalanceResponse_Ok),
}
impl sdk__::typed::Encode for BalanceResponse { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { match self { Self::NotFound(x1__) => { sdk__::typed::Encode::encode(x1__, s__); } Self::Unavailable(x1__) => { sdk__::typed::Encode::encode(x1__, s__); } Self::Ok(x1__) => { sdk__::typed::Encode::encode(x1__, s__); } } } }
impl sdk__::typed::FromValid for BalanceResponse { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { match sdk__::schema::select_arm(&S__BalanceResponse, v__)? { 0 => ::core::option::Option::Some(Self::NotFound(<BalanceResponse_NotFound as sdk__::typed::FromValid>::from_valid(v__)?)), 1 => ::core::option::Option::Some(Self::Unavailable(<BalanceResponse_Unavailable as sdk__::typed::FromValid>::from_valid(v__)?)), 2 => ::core::option::Option::Some(Self::Ok(<BalanceResponse_Ok as sdk__::typed::FromValid>::from_valid(v__)?)), _ => ::core::option::Option::None } } }
impl sdk__::wipe::Wipe for BalanceResponse { fn wipe(&mut self) { match self { Self::NotFound(x1__) => { sdk__::wipe::Wipe::wipe(x1__); } Self::Unavailable(x1__) => { sdk__::wipe::Wipe::wipe(x1__); } Self::Ok(x1__) => { sdk__::wipe::Wipe::wipe(x1__); } }} }
impl sdk__::typed::Typed for BalanceResponse { fn schema() -> &'static sdk__::schema::Node { &S__BalanceResponse } }
pub static S__BalanceResponse: sdk__::schema::Node = sdk__::schema::Node::Choice(&I__13, &P__20);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BalanceResponse_NotFound {
}
impl sdk__::typed::Encode for BalanceResponse_NotFound { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 1usize); sdk__::cbor::write_text(s__, "status"); sdk__::cbor::write_text(s__, "not-found");  } }
impl sdk__::typed::FromValid for BalanceResponse_NotFound { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { }) } }
impl sdk__::wipe::Wipe for BalanceResponse_NotFound { fn wipe(&mut self) { } }
impl sdk__::typed::Typed for BalanceResponse_NotFound { fn schema() -> &'static sdk__::schema::Node { &S__BalanceResponse_NotFound } }
static S__BalanceResponse_NotFound: sdk__::schema::Node = sdk__::schema::Node::Map(&F__22);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BalanceResponse_Unavailable {
    pub code: Code,
    pub reason: Reason,
}
impl sdk__::typed::Encode for BalanceResponse_Unavailable { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 3usize); sdk__::cbor::write_text(s__, "code"); sdk__::typed::Encode::encode(&self.code, s__); sdk__::cbor::write_text(s__, "reason"); sdk__::typed::Encode::encode(&self.reason, s__); sdk__::cbor::write_text(s__, "status"); sdk__::cbor::write_text(s__, "unavailable");  } }
impl sdk__::typed::FromValid for BalanceResponse_Unavailable { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { code: <Code as sdk__::typed::FromValid>::from_valid(v__.get("code")?)?, reason: <Reason as sdk__::typed::FromValid>::from_valid(v__.get("reason")?)?, }) } }
impl sdk__::wipe::Wipe for BalanceResponse_Unavailable { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.code); sdk__::wipe::Wipe::wipe(&mut self.reason); } }
impl sdk__::typed::Typed for BalanceResponse_Unavailable { fn schema() -> &'static sdk__::schema::Node { &S__BalanceResponse_Unavailable } }
static S__BalanceResponse_Unavailable: sdk__::schema::Node = sdk__::schema::Node::Map(&F__24);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BalanceResponse_Ok {
    pub balance: u64,
    pub tip: HeaderId,
}
impl sdk__::typed::Encode for BalanceResponse_Ok { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 3usize); sdk__::cbor::write_text(s__, "tip"); sdk__::typed::Encode::encode(&self.tip, s__); sdk__::cbor::write_text(s__, "status"); sdk__::cbor::write_text(s__, "ok"); sdk__::cbor::write_text(s__, "balance"); sdk__::cbor::write_uint(s__, *(&self.balance));  } }
impl sdk__::typed::FromValid for BalanceResponse_Ok { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { balance: (v__.get("balance")?).as_u64()?, tip: <HeaderId as sdk__::typed::FromValid>::from_valid(v__.get("tip")?)?, }) } }
impl sdk__::wipe::Wipe for BalanceResponse_Ok { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.balance); sdk__::wipe::Wipe::wipe(&mut self.tip); } }
impl sdk__::typed::Typed for BalanceResponse_Ok { fn schema() -> &'static sdk__::schema::Node { &S__BalanceResponse_Ok } }
static S__BalanceResponse_Ok: sdk__::schema::Node = sdk__::schema::Node::Map(&F__26);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BlendActivity {
    pub activity_epoch: ::core::option::Option<u32>,
    pub last_active_epoch: u32,
    pub last_fee: ::core::option::Option<u64>,
    pub proof: ProofState,
    pub proof_reason: ::core::option::Option<ProofReason>,
}
impl sdk__::typed::Encode for BlendActivity { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 2usize + usize::from(self.activity_epoch.is_some()) + usize::from(self.last_fee.is_some()) + usize::from(self.proof_reason.is_some())); sdk__::cbor::write_text(s__, "proof"); sdk__::typed::Encode::encode(&self.proof, s__); if let ::core::option::Option::Some(x1__) = &self.last_fee { sdk__::cbor::write_text(s__, "last_fee"); sdk__::cbor::write_uint(s__, *(x1__)); } if let ::core::option::Option::Some(x1__) = &self.proof_reason { sdk__::cbor::write_text(s__, "proof_reason"); sdk__::typed::Encode::encode(x1__, s__); } if let ::core::option::Option::Some(x1__) = &self.activity_epoch { sdk__::cbor::write_text(s__, "activity_epoch"); sdk__::cbor::write_uint(s__, u64::from(*(x1__))); } sdk__::cbor::write_text(s__, "last_active_epoch"); sdk__::cbor::write_uint(s__, u64::from(*(&self.last_active_epoch)));  } }
impl sdk__::typed::FromValid for BlendActivity { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { activity_epoch: match v__.get("activity_epoch") { ::core::option::Option::Some(x1__) => ::core::option::Option::Some(<u32>::try_from((x1__).as_u64()?).ok()?), ::core::option::Option::None => ::core::option::Option::None }, last_active_epoch: <u32>::try_from((v__.get("last_active_epoch")?).as_u64()?).ok()?, last_fee: match v__.get("last_fee") { ::core::option::Option::Some(x1__) => ::core::option::Option::Some((x1__).as_u64()?), ::core::option::Option::None => ::core::option::Option::None }, proof: <ProofState as sdk__::typed::FromValid>::from_valid(v__.get("proof")?)?, proof_reason: match v__.get("proof_reason") { ::core::option::Option::Some(x1__) => ::core::option::Option::Some(<ProofReason as sdk__::typed::FromValid>::from_valid(x1__)?), ::core::option::Option::None => ::core::option::Option::None }, }) } }
impl sdk__::wipe::Wipe for BlendActivity { fn wipe(&mut self) { if let ::core::option::Option::Some(x1__) = &mut self.activity_epoch { sdk__::wipe::Wipe::wipe(x1__); } self.activity_epoch = ::core::option::Option::None; sdk__::wipe::Wipe::wipe(&mut self.last_active_epoch); if let ::core::option::Option::Some(x1__) = &mut self.last_fee { sdk__::wipe::Wipe::wipe(x1__); } self.last_fee = ::core::option::Option::None; sdk__::wipe::Wipe::wipe(&mut self.proof); if let ::core::option::Option::Some(x1__) = &mut self.proof_reason { sdk__::wipe::Wipe::wipe(x1__); } self.proof_reason = ::core::option::Option::None; } }
impl sdk__::typed::Typed for BlendActivity { fn schema() -> &'static sdk__::schema::Node { &S__BlendActivity } }
pub static S__BlendActivity: sdk__::schema::Node = sdk__::schema::Node::Map(&F__27);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BlendActivityProof {
    pub epoch: u32,
    pub key_nullifier: Hash,
    pub quota_proof: Groth16Proof,
    pub selection_randomness: Hash,
    pub signing_key: Key,
}
impl sdk__::typed::Encode for BlendActivityProof { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 5usize); sdk__::cbor::write_text(s__, "epoch"); sdk__::cbor::write_uint(s__, u64::from(*(&self.epoch))); sdk__::cbor::write_text(s__, "quota_proof"); sdk__::typed::Encode::encode(&self.quota_proof, s__); sdk__::cbor::write_text(s__, "signing_key"); sdk__::typed::Encode::encode(&self.signing_key, s__); sdk__::cbor::write_text(s__, "key_nullifier"); sdk__::typed::Encode::encode(&self.key_nullifier, s__); sdk__::cbor::write_text(s__, "selection_randomness"); sdk__::typed::Encode::encode(&self.selection_randomness, s__);  } }
impl sdk__::typed::FromValid for BlendActivityProof { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { epoch: <u32>::try_from((v__.get("epoch")?).as_u64()?).ok()?, key_nullifier: <Hash as sdk__::typed::FromValid>::from_valid(v__.get("key_nullifier")?)?, quota_proof: <Groth16Proof as sdk__::typed::FromValid>::from_valid(v__.get("quota_proof")?)?, selection_randomness: <Hash as sdk__::typed::FromValid>::from_valid(v__.get("selection_randomness")?)?, signing_key: <Key as sdk__::typed::FromValid>::from_valid(v__.get("signing_key")?)?, }) } }
impl sdk__::wipe::Wipe for BlendActivityProof { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.epoch); sdk__::wipe::Wipe::wipe(&mut self.key_nullifier); sdk__::wipe::Wipe::wipe(&mut self.quota_proof); sdk__::wipe::Wipe::wipe(&mut self.selection_randomness); sdk__::wipe::Wipe::wipe(&mut self.signing_key); } }
impl sdk__::typed::Typed for BlendActivityProof { fn schema() -> &'static sdk__::schema::Node { &S__BlendActivityProof } }
pub static S__BlendActivityProof: sdk__::schema::Node = sdk__::schema::Node::Map(&F__28);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BlendCore {
    pub epoch_peers_healthy: u64,
    pub epoch_peers_total: u64,
    pub tokens_collected_in_current_epoch: u64,
}
impl sdk__::typed::Encode for BlendCore { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 3usize); sdk__::cbor::write_text(s__, "epoch_peers_total"); sdk__::cbor::write_uint(s__, *(&self.epoch_peers_total)); sdk__::cbor::write_text(s__, "epoch_peers_healthy"); sdk__::cbor::write_uint(s__, *(&self.epoch_peers_healthy)); sdk__::cbor::write_text(s__, "tokens_collected_in_current_epoch"); sdk__::cbor::write_uint(s__, *(&self.tokens_collected_in_current_epoch));  } }
impl sdk__::typed::FromValid for BlendCore { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { epoch_peers_healthy: (v__.get("epoch_peers_healthy")?).as_u64()?, epoch_peers_total: (v__.get("epoch_peers_total")?).as_u64()?, tokens_collected_in_current_epoch: (v__.get("tokens_collected_in_current_epoch")?).as_u64()?, }) } }
impl sdk__::wipe::Wipe for BlendCore { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.epoch_peers_healthy); sdk__::wipe::Wipe::wipe(&mut self.epoch_peers_total); sdk__::wipe::Wipe::wipe(&mut self.tokens_collected_in_current_epoch); } }
impl sdk__::typed::Typed for BlendCore { fn schema() -> &'static sdk__::schema::Node { &S__BlendCore } }
pub static S__BlendCore: sdk__::schema::Node = sdk__::schema::Node::Map(&F__29);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BlendCoreInfo {
    pub current_epoch_peers: ::std::vec::Vec<BlendPeer>,
    pub old_epoch_peers: ::core::option::Option<::std::vec::Vec<PeerId>>,
}
impl sdk__::typed::Encode for BlendCoreInfo { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 1usize + usize::from(self.old_epoch_peers.is_some())); if let ::core::option::Option::Some(x1__) = &self.old_epoch_peers { sdk__::cbor::write_text(s__, "old_epoch_peers"); { let l2__ = x1__; sdk__::cbor::write_array_head(s__, l2__.len()); for x2__ in l2__.iter() { sdk__::typed::Encode::encode(x2__, s__); } } } sdk__::cbor::write_text(s__, "current_epoch_peers"); { let l1__ = &self.current_epoch_peers; sdk__::cbor::write_array_head(s__, l1__.len()); for x1__ in l1__.iter() { sdk__::typed::Encode::encode(x1__, s__); } }  } }
impl sdk__::typed::FromValid for BlendCoreInfo { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { current_epoch_peers: { let xs1__ = (v__.get("current_epoch_peers")?).as_array()?; let mut o1__: ::std::vec::Vec<BlendPeer> = ::std::vec::Vec::with_capacity(xs1__.len()); for x1__ in xs1__ { o1__.push(<BlendPeer as sdk__::typed::FromValid>::from_valid(x1__)?); } o1__ }, old_epoch_peers: match v__.get("old_epoch_peers") { ::core::option::Option::Some(x1__) => ::core::option::Option::Some({ let xs2__ = (x1__).as_array()?; let mut o2__: ::std::vec::Vec<PeerId> = ::std::vec::Vec::with_capacity(xs2__.len()); for x2__ in xs2__ { o2__.push(<PeerId as sdk__::typed::FromValid>::from_valid(x2__)?); } o2__ }), ::core::option::Option::None => ::core::option::Option::None }, }) } }
impl sdk__::wipe::Wipe for BlendCoreInfo { fn wipe(&mut self) { { let l1__ = &mut self.current_epoch_peers; for x1__ in l1__.iter_mut() { sdk__::wipe::Wipe::wipe(x1__); } sdk__::typed::wipe_storage(l1__); } if let ::core::option::Option::Some(x1__) = &mut self.old_epoch_peers { { let l2__ = x1__; for x2__ in l2__.iter_mut() { sdk__::wipe::Wipe::wipe(x2__); } sdk__::typed::wipe_storage(l2__); } } self.old_epoch_peers = ::core::option::Option::None; } }
impl sdk__::typed::Typed for BlendCoreInfo { fn schema() -> &'static sdk__::schema::Node { &S__BlendCoreInfo } }
pub static S__BlendCoreInfo: sdk__::schema::Node = sdk__::schema::Node::Map(&F__32);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BlendDeclaration {
    pub created_epoch: u32,
    pub first_epoch_in_snapshot: u32,
    pub id: Hash,
    pub locators: ::std::vec::Vec<sdk__::typed::BoundedText<0, 512>>,
    pub locked_note_id: NoteId,
    pub provider_id: Key,
    pub withdraw_at: ::core::option::Option<u32>,
    pub zk_id: Key,
}
impl sdk__::typed::Encode for BlendDeclaration { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 7usize + usize::from(self.withdraw_at.is_some())); sdk__::cbor::write_text(s__, "id"); sdk__::typed::Encode::encode(&self.id, s__); sdk__::cbor::write_text(s__, "zk_id"); sdk__::typed::Encode::encode(&self.zk_id, s__); sdk__::cbor::write_text(s__, "locators"); { let l1__ = &self.locators; sdk__::cbor::write_array_head(s__, l1__.len()); for x1__ in l1__.iter() { sdk__::cbor::write_text(s__, (x1__).as_str()); } } sdk__::cbor::write_text(s__, "provider_id"); sdk__::typed::Encode::encode(&self.provider_id, s__); if let ::core::option::Option::Some(x1__) = &self.withdraw_at { sdk__::cbor::write_text(s__, "withdraw_at"); sdk__::cbor::write_uint(s__, u64::from(*(x1__))); } sdk__::cbor::write_text(s__, "created_epoch"); sdk__::cbor::write_uint(s__, u64::from(*(&self.created_epoch))); sdk__::cbor::write_text(s__, "locked_note_id"); sdk__::typed::Encode::encode(&self.locked_note_id, s__); sdk__::cbor::write_text(s__, "first_epoch_in_snapshot"); sdk__::cbor::write_uint(s__, u64::from(*(&self.first_epoch_in_snapshot)));  } }
impl sdk__::typed::FromValid for BlendDeclaration { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { created_epoch: <u32>::try_from((v__.get("created_epoch")?).as_u64()?).ok()?, first_epoch_in_snapshot: <u32>::try_from((v__.get("first_epoch_in_snapshot")?).as_u64()?).ok()?, id: <Hash as sdk__::typed::FromValid>::from_valid(v__.get("id")?)?, locators: { let xs1__ = (v__.get("locators")?).as_array()?; let mut o1__: ::std::vec::Vec<sdk__::typed::BoundedText<0, 512>> = ::std::vec::Vec::with_capacity(xs1__.len()); for x1__ in xs1__ { o1__.push(<sdk__::typed::BoundedText<0, 512>>::new((x1__).as_str()?).ok()?); } o1__ }, locked_note_id: <NoteId as sdk__::typed::FromValid>::from_valid(v__.get("locked_note_id")?)?, provider_id: <Key as sdk__::typed::FromValid>::from_valid(v__.get("provider_id")?)?, withdraw_at: match v__.get("withdraw_at") { ::core::option::Option::Some(x1__) => ::core::option::Option::Some(<u32>::try_from((x1__).as_u64()?).ok()?), ::core::option::Option::None => ::core::option::Option::None }, zk_id: <Key as sdk__::typed::FromValid>::from_valid(v__.get("zk_id")?)?, }) } }
impl sdk__::wipe::Wipe for BlendDeclaration { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.created_epoch); sdk__::wipe::Wipe::wipe(&mut self.first_epoch_in_snapshot); sdk__::wipe::Wipe::wipe(&mut self.id); { let l1__ = &mut self.locators; for x1__ in l1__.iter_mut() { sdk__::wipe::Wipe::wipe(x1__); } sdk__::typed::wipe_storage(l1__); } sdk__::wipe::Wipe::wipe(&mut self.locked_note_id); sdk__::wipe::Wipe::wipe(&mut self.provider_id); if let ::core::option::Option::Some(x1__) = &mut self.withdraw_at { sdk__::wipe::Wipe::wipe(x1__); } self.withdraw_at = ::core::option::Option::None; sdk__::wipe::Wipe::wipe(&mut self.zk_id); } }
impl sdk__::typed::Typed for BlendDeclaration { fn schema() -> &'static sdk__::schema::Node { &S__BlendDeclaration } }
pub static S__BlendDeclaration: sdk__::schema::Node = sdk__::schema::Node::Map(&F__35);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BlendInfoRequest {
}
impl sdk__::typed::Encode for BlendInfoRequest { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 0usize);  } }
impl sdk__::typed::FromValid for BlendInfoRequest { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { }) } }
impl sdk__::wipe::Wipe for BlendInfoRequest { fn wipe(&mut self) { } }
impl sdk__::typed::Typed for BlendInfoRequest { fn schema() -> &'static sdk__::schema::Node { &S__BlendInfoRequest } }
pub static S__BlendInfoRequest: sdk__::schema::Node = sdk__::schema::Node::Map(&F__36);
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum BlendInfoResponse {
    Unavailable(BlendInfoResponse_Unavailable),
    Ok(BlendInfoResponse_Ok),
}
impl sdk__::typed::Encode for BlendInfoResponse { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { match self { Self::Unavailable(x1__) => { sdk__::typed::Encode::encode(x1__, s__); } Self::Ok(x1__) => { sdk__::typed::Encode::encode(x1__, s__); } } } }
impl sdk__::typed::FromValid for BlendInfoResponse { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { match sdk__::schema::select_arm(&S__BlendInfoResponse, v__)? { 0 => ::core::option::Option::Some(Self::Unavailable(<BlendInfoResponse_Unavailable as sdk__::typed::FromValid>::from_valid(v__)?)), 1 => ::core::option::Option::Some(Self::Ok(<BlendInfoResponse_Ok as sdk__::typed::FromValid>::from_valid(v__)?)), _ => ::core::option::Option::None } } }
impl sdk__::wipe::Wipe for BlendInfoResponse { fn wipe(&mut self) { match self { Self::Unavailable(x1__) => { sdk__::wipe::Wipe::wipe(x1__); } Self::Ok(x1__) => { sdk__::wipe::Wipe::wipe(x1__); } }} }
impl sdk__::typed::Typed for BlendInfoResponse { fn schema() -> &'static sdk__::schema::Node { &S__BlendInfoResponse } }
pub static S__BlendInfoResponse: sdk__::schema::Node = sdk__::schema::Node::Choice(&I__37, &P__41);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BlendInfoResponse_Unavailable {
    pub code: Code,
    pub reason: Reason,
}
impl sdk__::typed::Encode for BlendInfoResponse_Unavailable { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 3usize); sdk__::cbor::write_text(s__, "code"); sdk__::typed::Encode::encode(&self.code, s__); sdk__::cbor::write_text(s__, "reason"); sdk__::typed::Encode::encode(&self.reason, s__); sdk__::cbor::write_text(s__, "status"); sdk__::cbor::write_text(s__, "unavailable");  } }
impl sdk__::typed::FromValid for BlendInfoResponse_Unavailable { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { code: <Code as sdk__::typed::FromValid>::from_valid(v__.get("code")?)?, reason: <Reason as sdk__::typed::FromValid>::from_valid(v__.get("reason")?)?, }) } }
impl sdk__::wipe::Wipe for BlendInfoResponse_Unavailable { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.code); sdk__::wipe::Wipe::wipe(&mut self.reason); } }
impl sdk__::typed::Typed for BlendInfoResponse_Unavailable { fn schema() -> &'static sdk__::schema::Node { &S__BlendInfoResponse_Unavailable } }
static S__BlendInfoResponse_Unavailable: sdk__::schema::Node = sdk__::schema::Node::Map(&F__43);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BlendInfoResponse_Ok {
    pub core: ::core::option::Option<BlendCoreInfo>,
    pub node_id: PeerId,
}
impl sdk__::typed::Encode for BlendInfoResponse_Ok { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 2usize + usize::from(self.core.is_some())); if let ::core::option::Option::Some(x1__) = &self.core { sdk__::cbor::write_text(s__, "core"); sdk__::typed::Encode::encode(x1__, s__); } sdk__::cbor::write_text(s__, "status"); sdk__::cbor::write_text(s__, "ok"); sdk__::cbor::write_text(s__, "node_id"); sdk__::typed::Encode::encode(&self.node_id, s__);  } }
impl sdk__::typed::FromValid for BlendInfoResponse_Ok { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { core: match v__.get("core") { ::core::option::Option::Some(x1__) => ::core::option::Option::Some(<BlendCoreInfo as sdk__::typed::FromValid>::from_valid(x1__)?), ::core::option::Option::None => ::core::option::Option::None }, node_id: <PeerId as sdk__::typed::FromValid>::from_valid(v__.get("node_id")?)?, }) } }
impl sdk__::wipe::Wipe for BlendInfoResponse_Ok { fn wipe(&mut self) { if let ::core::option::Option::Some(x1__) = &mut self.core { sdk__::wipe::Wipe::wipe(x1__); } self.core = ::core::option::Option::None; sdk__::wipe::Wipe::wipe(&mut self.node_id); } }
impl sdk__::typed::Typed for BlendInfoResponse_Ok { fn schema() -> &'static sdk__::schema::Node { &S__BlendInfoResponse_Ok } }
static S__BlendInfoResponse_Ok: sdk__::schema::Node = sdk__::schema::Node::Map(&F__45);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BlendJoinAsCoreNodeRequest {
    pub locator: sdk__::typed::BoundedText<1, 512>,
    pub request_id: RequestId,
    pub service_note_id: ::core::option::Option<NoteId>,
}
impl sdk__::typed::Encode for BlendJoinAsCoreNodeRequest { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 2usize + usize::from(self.service_note_id.is_some())); sdk__::cbor::write_text(s__, "locator"); sdk__::cbor::write_text(s__, (&self.locator).as_str()); sdk__::cbor::write_text(s__, "request_id"); sdk__::typed::Encode::encode(&self.request_id, s__); if let ::core::option::Option::Some(x1__) = &self.service_note_id { sdk__::cbor::write_text(s__, "service_note_id"); sdk__::typed::Encode::encode(x1__, s__); }  } }
impl sdk__::typed::FromValid for BlendJoinAsCoreNodeRequest { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { locator: <sdk__::typed::BoundedText<1, 512>>::new((v__.get("locator")?).as_str()?).ok()?, request_id: <RequestId as sdk__::typed::FromValid>::from_valid(v__.get("request_id")?)?, service_note_id: match v__.get("service_note_id") { ::core::option::Option::Some(x1__) => ::core::option::Option::Some(<NoteId as sdk__::typed::FromValid>::from_valid(x1__)?), ::core::option::Option::None => ::core::option::Option::None }, }) } }
impl sdk__::wipe::Wipe for BlendJoinAsCoreNodeRequest { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.locator); sdk__::wipe::Wipe::wipe(&mut self.request_id); if let ::core::option::Option::Some(x1__) = &mut self.service_note_id { sdk__::wipe::Wipe::wipe(x1__); } self.service_note_id = ::core::option::Option::None; } }
impl sdk__::typed::Typed for BlendJoinAsCoreNodeRequest { fn schema() -> &'static sdk__::schema::Node { &S__BlendJoinAsCoreNodeRequest } }
pub static S__BlendJoinAsCoreNodeRequest: sdk__::schema::Node = sdk__::schema::Node::Map(&F__47);
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum BlendJoinAsCoreNodeResponse {
    Declared(BlendJoinAsCoreNodeResponse_Declared),
    Unavailable(BlendJoinAsCoreNodeResponse_Unavailable),
}
impl sdk__::typed::Encode for BlendJoinAsCoreNodeResponse { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { match self { Self::Declared(x1__) => { sdk__::typed::Encode::encode(x1__, s__); } Self::Unavailable(x1__) => { sdk__::typed::Encode::encode(x1__, s__); } } } }
impl sdk__::typed::FromValid for BlendJoinAsCoreNodeResponse { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { match sdk__::schema::select_arm(&S__BlendJoinAsCoreNodeResponse, v__)? { 0 => ::core::option::Option::Some(Self::Declared(<BlendJoinAsCoreNodeResponse_Declared as sdk__::typed::FromValid>::from_valid(v__)?)), 1 => ::core::option::Option::Some(Self::Unavailable(<BlendJoinAsCoreNodeResponse_Unavailable as sdk__::typed::FromValid>::from_valid(v__)?)), _ => ::core::option::Option::None } } }
impl sdk__::wipe::Wipe for BlendJoinAsCoreNodeResponse { fn wipe(&mut self) { match self { Self::Declared(x1__) => { sdk__::wipe::Wipe::wipe(x1__); } Self::Unavailable(x1__) => { sdk__::wipe::Wipe::wipe(x1__); } }} }
impl sdk__::typed::Typed for BlendJoinAsCoreNodeResponse { fn schema() -> &'static sdk__::schema::Node { &S__BlendJoinAsCoreNodeResponse } }
pub static S__BlendJoinAsCoreNodeResponse: sdk__::schema::Node = sdk__::schema::Node::Choice(&I__48, &P__52);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BlendJoinAsCoreNodeResponse_Declared {
    pub declaration_id: Hash,
}
impl sdk__::typed::Encode for BlendJoinAsCoreNodeResponse_Declared { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 2usize); sdk__::cbor::write_text(s__, "status"); sdk__::cbor::write_text(s__, "declared"); sdk__::cbor::write_text(s__, "declaration_id"); sdk__::typed::Encode::encode(&self.declaration_id, s__);  } }
impl sdk__::typed::FromValid for BlendJoinAsCoreNodeResponse_Declared { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { declaration_id: <Hash as sdk__::typed::FromValid>::from_valid(v__.get("declaration_id")?)?, }) } }
impl sdk__::wipe::Wipe for BlendJoinAsCoreNodeResponse_Declared { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.declaration_id); } }
impl sdk__::typed::Typed for BlendJoinAsCoreNodeResponse_Declared { fn schema() -> &'static sdk__::schema::Node { &S__BlendJoinAsCoreNodeResponse_Declared } }
static S__BlendJoinAsCoreNodeResponse_Declared: sdk__::schema::Node = sdk__::schema::Node::Map(&F__54);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BlendJoinAsCoreNodeResponse_Unavailable {
    pub code: Code,
    pub reason: Reason,
}
impl sdk__::typed::Encode for BlendJoinAsCoreNodeResponse_Unavailable { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 3usize); sdk__::cbor::write_text(s__, "code"); sdk__::typed::Encode::encode(&self.code, s__); sdk__::cbor::write_text(s__, "reason"); sdk__::typed::Encode::encode(&self.reason, s__); sdk__::cbor::write_text(s__, "status"); sdk__::cbor::write_text(s__, "unavailable");  } }
impl sdk__::typed::FromValid for BlendJoinAsCoreNodeResponse_Unavailable { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { code: <Code as sdk__::typed::FromValid>::from_valid(v__.get("code")?)?, reason: <Reason as sdk__::typed::FromValid>::from_valid(v__.get("reason")?)?, }) } }
impl sdk__::wipe::Wipe for BlendJoinAsCoreNodeResponse_Unavailable { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.code); sdk__::wipe::Wipe::wipe(&mut self.reason); } }
impl sdk__::typed::Typed for BlendJoinAsCoreNodeResponse_Unavailable { fn schema() -> &'static sdk__::schema::Node { &S__BlendJoinAsCoreNodeResponse_Unavailable } }
static S__BlendJoinAsCoreNodeResponse_Unavailable: sdk__::schema::Node = sdk__::schema::Node::Map(&F__56);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BlendParticipation {
    pub declaration_id: Hash,
    pub locators: ::std::vec::Vec<sdk__::typed::BoundedText<1, 512>>,
    pub provider_id: Key,
    pub service_type: ServiceType,
    pub zk_id: Key,
}
impl sdk__::typed::Encode for BlendParticipation { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 5usize); sdk__::cbor::write_text(s__, "zk_id"); sdk__::typed::Encode::encode(&self.zk_id, s__); sdk__::cbor::write_text(s__, "locators"); { let l1__ = &self.locators; sdk__::cbor::write_array_head(s__, l1__.len()); for x1__ in l1__.iter() { sdk__::cbor::write_text(s__, (x1__).as_str()); } } sdk__::cbor::write_text(s__, "provider_id"); sdk__::typed::Encode::encode(&self.provider_id, s__); sdk__::cbor::write_text(s__, "service_type"); sdk__::typed::Encode::encode(&self.service_type, s__); sdk__::cbor::write_text(s__, "declaration_id"); sdk__::typed::Encode::encode(&self.declaration_id, s__);  } }
impl sdk__::typed::FromValid for BlendParticipation { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { declaration_id: <Hash as sdk__::typed::FromValid>::from_valid(v__.get("declaration_id")?)?, locators: { let xs1__ = (v__.get("locators")?).as_array()?; let mut o1__: ::std::vec::Vec<sdk__::typed::BoundedText<1, 512>> = ::std::vec::Vec::with_capacity(xs1__.len()); for x1__ in xs1__ { o1__.push(<sdk__::typed::BoundedText<1, 512>>::new((x1__).as_str()?).ok()?); } o1__ }, provider_id: <Key as sdk__::typed::FromValid>::from_valid(v__.get("provider_id")?)?, service_type: <ServiceType as sdk__::typed::FromValid>::from_valid(v__.get("service_type")?)?, zk_id: <Key as sdk__::typed::FromValid>::from_valid(v__.get("zk_id")?)?, }) } }
impl sdk__::wipe::Wipe for BlendParticipation { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.declaration_id); { let l1__ = &mut self.locators; for x1__ in l1__.iter_mut() { sdk__::wipe::Wipe::wipe(x1__); } sdk__::typed::wipe_storage(l1__); } sdk__::wipe::Wipe::wipe(&mut self.provider_id); sdk__::wipe::Wipe::wipe(&mut self.service_type); sdk__::wipe::Wipe::wipe(&mut self.zk_id); } }
impl sdk__::typed::Typed for BlendParticipation { fn schema() -> &'static sdk__::schema::Node { &S__BlendParticipation } }
pub static S__BlendParticipation: sdk__::schema::Node = sdk__::schema::Node::Map(&F__59);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BlendPeer {
    pub healthy: bool,
    pub peer_id: PeerId,
}
impl sdk__::typed::Encode for BlendPeer { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 2usize); sdk__::cbor::write_text(s__, "healthy"); sdk__::cbor::write_bool(s__, *(&self.healthy)); sdk__::cbor::write_text(s__, "peer_id"); sdk__::typed::Encode::encode(&self.peer_id, s__);  } }
impl sdk__::typed::FromValid for BlendPeer { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { healthy: (v__.get("healthy")?).as_bool()?, peer_id: <PeerId as sdk__::typed::FromValid>::from_valid(v__.get("peer_id")?)?, }) } }
impl sdk__::wipe::Wipe for BlendPeer { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.healthy); sdk__::wipe::Wipe::wipe(&mut self.peer_id); } }
impl sdk__::typed::Typed for BlendPeer { fn schema() -> &'static sdk__::schema::Node { &S__BlendPeer } }
pub static S__BlendPeer: sdk__::schema::Node = sdk__::schema::Node::Map(&F__60);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BlendRequirementsRequest {
}
impl sdk__::typed::Encode for BlendRequirementsRequest { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 0usize);  } }
impl sdk__::typed::FromValid for BlendRequirementsRequest { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { }) } }
impl sdk__::wipe::Wipe for BlendRequirementsRequest { fn wipe(&mut self) { } }
impl sdk__::typed::Typed for BlendRequirementsRequest { fn schema() -> &'static sdk__::schema::Node { &S__BlendRequirementsRequest } }
pub static S__BlendRequirementsRequest: sdk__::schema::Node = sdk__::schema::Node::Map(&F__61);
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum BlendRequirementsResponse {
    Unavailable(BlendRequirementsResponse_Unavailable),
    Ok(BlendRequirementsResponse_Ok),
}
impl sdk__::typed::Encode for BlendRequirementsResponse { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { match self { Self::Unavailable(x1__) => { sdk__::typed::Encode::encode(x1__, s__); } Self::Ok(x1__) => { sdk__::typed::Encode::encode(x1__, s__); } } } }
impl sdk__::typed::FromValid for BlendRequirementsResponse { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { match sdk__::schema::select_arm(&S__BlendRequirementsResponse, v__)? { 0 => ::core::option::Option::Some(Self::Unavailable(<BlendRequirementsResponse_Unavailable as sdk__::typed::FromValid>::from_valid(v__)?)), 1 => ::core::option::Option::Some(Self::Ok(<BlendRequirementsResponse_Ok as sdk__::typed::FromValid>::from_valid(v__)?)), _ => ::core::option::Option::None } } }
impl sdk__::wipe::Wipe for BlendRequirementsResponse { fn wipe(&mut self) { match self { Self::Unavailable(x1__) => { sdk__::wipe::Wipe::wipe(x1__); } Self::Ok(x1__) => { sdk__::wipe::Wipe::wipe(x1__); } }} }
impl sdk__::typed::Typed for BlendRequirementsResponse { fn schema() -> &'static sdk__::schema::Node { &S__BlendRequirementsResponse } }
pub static S__BlendRequirementsResponse: sdk__::schema::Node = sdk__::schema::Node::Choice(&I__62, &P__66);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BlendRequirementsResponse_Unavailable {
    pub code: Code,
    pub reason: Reason,
}
impl sdk__::typed::Encode for BlendRequirementsResponse_Unavailable { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 3usize); sdk__::cbor::write_text(s__, "code"); sdk__::typed::Encode::encode(&self.code, s__); sdk__::cbor::write_text(s__, "reason"); sdk__::typed::Encode::encode(&self.reason, s__); sdk__::cbor::write_text(s__, "status"); sdk__::cbor::write_text(s__, "unavailable");  } }
impl sdk__::typed::FromValid for BlendRequirementsResponse_Unavailable { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { code: <Code as sdk__::typed::FromValid>::from_valid(v__.get("code")?)?, reason: <Reason as sdk__::typed::FromValid>::from_valid(v__.get("reason")?)?, }) } }
impl sdk__::wipe::Wipe for BlendRequirementsResponse_Unavailable { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.code); sdk__::wipe::Wipe::wipe(&mut self.reason); } }
impl sdk__::typed::Typed for BlendRequirementsResponse_Unavailable { fn schema() -> &'static sdk__::schema::Node { &S__BlendRequirementsResponse_Unavailable } }
static S__BlendRequirementsResponse_Unavailable: sdk__::schema::Node = sdk__::schema::Node::Map(&F__68);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BlendRequirementsResponse_Ok {
    pub declaration_activation_delay_epochs: u32,
    pub inactivity_timeout_epochs: u32,
    pub minimum_network_size_for_rewards: u64,
    pub minimum_stake: u64,
    pub withdrawal_unlock_delay_epochs: u32,
}
impl sdk__::typed::Encode for BlendRequirementsResponse_Ok { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 6usize); sdk__::cbor::write_text(s__, "status"); sdk__::cbor::write_text(s__, "ok"); sdk__::cbor::write_text(s__, "minimum_stake"); sdk__::cbor::write_uint(s__, *(&self.minimum_stake)); sdk__::cbor::write_text(s__, "inactivity_timeout_epochs"); sdk__::cbor::write_uint(s__, u64::from(*(&self.inactivity_timeout_epochs))); sdk__::cbor::write_text(s__, "withdrawal_unlock_delay_epochs"); sdk__::cbor::write_uint(s__, u64::from(*(&self.withdrawal_unlock_delay_epochs))); sdk__::cbor::write_text(s__, "minimum_network_size_for_rewards"); sdk__::cbor::write_uint(s__, *(&self.minimum_network_size_for_rewards)); sdk__::cbor::write_text(s__, "declaration_activation_delay_epochs"); sdk__::cbor::write_uint(s__, u64::from(*(&self.declaration_activation_delay_epochs)));  } }
impl sdk__::typed::FromValid for BlendRequirementsResponse_Ok { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { declaration_activation_delay_epochs: <u32>::try_from((v__.get("declaration_activation_delay_epochs")?).as_u64()?).ok()?, inactivity_timeout_epochs: <u32>::try_from((v__.get("inactivity_timeout_epochs")?).as_u64()?).ok()?, minimum_network_size_for_rewards: (v__.get("minimum_network_size_for_rewards")?).as_u64()?, minimum_stake: (v__.get("minimum_stake")?).as_u64()?, withdrawal_unlock_delay_epochs: <u32>::try_from((v__.get("withdrawal_unlock_delay_epochs")?).as_u64()?).ok()?, }) } }
impl sdk__::wipe::Wipe for BlendRequirementsResponse_Ok { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.declaration_activation_delay_epochs); sdk__::wipe::Wipe::wipe(&mut self.inactivity_timeout_epochs); sdk__::wipe::Wipe::wipe(&mut self.minimum_network_size_for_rewards); sdk__::wipe::Wipe::wipe(&mut self.minimum_stake); sdk__::wipe::Wipe::wipe(&mut self.withdrawal_unlock_delay_epochs); } }
impl sdk__::typed::Typed for BlendRequirementsResponse_Ok { fn schema() -> &'static sdk__::schema::Node { &S__BlendRequirementsResponse_Ok } }
static S__BlendRequirementsResponse_Ok: sdk__::schema::Node = sdk__::schema::Node::Map(&F__70);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BlendRewardEstimate {
    pub activity_epoch: u32,
    pub did_submit_proof: bool,
    pub estimated_reward: u64,
    pub in_activity_epoch: bool,
    pub is_premium: bool,
    pub network_proofs: u64,
    pub network_size: u64,
    pub pool: u64,
}
impl sdk__::typed::Encode for BlendRewardEstimate { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 8usize); sdk__::cbor::write_text(s__, "pool"); sdk__::cbor::write_uint(s__, *(&self.pool)); sdk__::cbor::write_text(s__, "is_premium"); sdk__::cbor::write_bool(s__, *(&self.is_premium)); sdk__::cbor::write_text(s__, "network_size"); sdk__::cbor::write_uint(s__, *(&self.network_size)); sdk__::cbor::write_text(s__, "activity_epoch"); sdk__::cbor::write_uint(s__, u64::from(*(&self.activity_epoch))); sdk__::cbor::write_text(s__, "network_proofs"); sdk__::cbor::write_uint(s__, *(&self.network_proofs)); sdk__::cbor::write_text(s__, "did_submit_proof"); sdk__::cbor::write_bool(s__, *(&self.did_submit_proof)); sdk__::cbor::write_text(s__, "estimated_reward"); sdk__::cbor::write_uint(s__, *(&self.estimated_reward)); sdk__::cbor::write_text(s__, "in_activity_epoch"); sdk__::cbor::write_bool(s__, *(&self.in_activity_epoch));  } }
impl sdk__::typed::FromValid for BlendRewardEstimate { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { activity_epoch: <u32>::try_from((v__.get("activity_epoch")?).as_u64()?).ok()?, did_submit_proof: (v__.get("did_submit_proof")?).as_bool()?, estimated_reward: (v__.get("estimated_reward")?).as_u64()?, in_activity_epoch: (v__.get("in_activity_epoch")?).as_bool()?, is_premium: (v__.get("is_premium")?).as_bool()?, network_proofs: (v__.get("network_proofs")?).as_u64()?, network_size: (v__.get("network_size")?).as_u64()?, pool: (v__.get("pool")?).as_u64()?, }) } }
impl sdk__::wipe::Wipe for BlendRewardEstimate { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.activity_epoch); sdk__::wipe::Wipe::wipe(&mut self.did_submit_proof); sdk__::wipe::Wipe::wipe(&mut self.estimated_reward); sdk__::wipe::Wipe::wipe(&mut self.in_activity_epoch); sdk__::wipe::Wipe::wipe(&mut self.is_premium); sdk__::wipe::Wipe::wipe(&mut self.network_proofs); sdk__::wipe::Wipe::wipe(&mut self.network_size); sdk__::wipe::Wipe::wipe(&mut self.pool); } }
impl sdk__::typed::Typed for BlendRewardEstimate { fn schema() -> &'static sdk__::schema::Node { &S__BlendRewardEstimate } }
pub static S__BlendRewardEstimate: sdk__::schema::Node = sdk__::schema::Node::Map(&F__71);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BlendRewardsRequest {
}
impl sdk__::typed::Encode for BlendRewardsRequest { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 0usize);  } }
impl sdk__::typed::FromValid for BlendRewardsRequest { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { }) } }
impl sdk__::wipe::Wipe for BlendRewardsRequest { fn wipe(&mut self) { } }
impl sdk__::typed::Typed for BlendRewardsRequest { fn schema() -> &'static sdk__::schema::Node { &S__BlendRewardsRequest } }
pub static S__BlendRewardsRequest: sdk__::schema::Node = sdk__::schema::Node::Map(&F__72);
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum BlendRewardsResponse {
    Unavailable(BlendRewardsResponse_Unavailable),
    Ok(BlendRewardsResponse_Ok),
}
impl sdk__::typed::Encode for BlendRewardsResponse { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { match self { Self::Unavailable(x1__) => { sdk__::typed::Encode::encode(x1__, s__); } Self::Ok(x1__) => { sdk__::typed::Encode::encode(x1__, s__); } } } }
impl sdk__::typed::FromValid for BlendRewardsResponse { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { match sdk__::schema::select_arm(&S__BlendRewardsResponse, v__)? { 0 => ::core::option::Option::Some(Self::Unavailable(<BlendRewardsResponse_Unavailable as sdk__::typed::FromValid>::from_valid(v__)?)), 1 => ::core::option::Option::Some(Self::Ok(<BlendRewardsResponse_Ok as sdk__::typed::FromValid>::from_valid(v__)?)), _ => ::core::option::Option::None } } }
impl sdk__::wipe::Wipe for BlendRewardsResponse { fn wipe(&mut self) { match self { Self::Unavailable(x1__) => { sdk__::wipe::Wipe::wipe(x1__); } Self::Ok(x1__) => { sdk__::wipe::Wipe::wipe(x1__); } }} }
impl sdk__::typed::Typed for BlendRewardsResponse { fn schema() -> &'static sdk__::schema::Node { &S__BlendRewardsResponse } }
pub static S__BlendRewardsResponse: sdk__::schema::Node = sdk__::schema::Node::Choice(&I__73, &P__77);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BlendRewardsResponse_Unavailable {
    pub code: Code,
    pub reason: Reason,
}
impl sdk__::typed::Encode for BlendRewardsResponse_Unavailable { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 3usize); sdk__::cbor::write_text(s__, "code"); sdk__::typed::Encode::encode(&self.code, s__); sdk__::cbor::write_text(s__, "reason"); sdk__::typed::Encode::encode(&self.reason, s__); sdk__::cbor::write_text(s__, "status"); sdk__::cbor::write_text(s__, "unavailable");  } }
impl sdk__::typed::FromValid for BlendRewardsResponse_Unavailable { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { code: <Code as sdk__::typed::FromValid>::from_valid(v__.get("code")?)?, reason: <Reason as sdk__::typed::FromValid>::from_valid(v__.get("reason")?)?, }) } }
impl sdk__::wipe::Wipe for BlendRewardsResponse_Unavailable { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.code); sdk__::wipe::Wipe::wipe(&mut self.reason); } }
impl sdk__::typed::Typed for BlendRewardsResponse_Unavailable { fn schema() -> &'static sdk__::schema::Node { &S__BlendRewardsResponse_Unavailable } }
static S__BlendRewardsResponse_Unavailable: sdk__::schema::Node = sdk__::schema::Node::Map(&F__79);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BlendRewardsResponse_Ok {
    pub estimate: ::core::option::Option<BlendRewardEstimate>,
    pub zk_id: Key,
}
impl sdk__::typed::Encode for BlendRewardsResponse_Ok { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 2usize + usize::from(self.estimate.is_some())); sdk__::cbor::write_text(s__, "zk_id"); sdk__::typed::Encode::encode(&self.zk_id, s__); sdk__::cbor::write_text(s__, "status"); sdk__::cbor::write_text(s__, "ok"); if let ::core::option::Option::Some(x1__) = &self.estimate { sdk__::cbor::write_text(s__, "estimate"); sdk__::typed::Encode::encode(x1__, s__); }  } }
impl sdk__::typed::FromValid for BlendRewardsResponse_Ok { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { estimate: match v__.get("estimate") { ::core::option::Option::Some(x1__) => ::core::option::Option::Some(<BlendRewardEstimate as sdk__::typed::FromValid>::from_valid(x1__)?), ::core::option::Option::None => ::core::option::Option::None }, zk_id: <Key as sdk__::typed::FromValid>::from_valid(v__.get("zk_id")?)?, }) } }
impl sdk__::wipe::Wipe for BlendRewardsResponse_Ok { fn wipe(&mut self) { if let ::core::option::Option::Some(x1__) = &mut self.estimate { sdk__::wipe::Wipe::wipe(x1__); } self.estimate = ::core::option::Option::None; sdk__::wipe::Wipe::wipe(&mut self.zk_id); } }
impl sdk__::typed::Typed for BlendRewardsResponse_Ok { fn schema() -> &'static sdk__::schema::Node { &S__BlendRewardsResponse_Ok } }
static S__BlendRewardsResponse_Ok: sdk__::schema::Node = sdk__::schema::Node::Map(&F__81);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BlendStatusRequest {
}
impl sdk__::typed::Encode for BlendStatusRequest { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 0usize);  } }
impl sdk__::typed::FromValid for BlendStatusRequest { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { }) } }
impl sdk__::wipe::Wipe for BlendStatusRequest { fn wipe(&mut self) { } }
impl sdk__::typed::Typed for BlendStatusRequest { fn schema() -> &'static sdk__::schema::Node { &S__BlendStatusRequest } }
pub static S__BlendStatusRequest: sdk__::schema::Node = sdk__::schema::Node::Map(&F__82);
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum BlendStatusResponse {
    Unavailable(BlendStatusResponse_Unavailable),
    Ok(BlendStatusResponse_Ok),
}
impl sdk__::typed::Encode for BlendStatusResponse { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { match self { Self::Unavailable(x1__) => { sdk__::typed::Encode::encode(x1__, s__); } Self::Ok(x1__) => { sdk__::typed::Encode::encode(x1__, s__); } } } }
impl sdk__::typed::FromValid for BlendStatusResponse { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { match sdk__::schema::select_arm(&S__BlendStatusResponse, v__)? { 0 => ::core::option::Option::Some(Self::Unavailable(<BlendStatusResponse_Unavailable as sdk__::typed::FromValid>::from_valid(v__)?)), 1 => ::core::option::Option::Some(Self::Ok(<BlendStatusResponse_Ok as sdk__::typed::FromValid>::from_valid(v__)?)), _ => ::core::option::Option::None } } }
impl sdk__::wipe::Wipe for BlendStatusResponse { fn wipe(&mut self) { match self { Self::Unavailable(x1__) => { sdk__::wipe::Wipe::wipe(x1__); } Self::Ok(x1__) => { sdk__::wipe::Wipe::wipe(x1__); } }} }
impl sdk__::typed::Typed for BlendStatusResponse { fn schema() -> &'static sdk__::schema::Node { &S__BlendStatusResponse } }
pub static S__BlendStatusResponse: sdk__::schema::Node = sdk__::schema::Node::Choice(&I__83, &P__87);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BlendStatusResponse_Unavailable {
    pub code: Code,
    pub reason: Reason,
}
impl sdk__::typed::Encode for BlendStatusResponse_Unavailable { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 3usize); sdk__::cbor::write_text(s__, "code"); sdk__::typed::Encode::encode(&self.code, s__); sdk__::cbor::write_text(s__, "reason"); sdk__::typed::Encode::encode(&self.reason, s__); sdk__::cbor::write_text(s__, "status"); sdk__::cbor::write_text(s__, "unavailable");  } }
impl sdk__::typed::FromValid for BlendStatusResponse_Unavailable { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { code: <Code as sdk__::typed::FromValid>::from_valid(v__.get("code")?)?, reason: <Reason as sdk__::typed::FromValid>::from_valid(v__.get("reason")?)?, }) } }
impl sdk__::wipe::Wipe for BlendStatusResponse_Unavailable { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.code); sdk__::wipe::Wipe::wipe(&mut self.reason); } }
impl sdk__::typed::Typed for BlendStatusResponse_Unavailable { fn schema() -> &'static sdk__::schema::Node { &S__BlendStatusResponse_Unavailable } }
static S__BlendStatusResponse_Unavailable: sdk__::schema::Node = sdk__::schema::Node::Map(&F__89);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BlendStatusResponse_Ok {
    pub activity: ::core::option::Option<BlendActivity>,
    pub core: ::core::option::Option<BlendCore>,
    pub current_epoch: u32,
    pub declaration: ::core::option::Option<BlendDeclaration>,
    pub declaration_state: DeclarationState,
}
impl sdk__::typed::Encode for BlendStatusResponse_Ok { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 3usize + usize::from(self.activity.is_some()) + usize::from(self.core.is_some()) + usize::from(self.declaration.is_some())); if let ::core::option::Option::Some(x1__) = &self.core { sdk__::cbor::write_text(s__, "core"); sdk__::typed::Encode::encode(x1__, s__); } sdk__::cbor::write_text(s__, "status"); sdk__::cbor::write_text(s__, "ok"); if let ::core::option::Option::Some(x1__) = &self.activity { sdk__::cbor::write_text(s__, "activity"); sdk__::typed::Encode::encode(x1__, s__); } if let ::core::option::Option::Some(x1__) = &self.declaration { sdk__::cbor::write_text(s__, "declaration"); sdk__::typed::Encode::encode(x1__, s__); } sdk__::cbor::write_text(s__, "current_epoch"); sdk__::cbor::write_uint(s__, u64::from(*(&self.current_epoch))); sdk__::cbor::write_text(s__, "declaration_state"); sdk__::typed::Encode::encode(&self.declaration_state, s__);  } }
impl sdk__::typed::FromValid for BlendStatusResponse_Ok { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { activity: match v__.get("activity") { ::core::option::Option::Some(x1__) => ::core::option::Option::Some(<BlendActivity as sdk__::typed::FromValid>::from_valid(x1__)?), ::core::option::Option::None => ::core::option::Option::None }, core: match v__.get("core") { ::core::option::Option::Some(x1__) => ::core::option::Option::Some(<BlendCore as sdk__::typed::FromValid>::from_valid(x1__)?), ::core::option::Option::None => ::core::option::Option::None }, current_epoch: <u32>::try_from((v__.get("current_epoch")?).as_u64()?).ok()?, declaration: match v__.get("declaration") { ::core::option::Option::Some(x1__) => ::core::option::Option::Some(<BlendDeclaration as sdk__::typed::FromValid>::from_valid(x1__)?), ::core::option::Option::None => ::core::option::Option::None }, declaration_state: <DeclarationState as sdk__::typed::FromValid>::from_valid(v__.get("declaration_state")?)?, }) } }
impl sdk__::wipe::Wipe for BlendStatusResponse_Ok { fn wipe(&mut self) { if let ::core::option::Option::Some(x1__) = &mut self.activity { sdk__::wipe::Wipe::wipe(x1__); } self.activity = ::core::option::Option::None; if let ::core::option::Option::Some(x1__) = &mut self.core { sdk__::wipe::Wipe::wipe(x1__); } self.core = ::core::option::Option::None; sdk__::wipe::Wipe::wipe(&mut self.current_epoch); if let ::core::option::Option::Some(x1__) = &mut self.declaration { sdk__::wipe::Wipe::wipe(x1__); } self.declaration = ::core::option::Option::None; sdk__::wipe::Wipe::wipe(&mut self.declaration_state); } }
impl sdk__::typed::Typed for BlendStatusResponse_Ok { fn schema() -> &'static sdk__::schema::Node { &S__BlendStatusResponse_Ok } }
static S__BlendStatusResponse_Ok: sdk__::schema::Node = sdk__::schema::Node::Map(&F__91);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BlendWithdrawRequest {
    pub request_id: RequestId,
}
impl sdk__::typed::Encode for BlendWithdrawRequest { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 1usize); sdk__::cbor::write_text(s__, "request_id"); sdk__::typed::Encode::encode(&self.request_id, s__);  } }
impl sdk__::typed::FromValid for BlendWithdrawRequest { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { request_id: <RequestId as sdk__::typed::FromValid>::from_valid(v__.get("request_id")?)?, }) } }
impl sdk__::wipe::Wipe for BlendWithdrawRequest { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.request_id); } }
impl sdk__::typed::Typed for BlendWithdrawRequest { fn schema() -> &'static sdk__::schema::Node { &S__BlendWithdrawRequest } }
pub static S__BlendWithdrawRequest: sdk__::schema::Node = sdk__::schema::Node::Map(&F__92);
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum BlendWithdrawResponse {
    Unavailable(BlendWithdrawResponse_Unavailable),
    Withdrawn(BlendWithdrawResponse_Withdrawn),
}
impl sdk__::typed::Encode for BlendWithdrawResponse { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { match self { Self::Unavailable(x1__) => { sdk__::typed::Encode::encode(x1__, s__); } Self::Withdrawn(x1__) => { sdk__::typed::Encode::encode(x1__, s__); } } } }
impl sdk__::typed::FromValid for BlendWithdrawResponse { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { match sdk__::schema::select_arm(&S__BlendWithdrawResponse, v__)? { 0 => ::core::option::Option::Some(Self::Unavailable(<BlendWithdrawResponse_Unavailable as sdk__::typed::FromValid>::from_valid(v__)?)), 1 => ::core::option::Option::Some(Self::Withdrawn(<BlendWithdrawResponse_Withdrawn as sdk__::typed::FromValid>::from_valid(v__)?)), _ => ::core::option::Option::None } } }
impl sdk__::wipe::Wipe for BlendWithdrawResponse { fn wipe(&mut self) { match self { Self::Unavailable(x1__) => { sdk__::wipe::Wipe::wipe(x1__); } Self::Withdrawn(x1__) => { sdk__::wipe::Wipe::wipe(x1__); } }} }
impl sdk__::typed::Typed for BlendWithdrawResponse { fn schema() -> &'static sdk__::schema::Node { &S__BlendWithdrawResponse } }
pub static S__BlendWithdrawResponse: sdk__::schema::Node = sdk__::schema::Node::Choice(&I__93, &P__97);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BlendWithdrawResponse_Unavailable {
    pub code: Code,
    pub reason: Reason,
}
impl sdk__::typed::Encode for BlendWithdrawResponse_Unavailable { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 3usize); sdk__::cbor::write_text(s__, "code"); sdk__::typed::Encode::encode(&self.code, s__); sdk__::cbor::write_text(s__, "reason"); sdk__::typed::Encode::encode(&self.reason, s__); sdk__::cbor::write_text(s__, "status"); sdk__::cbor::write_text(s__, "unavailable");  } }
impl sdk__::typed::FromValid for BlendWithdrawResponse_Unavailable { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { code: <Code as sdk__::typed::FromValid>::from_valid(v__.get("code")?)?, reason: <Reason as sdk__::typed::FromValid>::from_valid(v__.get("reason")?)?, }) } }
impl sdk__::wipe::Wipe for BlendWithdrawResponse_Unavailable { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.code); sdk__::wipe::Wipe::wipe(&mut self.reason); } }
impl sdk__::typed::Typed for BlendWithdrawResponse_Unavailable { fn schema() -> &'static sdk__::schema::Node { &S__BlendWithdrawResponse_Unavailable } }
static S__BlendWithdrawResponse_Unavailable: sdk__::schema::Node = sdk__::schema::Node::Map(&F__99);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BlendWithdrawResponse_Withdrawn {
    pub tx_hash: Hash,
    pub unlocks_at_epoch: u32,
}
impl sdk__::typed::Encode for BlendWithdrawResponse_Withdrawn { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 3usize); sdk__::cbor::write_text(s__, "status"); sdk__::cbor::write_text(s__, "withdrawn"); sdk__::cbor::write_text(s__, "tx_hash"); sdk__::typed::Encode::encode(&self.tx_hash, s__); sdk__::cbor::write_text(s__, "unlocks_at_epoch"); sdk__::cbor::write_uint(s__, u64::from(*(&self.unlocks_at_epoch)));  } }
impl sdk__::typed::FromValid for BlendWithdrawResponse_Withdrawn { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { tx_hash: <Hash as sdk__::typed::FromValid>::from_valid(v__.get("tx_hash")?)?, unlocks_at_epoch: <u32>::try_from((v__.get("unlocks_at_epoch")?).as_u64()?).ok()?, }) } }
impl sdk__::wipe::Wipe for BlendWithdrawResponse_Withdrawn { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.tx_hash); sdk__::wipe::Wipe::wipe(&mut self.unlocks_at_epoch); } }
impl sdk__::typed::Typed for BlendWithdrawResponse_Withdrawn { fn schema() -> &'static sdk__::schema::Node { &S__BlendWithdrawResponse_Withdrawn } }
static S__BlendWithdrawResponse_Withdrawn: sdk__::schema::Node = sdk__::schema::Node::Map(&F__101);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BlockData {
    pub header: Header,
    pub signature: Signature,
    pub transactions: ::std::vec::Vec<TransactionData>,
    pub uncles: ::std::vec::Vec<Uncle>,
}
impl sdk__::typed::Encode for BlockData { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 4usize); sdk__::cbor::write_text(s__, "header"); sdk__::typed::Encode::encode(&self.header, s__); sdk__::cbor::write_text(s__, "uncles"); { let l1__ = &self.uncles; sdk__::cbor::write_array_head(s__, l1__.len()); for x1__ in l1__.iter() { sdk__::typed::Encode::encode(x1__, s__); } } sdk__::cbor::write_text(s__, "signature"); sdk__::typed::Encode::encode(&self.signature, s__); sdk__::cbor::write_text(s__, "transactions"); { let l1__ = &self.transactions; sdk__::cbor::write_array_head(s__, l1__.len()); for x1__ in l1__.iter() { sdk__::typed::Encode::encode(x1__, s__); } }  } }
impl sdk__::typed::FromValid for BlockData { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { header: <Header as sdk__::typed::FromValid>::from_valid(v__.get("header")?)?, signature: <Signature as sdk__::typed::FromValid>::from_valid(v__.get("signature")?)?, transactions: { let xs1__ = (v__.get("transactions")?).as_array()?; let mut o1__: ::std::vec::Vec<TransactionData> = ::std::vec::Vec::with_capacity(xs1__.len()); for x1__ in xs1__ { o1__.push(<TransactionData as sdk__::typed::FromValid>::from_valid(x1__)?); } o1__ }, uncles: { let xs1__ = (v__.get("uncles")?).as_array()?; let mut o1__: ::std::vec::Vec<Uncle> = ::std::vec::Vec::with_capacity(xs1__.len()); for x1__ in xs1__ { o1__.push(<Uncle as sdk__::typed::FromValid>::from_valid(x1__)?); } o1__ }, }) } }
impl sdk__::wipe::Wipe for BlockData { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.header); sdk__::wipe::Wipe::wipe(&mut self.signature); { let l1__ = &mut self.transactions; for x1__ in l1__.iter_mut() { sdk__::wipe::Wipe::wipe(x1__); } sdk__::typed::wipe_storage(l1__); } { let l1__ = &mut self.uncles; for x1__ in l1__.iter_mut() { sdk__::wipe::Wipe::wipe(x1__); } sdk__::typed::wipe_storage(l1__); } } }
impl sdk__::typed::Typed for BlockData { fn schema() -> &'static sdk__::schema::Node { &S__BlockData } }
pub static S__BlockData: sdk__::schema::Node = sdk__::schema::Node::Map(&F__104);
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum BlockEventItem {
    BlockchainDeposit(Deposit),
    BlockchainSdpNoteUnlocked(SdpNoteUnlocked),
    BlockchainPowRewardClaimed(PowRewardClaimed),
    BlockchainLeaderRewardClaimed(LeaderRewardClaimed),
    BlockchainSdpRewardDistributed(SdpRewardDistributed),
}
impl sdk__::typed::Encode for BlockEventItem { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { match self { Self::BlockchainDeposit(x1__) => { sdk__::typed::Encode::encode(x1__, s__); } Self::BlockchainSdpNoteUnlocked(x1__) => { sdk__::typed::Encode::encode(x1__, s__); } Self::BlockchainPowRewardClaimed(x1__) => { sdk__::typed::Encode::encode(x1__, s__); } Self::BlockchainLeaderRewardClaimed(x1__) => { sdk__::typed::Encode::encode(x1__, s__); } Self::BlockchainSdpRewardDistributed(x1__) => { sdk__::typed::Encode::encode(x1__, s__); } } } }
impl sdk__::typed::FromValid for BlockEventItem { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { match sdk__::schema::select_arm(&S__BlockEventItem, v__)? { 0 => ::core::option::Option::Some(Self::BlockchainDeposit(<Deposit as sdk__::typed::FromValid>::from_valid(v__)?)), 1 => ::core::option::Option::Some(Self::BlockchainSdpNoteUnlocked(<SdpNoteUnlocked as sdk__::typed::FromValid>::from_valid(v__)?)), 2 => ::core::option::Option::Some(Self::BlockchainPowRewardClaimed(<PowRewardClaimed as sdk__::typed::FromValid>::from_valid(v__)?)), 3 => ::core::option::Option::Some(Self::BlockchainLeaderRewardClaimed(<LeaderRewardClaimed as sdk__::typed::FromValid>::from_valid(v__)?)), 4 => ::core::option::Option::Some(Self::BlockchainSdpRewardDistributed(<SdpRewardDistributed as sdk__::typed::FromValid>::from_valid(v__)?)), _ => ::core::option::Option::None } } }
impl sdk__::wipe::Wipe for BlockEventItem { fn wipe(&mut self) { match self { Self::BlockchainDeposit(x1__) => { sdk__::wipe::Wipe::wipe(x1__); } Self::BlockchainSdpNoteUnlocked(x1__) => { sdk__::wipe::Wipe::wipe(x1__); } Self::BlockchainPowRewardClaimed(x1__) => { sdk__::wipe::Wipe::wipe(x1__); } Self::BlockchainLeaderRewardClaimed(x1__) => { sdk__::wipe::Wipe::wipe(x1__); } Self::BlockchainSdpRewardDistributed(x1__) => { sdk__::wipe::Wipe::wipe(x1__); } }} }
impl sdk__::typed::Typed for BlockEventItem { fn schema() -> &'static sdk__::schema::Node { &S__BlockEventItem } }
pub static S__BlockEventItem: sdk__::schema::Node = sdk__::schema::Node::Choice(&I__105, &P__116);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BlockEventsRequest {
    pub header_id: HeaderId,
}
impl sdk__::typed::Encode for BlockEventsRequest { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 1usize); sdk__::cbor::write_text(s__, "header_id"); sdk__::typed::Encode::encode(&self.header_id, s__);  } }
impl sdk__::typed::FromValid for BlockEventsRequest { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { header_id: <HeaderId as sdk__::typed::FromValid>::from_valid(v__.get("header_id")?)?, }) } }
impl sdk__::wipe::Wipe for BlockEventsRequest { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.header_id); } }
impl sdk__::typed::Typed for BlockEventsRequest { fn schema() -> &'static sdk__::schema::Node { &S__BlockEventsRequest } }
pub static S__BlockEventsRequest: sdk__::schema::Node = sdk__::schema::Node::Map(&F__117);
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum BlockEventsResponse {
    NotFound(BlockEventsResponse_NotFound),
    Ok(BlockEventsResponse_Ok),
    Unavailable(BlockEventsResponse_Unavailable),
}
impl sdk__::typed::Encode for BlockEventsResponse { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { match self { Self::NotFound(x1__) => { sdk__::typed::Encode::encode(x1__, s__); } Self::Ok(x1__) => { sdk__::typed::Encode::encode(x1__, s__); } Self::Unavailable(x1__) => { sdk__::typed::Encode::encode(x1__, s__); } } } }
impl sdk__::typed::FromValid for BlockEventsResponse { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { match sdk__::schema::select_arm(&S__BlockEventsResponse, v__)? { 0 => ::core::option::Option::Some(Self::NotFound(<BlockEventsResponse_NotFound as sdk__::typed::FromValid>::from_valid(v__)?)), 1 => ::core::option::Option::Some(Self::Ok(<BlockEventsResponse_Ok as sdk__::typed::FromValid>::from_valid(v__)?)), 2 => ::core::option::Option::Some(Self::Unavailable(<BlockEventsResponse_Unavailable as sdk__::typed::FromValid>::from_valid(v__)?)), _ => ::core::option::Option::None } } }
impl sdk__::wipe::Wipe for BlockEventsResponse { fn wipe(&mut self) { match self { Self::NotFound(x1__) => { sdk__::wipe::Wipe::wipe(x1__); } Self::Ok(x1__) => { sdk__::wipe::Wipe::wipe(x1__); } Self::Unavailable(x1__) => { sdk__::wipe::Wipe::wipe(x1__); } }} }
impl sdk__::typed::Typed for BlockEventsResponse { fn schema() -> &'static sdk__::schema::Node { &S__BlockEventsResponse } }
pub static S__BlockEventsResponse: sdk__::schema::Node = sdk__::schema::Node::Choice(&I__118, &P__125);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BlockEventsResponse_NotFound {
}
impl sdk__::typed::Encode for BlockEventsResponse_NotFound { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 1usize); sdk__::cbor::write_text(s__, "status"); sdk__::cbor::write_text(s__, "not-found");  } }
impl sdk__::typed::FromValid for BlockEventsResponse_NotFound { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { }) } }
impl sdk__::wipe::Wipe for BlockEventsResponse_NotFound { fn wipe(&mut self) { } }
impl sdk__::typed::Typed for BlockEventsResponse_NotFound { fn schema() -> &'static sdk__::schema::Node { &S__BlockEventsResponse_NotFound } }
static S__BlockEventsResponse_NotFound: sdk__::schema::Node = sdk__::schema::Node::Map(&F__127);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BlockEventsResponse_Ok {
    pub events: ::std::vec::Vec<BlockEventItem>,
}
impl sdk__::typed::Encode for BlockEventsResponse_Ok { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 2usize); sdk__::cbor::write_text(s__, "events"); { let l1__ = &self.events; sdk__::cbor::write_array_head(s__, l1__.len()); for x1__ in l1__.iter() { sdk__::typed::Encode::encode(x1__, s__); } } sdk__::cbor::write_text(s__, "status"); sdk__::cbor::write_text(s__, "ok");  } }
impl sdk__::typed::FromValid for BlockEventsResponse_Ok { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { events: { let xs1__ = (v__.get("events")?).as_array()?; let mut o1__: ::std::vec::Vec<BlockEventItem> = ::std::vec::Vec::with_capacity(xs1__.len()); for x1__ in xs1__ { o1__.push(<BlockEventItem as sdk__::typed::FromValid>::from_valid(x1__)?); } o1__ }, }) } }
impl sdk__::wipe::Wipe for BlockEventsResponse_Ok { fn wipe(&mut self) { { let l1__ = &mut self.events; for x1__ in l1__.iter_mut() { sdk__::wipe::Wipe::wipe(x1__); } sdk__::typed::wipe_storage(l1__); } } }
impl sdk__::typed::Typed for BlockEventsResponse_Ok { fn schema() -> &'static sdk__::schema::Node { &S__BlockEventsResponse_Ok } }
static S__BlockEventsResponse_Ok: sdk__::schema::Node = sdk__::schema::Node::Map(&F__130);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BlockEventsResponse_Unavailable {
    pub code: Code,
    pub reason: Reason,
}
impl sdk__::typed::Encode for BlockEventsResponse_Unavailable { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 3usize); sdk__::cbor::write_text(s__, "code"); sdk__::typed::Encode::encode(&self.code, s__); sdk__::cbor::write_text(s__, "reason"); sdk__::typed::Encode::encode(&self.reason, s__); sdk__::cbor::write_text(s__, "status"); sdk__::cbor::write_text(s__, "unavailable");  } }
impl sdk__::typed::FromValid for BlockEventsResponse_Unavailable { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { code: <Code as sdk__::typed::FromValid>::from_valid(v__.get("code")?)?, reason: <Reason as sdk__::typed::FromValid>::from_valid(v__.get("reason")?)?, }) } }
impl sdk__::wipe::Wipe for BlockEventsResponse_Unavailable { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.code); sdk__::wipe::Wipe::wipe(&mut self.reason); } }
impl sdk__::typed::Typed for BlockEventsResponse_Unavailable { fn schema() -> &'static sdk__::schema::Node { &S__BlockEventsResponse_Unavailable } }
static S__BlockEventsResponse_Unavailable: sdk__::schema::Node = sdk__::schema::Node::Map(&F__132);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BlockRequest {
    pub header_id: HeaderId,
}
impl sdk__::typed::Encode for BlockRequest { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 1usize); sdk__::cbor::write_text(s__, "header_id"); sdk__::typed::Encode::encode(&self.header_id, s__);  } }
impl sdk__::typed::FromValid for BlockRequest { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { header_id: <HeaderId as sdk__::typed::FromValid>::from_valid(v__.get("header_id")?)?, }) } }
impl sdk__::wipe::Wipe for BlockRequest { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.header_id); } }
impl sdk__::typed::Typed for BlockRequest { fn schema() -> &'static sdk__::schema::Node { &S__BlockRequest } }
pub static S__BlockRequest: sdk__::schema::Node = sdk__::schema::Node::Map(&F__133);
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum BlockResponse {
    NotFound(BlockResponse_NotFound),
    Ok(BlockResponse_Ok),
    Unavailable(BlockResponse_Unavailable),
}
impl sdk__::typed::Encode for BlockResponse { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { match self { Self::NotFound(x1__) => { sdk__::typed::Encode::encode(x1__, s__); } Self::Ok(x1__) => { sdk__::typed::Encode::encode(x1__, s__); } Self::Unavailable(x1__) => { sdk__::typed::Encode::encode(x1__, s__); } } } }
impl sdk__::typed::FromValid for BlockResponse { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { match sdk__::schema::select_arm(&S__BlockResponse, v__)? { 0 => ::core::option::Option::Some(Self::NotFound(<BlockResponse_NotFound as sdk__::typed::FromValid>::from_valid(v__)?)), 1 => ::core::option::Option::Some(Self::Ok(<BlockResponse_Ok as sdk__::typed::FromValid>::from_valid(v__)?)), 2 => ::core::option::Option::Some(Self::Unavailable(<BlockResponse_Unavailable as sdk__::typed::FromValid>::from_valid(v__)?)), _ => ::core::option::Option::None } } }
impl sdk__::wipe::Wipe for BlockResponse { fn wipe(&mut self) { match self { Self::NotFound(x1__) => { sdk__::wipe::Wipe::wipe(x1__); } Self::Ok(x1__) => { sdk__::wipe::Wipe::wipe(x1__); } Self::Unavailable(x1__) => { sdk__::wipe::Wipe::wipe(x1__); } }} }
impl sdk__::typed::Typed for BlockResponse { fn schema() -> &'static sdk__::schema::Node { &S__BlockResponse } }
pub static S__BlockResponse: sdk__::schema::Node = sdk__::schema::Node::Choice(&I__134, &P__141);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BlockResponse_NotFound {
}
impl sdk__::typed::Encode for BlockResponse_NotFound { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 1usize); sdk__::cbor::write_text(s__, "status"); sdk__::cbor::write_text(s__, "not-found");  } }
impl sdk__::typed::FromValid for BlockResponse_NotFound { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { }) } }
impl sdk__::wipe::Wipe for BlockResponse_NotFound { fn wipe(&mut self) { } }
impl sdk__::typed::Typed for BlockResponse_NotFound { fn schema() -> &'static sdk__::schema::Node { &S__BlockResponse_NotFound } }
static S__BlockResponse_NotFound: sdk__::schema::Node = sdk__::schema::Node::Map(&F__143);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BlockResponse_Ok {
    pub block: BlockData,
}
impl sdk__::typed::Encode for BlockResponse_Ok { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 2usize); sdk__::cbor::write_text(s__, "block"); sdk__::typed::Encode::encode(&self.block, s__); sdk__::cbor::write_text(s__, "status"); sdk__::cbor::write_text(s__, "ok");  } }
impl sdk__::typed::FromValid for BlockResponse_Ok { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { block: <BlockData as sdk__::typed::FromValid>::from_valid(v__.get("block")?)?, }) } }
impl sdk__::wipe::Wipe for BlockResponse_Ok { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.block); } }
impl sdk__::typed::Typed for BlockResponse_Ok { fn schema() -> &'static sdk__::schema::Node { &S__BlockResponse_Ok } }
static S__BlockResponse_Ok: sdk__::schema::Node = sdk__::schema::Node::Map(&F__145);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BlockResponse_Unavailable {
    pub code: Code,
    pub reason: Reason,
}
impl sdk__::typed::Encode for BlockResponse_Unavailable { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 3usize); sdk__::cbor::write_text(s__, "code"); sdk__::typed::Encode::encode(&self.code, s__); sdk__::cbor::write_text(s__, "reason"); sdk__::typed::Encode::encode(&self.reason, s__); sdk__::cbor::write_text(s__, "status"); sdk__::cbor::write_text(s__, "unavailable");  } }
impl sdk__::typed::FromValid for BlockResponse_Unavailable { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { code: <Code as sdk__::typed::FromValid>::from_valid(v__.get("code")?)?, reason: <Reason as sdk__::typed::FromValid>::from_valid(v__.get("reason")?)?, }) } }
impl sdk__::wipe::Wipe for BlockResponse_Unavailable { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.code); sdk__::wipe::Wipe::wipe(&mut self.reason); } }
impl sdk__::typed::Typed for BlockResponse_Unavailable { fn schema() -> &'static sdk__::schema::Node { &S__BlockResponse_Unavailable } }
static S__BlockResponse_Unavailable: sdk__::schema::Node = sdk__::schema::Node::Map(&F__147);
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum BlocksEntry {
    Unmapped(BlocksEntry_Unmapped),
    Block(BlocksEntry_Block),
}
impl sdk__::typed::Encode for BlocksEntry { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { match self { Self::Unmapped(x1__) => { sdk__::typed::Encode::encode(x1__, s__); } Self::Block(x1__) => { sdk__::typed::Encode::encode(x1__, s__); } } } }
impl sdk__::typed::FromValid for BlocksEntry { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { match sdk__::schema::select_arm(&S__BlocksEntry, v__)? { 0 => ::core::option::Option::Some(Self::Unmapped(<BlocksEntry_Unmapped as sdk__::typed::FromValid>::from_valid(v__)?)), 1 => ::core::option::Option::Some(Self::Block(<BlocksEntry_Block as sdk__::typed::FromValid>::from_valid(v__)?)), _ => ::core::option::Option::None } } }
impl sdk__::wipe::Wipe for BlocksEntry { fn wipe(&mut self) { match self { Self::Unmapped(x1__) => { sdk__::wipe::Wipe::wipe(x1__); } Self::Block(x1__) => { sdk__::wipe::Wipe::wipe(x1__); } }} }
impl sdk__::typed::Typed for BlocksEntry { fn schema() -> &'static sdk__::schema::Node { &S__BlocksEntry } }
pub static S__BlocksEntry: sdk__::schema::Node = sdk__::schema::Node::Choice(&I__148, &P__152);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BlocksEntry_Unmapped {
    pub slot: u64,
}
impl sdk__::typed::Encode for BlocksEntry_Unmapped { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 2usize); sdk__::cbor::write_text(s__, "kind"); sdk__::cbor::write_text(s__, "unmapped"); sdk__::cbor::write_text(s__, "slot"); sdk__::cbor::write_uint(s__, *(&self.slot));  } }
impl sdk__::typed::FromValid for BlocksEntry_Unmapped { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { slot: (v__.get("slot")?).as_u64()?, }) } }
impl sdk__::wipe::Wipe for BlocksEntry_Unmapped { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.slot); } }
impl sdk__::typed::Typed for BlocksEntry_Unmapped { fn schema() -> &'static sdk__::schema::Node { &S__BlocksEntry_Unmapped } }
static S__BlocksEntry_Unmapped: sdk__::schema::Node = sdk__::schema::Node::Map(&F__154);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BlocksEntry_Block {
    pub block: BlockData,
}
impl sdk__::typed::Encode for BlocksEntry_Block { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 2usize); sdk__::cbor::write_text(s__, "kind"); sdk__::cbor::write_text(s__, "block"); sdk__::cbor::write_text(s__, "block"); sdk__::typed::Encode::encode(&self.block, s__);  } }
impl sdk__::typed::FromValid for BlocksEntry_Block { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { block: <BlockData as sdk__::typed::FromValid>::from_valid(v__.get("block")?)?, }) } }
impl sdk__::wipe::Wipe for BlocksEntry_Block { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.block); } }
impl sdk__::typed::Typed for BlocksEntry_Block { fn schema() -> &'static sdk__::schema::Node { &S__BlocksEntry_Block } }
static S__BlocksEntry_Block: sdk__::schema::Node = sdk__::schema::Node::Map(&F__156);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BlocksRequest {
    pub from_slot: u64,
    pub to_slot: u64,
}
impl sdk__::typed::Encode for BlocksRequest { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 2usize); sdk__::cbor::write_text(s__, "to_slot"); sdk__::cbor::write_uint(s__, *(&self.to_slot)); sdk__::cbor::write_text(s__, "from_slot"); sdk__::cbor::write_uint(s__, *(&self.from_slot));  } }
impl sdk__::typed::FromValid for BlocksRequest { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { from_slot: (v__.get("from_slot")?).as_u64()?, to_slot: (v__.get("to_slot")?).as_u64()?, }) } }
impl sdk__::wipe::Wipe for BlocksRequest { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.from_slot); sdk__::wipe::Wipe::wipe(&mut self.to_slot); } }
impl sdk__::typed::Typed for BlocksRequest { fn schema() -> &'static sdk__::schema::Node { &S__BlocksRequest } }
pub static S__BlocksRequest: sdk__::schema::Node = sdk__::schema::Node::Map(&F__157);
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum BlocksResponse {
    Unavailable(BlocksResponse_Unavailable),
    Ok(BlocksResponse_Ok),
}
impl sdk__::typed::Encode for BlocksResponse { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { match self { Self::Unavailable(x1__) => { sdk__::typed::Encode::encode(x1__, s__); } Self::Ok(x1__) => { sdk__::typed::Encode::encode(x1__, s__); } } } }
impl sdk__::typed::FromValid for BlocksResponse { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { match sdk__::schema::select_arm(&S__BlocksResponse, v__)? { 0 => ::core::option::Option::Some(Self::Unavailable(<BlocksResponse_Unavailable as sdk__::typed::FromValid>::from_valid(v__)?)), 1 => ::core::option::Option::Some(Self::Ok(<BlocksResponse_Ok as sdk__::typed::FromValid>::from_valid(v__)?)), _ => ::core::option::Option::None } } }
impl sdk__::wipe::Wipe for BlocksResponse { fn wipe(&mut self) { match self { Self::Unavailable(x1__) => { sdk__::wipe::Wipe::wipe(x1__); } Self::Ok(x1__) => { sdk__::wipe::Wipe::wipe(x1__); } }} }
impl sdk__::typed::Typed for BlocksResponse { fn schema() -> &'static sdk__::schema::Node { &S__BlocksResponse } }
pub static S__BlocksResponse: sdk__::schema::Node = sdk__::schema::Node::Choice(&I__158, &P__162);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BlocksResponse_Unavailable {
    pub code: Code,
    pub reason: Reason,
}
impl sdk__::typed::Encode for BlocksResponse_Unavailable { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 3usize); sdk__::cbor::write_text(s__, "code"); sdk__::typed::Encode::encode(&self.code, s__); sdk__::cbor::write_text(s__, "reason"); sdk__::typed::Encode::encode(&self.reason, s__); sdk__::cbor::write_text(s__, "status"); sdk__::cbor::write_text(s__, "unavailable");  } }
impl sdk__::typed::FromValid for BlocksResponse_Unavailable { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { code: <Code as sdk__::typed::FromValid>::from_valid(v__.get("code")?)?, reason: <Reason as sdk__::typed::FromValid>::from_valid(v__.get("reason")?)?, }) } }
impl sdk__::wipe::Wipe for BlocksResponse_Unavailable { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.code); sdk__::wipe::Wipe::wipe(&mut self.reason); } }
impl sdk__::typed::Typed for BlocksResponse_Unavailable { fn schema() -> &'static sdk__::schema::Node { &S__BlocksResponse_Unavailable } }
static S__BlocksResponse_Unavailable: sdk__::schema::Node = sdk__::schema::Node::Map(&F__164);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BlocksResponse_Ok {
    pub blocks: ::std::vec::Vec<BlocksEntry>,
    pub lib_slot: u64,
    pub next_slot: ::core::option::Option<u64>,
}
impl sdk__::typed::Encode for BlocksResponse_Ok { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 3usize + usize::from(self.next_slot.is_some())); sdk__::cbor::write_text(s__, "blocks"); { let l1__ = &self.blocks; sdk__::cbor::write_array_head(s__, l1__.len()); for x1__ in l1__.iter() { sdk__::typed::Encode::encode(x1__, s__); } } sdk__::cbor::write_text(s__, "status"); sdk__::cbor::write_text(s__, "ok"); sdk__::cbor::write_text(s__, "lib_slot"); sdk__::cbor::write_uint(s__, *(&self.lib_slot)); if let ::core::option::Option::Some(x1__) = &self.next_slot { sdk__::cbor::write_text(s__, "next_slot"); sdk__::cbor::write_uint(s__, *(x1__)); }  } }
impl sdk__::typed::FromValid for BlocksResponse_Ok { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { blocks: { let xs1__ = (v__.get("blocks")?).as_array()?; let mut o1__: ::std::vec::Vec<BlocksEntry> = ::std::vec::Vec::with_capacity(xs1__.len()); for x1__ in xs1__ { o1__.push(<BlocksEntry as sdk__::typed::FromValid>::from_valid(x1__)?); } o1__ }, lib_slot: (v__.get("lib_slot")?).as_u64()?, next_slot: match v__.get("next_slot") { ::core::option::Option::Some(x1__) => ::core::option::Option::Some((x1__).as_u64()?), ::core::option::Option::None => ::core::option::Option::None }, }) } }
impl sdk__::wipe::Wipe for BlocksResponse_Ok { fn wipe(&mut self) { { let l1__ = &mut self.blocks; for x1__ in l1__.iter_mut() { sdk__::wipe::Wipe::wipe(x1__); } sdk__::typed::wipe_storage(l1__); } sdk__::wipe::Wipe::wipe(&mut self.lib_slot); if let ::core::option::Option::Some(x1__) = &mut self.next_slot { sdk__::wipe::Wipe::wipe(x1__); } self.next_slot = ::core::option::Option::None; } }
impl sdk__::typed::Typed for BlocksResponse_Ok { fn schema() -> &'static sdk__::schema::Node { &S__BlocksResponse_Ok } }
static S__BlocksResponse_Ok: sdk__::schema::Node = sdk__::schema::Node::Map(&F__167);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ChainProgressEvent {
    pub header_id: HeaderId,
    pub lib: HeaderId,
    pub lib_slot: u64,
    pub parent_id: HeaderId,
    pub slot: u64,
    pub tip: HeaderId,
    pub tip_slot: u64,
    pub transactions: u32,
}
impl sdk__::typed::Encode for ChainProgressEvent { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 8usize); sdk__::cbor::write_text(s__, "lib"); sdk__::typed::Encode::encode(&self.lib, s__); sdk__::cbor::write_text(s__, "tip"); sdk__::typed::Encode::encode(&self.tip, s__); sdk__::cbor::write_text(s__, "slot"); sdk__::cbor::write_uint(s__, *(&self.slot)); sdk__::cbor::write_text(s__, "lib_slot"); sdk__::cbor::write_uint(s__, *(&self.lib_slot)); sdk__::cbor::write_text(s__, "tip_slot"); sdk__::cbor::write_uint(s__, *(&self.tip_slot)); sdk__::cbor::write_text(s__, "header_id"); sdk__::typed::Encode::encode(&self.header_id, s__); sdk__::cbor::write_text(s__, "parent_id"); sdk__::typed::Encode::encode(&self.parent_id, s__); sdk__::cbor::write_text(s__, "transactions"); sdk__::cbor::write_uint(s__, u64::from(*(&self.transactions)));  } }
impl sdk__::typed::FromValid for ChainProgressEvent { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { header_id: <HeaderId as sdk__::typed::FromValid>::from_valid(v__.get("header_id")?)?, lib: <HeaderId as sdk__::typed::FromValid>::from_valid(v__.get("lib")?)?, lib_slot: (v__.get("lib_slot")?).as_u64()?, parent_id: <HeaderId as sdk__::typed::FromValid>::from_valid(v__.get("parent_id")?)?, slot: (v__.get("slot")?).as_u64()?, tip: <HeaderId as sdk__::typed::FromValid>::from_valid(v__.get("tip")?)?, tip_slot: (v__.get("tip_slot")?).as_u64()?, transactions: <u32>::try_from((v__.get("transactions")?).as_u64()?).ok()?, }) } }
impl sdk__::wipe::Wipe for ChainProgressEvent { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.header_id); sdk__::wipe::Wipe::wipe(&mut self.lib); sdk__::wipe::Wipe::wipe(&mut self.lib_slot); sdk__::wipe::Wipe::wipe(&mut self.parent_id); sdk__::wipe::Wipe::wipe(&mut self.slot); sdk__::wipe::Wipe::wipe(&mut self.tip); sdk__::wipe::Wipe::wipe(&mut self.tip_slot); sdk__::wipe::Wipe::wipe(&mut self.transactions); } }
impl sdk__::typed::Typed for ChainProgressEvent { fn schema() -> &'static sdk__::schema::Node { &S__ChainProgressEvent } }
impl sdk__::provider::Event for ChainProgressEvent { const EVENT_ID: &'static ::core::ffi::CStr = c"blockchain.chain_progress_event"; }
pub static S__ChainProgressEvent: sdk__::schema::Node = sdk__::schema::Node::Map(&F__168);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ChannelConfigOp {
    pub channel_id: Hash,
    pub configuration_threshold: u16,
    pub keys: ::std::vec::Vec<Key>,
    pub parent: Hash,
    pub posting_timeframe: u32,
    pub posting_timeout: u32,
    pub transfer_threshold: u16,
}
impl sdk__::typed::Encode for ChannelConfigOp { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 8usize); sdk__::cbor::write_text(s__, "keys"); { let l1__ = &self.keys; sdk__::cbor::write_array_head(s__, l1__.len()); for x1__ in l1__.iter() { sdk__::typed::Encode::encode(x1__, s__); } } sdk__::cbor::write_text(s__, "kind"); sdk__::cbor::write_text(s__, "channel-config"); sdk__::cbor::write_text(s__, "parent"); sdk__::typed::Encode::encode(&self.parent, s__); sdk__::cbor::write_text(s__, "channel_id"); sdk__::typed::Encode::encode(&self.channel_id, s__); sdk__::cbor::write_text(s__, "posting_timeout"); sdk__::cbor::write_uint(s__, u64::from(*(&self.posting_timeout))); sdk__::cbor::write_text(s__, "posting_timeframe"); sdk__::cbor::write_uint(s__, u64::from(*(&self.posting_timeframe))); sdk__::cbor::write_text(s__, "transfer_threshold"); sdk__::cbor::write_uint(s__, u64::from(*(&self.transfer_threshold))); sdk__::cbor::write_text(s__, "configuration_threshold"); sdk__::cbor::write_uint(s__, u64::from(*(&self.configuration_threshold)));  } }
impl sdk__::typed::FromValid for ChannelConfigOp { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { channel_id: <Hash as sdk__::typed::FromValid>::from_valid(v__.get("channel_id")?)?, configuration_threshold: <u16>::try_from((v__.get("configuration_threshold")?).as_u64()?).ok()?, keys: { let xs1__ = (v__.get("keys")?).as_array()?; let mut o1__: ::std::vec::Vec<Key> = ::std::vec::Vec::with_capacity(xs1__.len()); for x1__ in xs1__ { o1__.push(<Key as sdk__::typed::FromValid>::from_valid(x1__)?); } o1__ }, parent: <Hash as sdk__::typed::FromValid>::from_valid(v__.get("parent")?)?, posting_timeframe: <u32>::try_from((v__.get("posting_timeframe")?).as_u64()?).ok()?, posting_timeout: <u32>::try_from((v__.get("posting_timeout")?).as_u64()?).ok()?, transfer_threshold: <u16>::try_from((v__.get("transfer_threshold")?).as_u64()?).ok()?, }) } }
impl sdk__::wipe::Wipe for ChannelConfigOp { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.channel_id); sdk__::wipe::Wipe::wipe(&mut self.configuration_threshold); { let l1__ = &mut self.keys; for x1__ in l1__.iter_mut() { sdk__::wipe::Wipe::wipe(x1__); } sdk__::typed::wipe_storage(l1__); } sdk__::wipe::Wipe::wipe(&mut self.parent); sdk__::wipe::Wipe::wipe(&mut self.posting_timeframe); sdk__::wipe::Wipe::wipe(&mut self.posting_timeout); sdk__::wipe::Wipe::wipe(&mut self.transfer_threshold); } }
impl sdk__::typed::Typed for ChannelConfigOp { fn schema() -> &'static sdk__::schema::Node { &S__ChannelConfigOp } }
pub static S__ChannelConfigOp: sdk__::schema::Node = sdk__::schema::Node::Map(&F__171);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ChannelDepositOp {
    pub channel_id: Hash,
    pub inputs: ::std::vec::Vec<NoteId>,
    pub metadata: ::std::vec::Vec<u8>,
}
impl sdk__::typed::Encode for ChannelDepositOp { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 4usize); sdk__::cbor::write_text(s__, "kind"); sdk__::cbor::write_text(s__, "channel-deposit"); sdk__::cbor::write_text(s__, "inputs"); { let l1__ = &self.inputs; sdk__::cbor::write_array_head(s__, l1__.len()); for x1__ in l1__.iter() { sdk__::typed::Encode::encode(x1__, s__); } } sdk__::cbor::write_text(s__, "metadata"); sdk__::cbor::write_bytes(s__, &self.metadata); sdk__::cbor::write_text(s__, "channel_id"); sdk__::typed::Encode::encode(&self.channel_id, s__);  } }
impl sdk__::typed::FromValid for ChannelDepositOp { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { channel_id: <Hash as sdk__::typed::FromValid>::from_valid(v__.get("channel_id")?)?, inputs: { let xs1__ = (v__.get("inputs")?).as_array()?; let mut o1__: ::std::vec::Vec<NoteId> = ::std::vec::Vec::with_capacity(xs1__.len()); for x1__ in xs1__ { o1__.push(<NoteId as sdk__::typed::FromValid>::from_valid(x1__)?); } o1__ }, metadata: (v__.get("metadata")?).as_bytes()?.to_vec(), }) } }
impl sdk__::wipe::Wipe for ChannelDepositOp { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.channel_id); { let l1__ = &mut self.inputs; for x1__ in l1__.iter_mut() { sdk__::wipe::Wipe::wipe(x1__); } sdk__::typed::wipe_storage(l1__); } sdk__::wipe::Wipe::wipe(&mut self.metadata); } }
impl sdk__::typed::Typed for ChannelDepositOp { fn schema() -> &'static sdk__::schema::Node { &S__ChannelDepositOp } }
pub static S__ChannelDepositOp: sdk__::schema::Node = sdk__::schema::Node::Map(&F__174);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ChannelDepositRequest {
    pub amount: u64,
    pub channel_id: Hash,
    pub funding_public_key: Key,
    pub metadata: sdk__::typed::BoundedBytes<0, 1024>,
    pub request_id: RequestId,
    pub tip: ::core::option::Option<HeaderId>,
}
impl sdk__::typed::Encode for ChannelDepositRequest { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 5usize + usize::from(self.tip.is_some())); if let ::core::option::Option::Some(x1__) = &self.tip { sdk__::cbor::write_text(s__, "tip"); sdk__::typed::Encode::encode(x1__, s__); } sdk__::cbor::write_text(s__, "amount"); sdk__::cbor::write_uint(s__, *(&self.amount)); sdk__::cbor::write_text(s__, "metadata"); sdk__::cbor::write_bytes(s__, (&self.metadata).as_bytes()); sdk__::cbor::write_text(s__, "channel_id"); sdk__::typed::Encode::encode(&self.channel_id, s__); sdk__::cbor::write_text(s__, "request_id"); sdk__::typed::Encode::encode(&self.request_id, s__); sdk__::cbor::write_text(s__, "funding_public_key"); sdk__::typed::Encode::encode(&self.funding_public_key, s__);  } }
impl sdk__::typed::FromValid for ChannelDepositRequest { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { amount: (v__.get("amount")?).as_u64()?, channel_id: <Hash as sdk__::typed::FromValid>::from_valid(v__.get("channel_id")?)?, funding_public_key: <Key as sdk__::typed::FromValid>::from_valid(v__.get("funding_public_key")?)?, metadata: <sdk__::typed::BoundedBytes<0, 1024>>::new((v__.get("metadata")?).as_bytes()?).ok()?, request_id: <RequestId as sdk__::typed::FromValid>::from_valid(v__.get("request_id")?)?, tip: match v__.get("tip") { ::core::option::Option::Some(x1__) => ::core::option::Option::Some(<HeaderId as sdk__::typed::FromValid>::from_valid(x1__)?), ::core::option::Option::None => ::core::option::Option::None }, }) } }
impl sdk__::wipe::Wipe for ChannelDepositRequest { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.amount); sdk__::wipe::Wipe::wipe(&mut self.channel_id); sdk__::wipe::Wipe::wipe(&mut self.funding_public_key); sdk__::wipe::Wipe::wipe(&mut self.metadata); sdk__::wipe::Wipe::wipe(&mut self.request_id); if let ::core::option::Option::Some(x1__) = &mut self.tip { sdk__::wipe::Wipe::wipe(x1__); } self.tip = ::core::option::Option::None; } }
impl sdk__::typed::Typed for ChannelDepositRequest { fn schema() -> &'static sdk__::schema::Node { &S__ChannelDepositRequest } }
pub static S__ChannelDepositRequest: sdk__::schema::Node = sdk__::schema::Node::Map(&F__176);
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ChannelDepositResponse {
    Submitted(ChannelDepositResponse_Submitted),
    Unavailable(ChannelDepositResponse_Unavailable),
}
impl sdk__::typed::Encode for ChannelDepositResponse { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { match self { Self::Submitted(x1__) => { sdk__::typed::Encode::encode(x1__, s__); } Self::Unavailable(x1__) => { sdk__::typed::Encode::encode(x1__, s__); } } } }
impl sdk__::typed::FromValid for ChannelDepositResponse { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { match sdk__::schema::select_arm(&S__ChannelDepositResponse, v__)? { 0 => ::core::option::Option::Some(Self::Submitted(<ChannelDepositResponse_Submitted as sdk__::typed::FromValid>::from_valid(v__)?)), 1 => ::core::option::Option::Some(Self::Unavailable(<ChannelDepositResponse_Unavailable as sdk__::typed::FromValid>::from_valid(v__)?)), _ => ::core::option::Option::None } } }
impl sdk__::wipe::Wipe for ChannelDepositResponse { fn wipe(&mut self) { match self { Self::Submitted(x1__) => { sdk__::wipe::Wipe::wipe(x1__); } Self::Unavailable(x1__) => { sdk__::wipe::Wipe::wipe(x1__); } }} }
impl sdk__::typed::Typed for ChannelDepositResponse { fn schema() -> &'static sdk__::schema::Node { &S__ChannelDepositResponse } }
pub static S__ChannelDepositResponse: sdk__::schema::Node = sdk__::schema::Node::Choice(&I__177, &P__181);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ChannelDepositResponse_Submitted {
    pub tx_hash: Hash,
}
impl sdk__::typed::Encode for ChannelDepositResponse_Submitted { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 2usize); sdk__::cbor::write_text(s__, "status"); sdk__::cbor::write_text(s__, "submitted"); sdk__::cbor::write_text(s__, "tx_hash"); sdk__::typed::Encode::encode(&self.tx_hash, s__);  } }
impl sdk__::typed::FromValid for ChannelDepositResponse_Submitted { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { tx_hash: <Hash as sdk__::typed::FromValid>::from_valid(v__.get("tx_hash")?)?, }) } }
impl sdk__::wipe::Wipe for ChannelDepositResponse_Submitted { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.tx_hash); } }
impl sdk__::typed::Typed for ChannelDepositResponse_Submitted { fn schema() -> &'static sdk__::schema::Node { &S__ChannelDepositResponse_Submitted } }
static S__ChannelDepositResponse_Submitted: sdk__::schema::Node = sdk__::schema::Node::Map(&F__183);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ChannelDepositResponse_Unavailable {
    pub code: Code,
    pub reason: Reason,
}
impl sdk__::typed::Encode for ChannelDepositResponse_Unavailable { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 3usize); sdk__::cbor::write_text(s__, "code"); sdk__::typed::Encode::encode(&self.code, s__); sdk__::cbor::write_text(s__, "reason"); sdk__::typed::Encode::encode(&self.reason, s__); sdk__::cbor::write_text(s__, "status"); sdk__::cbor::write_text(s__, "unavailable");  } }
impl sdk__::typed::FromValid for ChannelDepositResponse_Unavailable { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { code: <Code as sdk__::typed::FromValid>::from_valid(v__.get("code")?)?, reason: <Reason as sdk__::typed::FromValid>::from_valid(v__.get("reason")?)?, }) } }
impl sdk__::wipe::Wipe for ChannelDepositResponse_Unavailable { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.code); sdk__::wipe::Wipe::wipe(&mut self.reason); } }
impl sdk__::typed::Typed for ChannelDepositResponse_Unavailable { fn schema() -> &'static sdk__::schema::Node { &S__ChannelDepositResponse_Unavailable } }
static S__ChannelDepositResponse_Unavailable: sdk__::schema::Node = sdk__::schema::Node::Map(&F__185);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ChannelDepositWithNotesRequest {
    pub change_public_key: Key,
    pub channel_id: Hash,
    pub funding_public_keys: ::std::vec::Vec<Key>,
    pub input_note_ids: ::std::vec::Vec<NoteId>,
    pub max_tx_fee: u64,
    pub metadata: sdk__::typed::BoundedBytes<0, 1024>,
    pub request_id: RequestId,
    pub tip: ::core::option::Option<HeaderId>,
}
impl sdk__::typed::Encode for ChannelDepositWithNotesRequest { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 7usize + usize::from(self.tip.is_some())); if let ::core::option::Option::Some(x1__) = &self.tip { sdk__::cbor::write_text(s__, "tip"); sdk__::typed::Encode::encode(x1__, s__); } sdk__::cbor::write_text(s__, "metadata"); sdk__::cbor::write_bytes(s__, (&self.metadata).as_bytes()); sdk__::cbor::write_text(s__, "channel_id"); sdk__::typed::Encode::encode(&self.channel_id, s__); sdk__::cbor::write_text(s__, "max_tx_fee"); sdk__::cbor::write_uint(s__, *(&self.max_tx_fee)); sdk__::cbor::write_text(s__, "request_id"); sdk__::typed::Encode::encode(&self.request_id, s__); sdk__::cbor::write_text(s__, "input_note_ids"); { let l1__ = &self.input_note_ids; sdk__::cbor::write_array_head(s__, l1__.len()); for x1__ in l1__.iter() { sdk__::typed::Encode::encode(x1__, s__); } } sdk__::cbor::write_text(s__, "change_public_key"); sdk__::typed::Encode::encode(&self.change_public_key, s__); sdk__::cbor::write_text(s__, "funding_public_keys"); { let l1__ = &self.funding_public_keys; sdk__::cbor::write_array_head(s__, l1__.len()); for x1__ in l1__.iter() { sdk__::typed::Encode::encode(x1__, s__); } }  } }
impl sdk__::typed::FromValid for ChannelDepositWithNotesRequest { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { change_public_key: <Key as sdk__::typed::FromValid>::from_valid(v__.get("change_public_key")?)?, channel_id: <Hash as sdk__::typed::FromValid>::from_valid(v__.get("channel_id")?)?, funding_public_keys: { let xs1__ = (v__.get("funding_public_keys")?).as_array()?; let mut o1__: ::std::vec::Vec<Key> = ::std::vec::Vec::with_capacity(xs1__.len()); for x1__ in xs1__ { o1__.push(<Key as sdk__::typed::FromValid>::from_valid(x1__)?); } o1__ }, input_note_ids: { let xs1__ = (v__.get("input_note_ids")?).as_array()?; let mut o1__: ::std::vec::Vec<NoteId> = ::std::vec::Vec::with_capacity(xs1__.len()); for x1__ in xs1__ { o1__.push(<NoteId as sdk__::typed::FromValid>::from_valid(x1__)?); } o1__ }, max_tx_fee: (v__.get("max_tx_fee")?).as_u64()?, metadata: <sdk__::typed::BoundedBytes<0, 1024>>::new((v__.get("metadata")?).as_bytes()?).ok()?, request_id: <RequestId as sdk__::typed::FromValid>::from_valid(v__.get("request_id")?)?, tip: match v__.get("tip") { ::core::option::Option::Some(x1__) => ::core::option::Option::Some(<HeaderId as sdk__::typed::FromValid>::from_valid(x1__)?), ::core::option::Option::None => ::core::option::Option::None }, }) } }
impl sdk__::wipe::Wipe for ChannelDepositWithNotesRequest { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.change_public_key); sdk__::wipe::Wipe::wipe(&mut self.channel_id); { let l1__ = &mut self.funding_public_keys; for x1__ in l1__.iter_mut() { sdk__::wipe::Wipe::wipe(x1__); } sdk__::typed::wipe_storage(l1__); } { let l1__ = &mut self.input_note_ids; for x1__ in l1__.iter_mut() { sdk__::wipe::Wipe::wipe(x1__); } sdk__::typed::wipe_storage(l1__); } sdk__::wipe::Wipe::wipe(&mut self.max_tx_fee); sdk__::wipe::Wipe::wipe(&mut self.metadata); sdk__::wipe::Wipe::wipe(&mut self.request_id); if let ::core::option::Option::Some(x1__) = &mut self.tip { sdk__::wipe::Wipe::wipe(x1__); } self.tip = ::core::option::Option::None; } }
impl sdk__::typed::Typed for ChannelDepositWithNotesRequest { fn schema() -> &'static sdk__::schema::Node { &S__ChannelDepositWithNotesRequest } }
pub static S__ChannelDepositWithNotesRequest: sdk__::schema::Node = sdk__::schema::Node::Map(&F__189);
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ChannelDepositWithNotesResponse {
    Submitted(ChannelDepositWithNotesResponse_Submitted),
    Unavailable(ChannelDepositWithNotesResponse_Unavailable),
}
impl sdk__::typed::Encode for ChannelDepositWithNotesResponse { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { match self { Self::Submitted(x1__) => { sdk__::typed::Encode::encode(x1__, s__); } Self::Unavailable(x1__) => { sdk__::typed::Encode::encode(x1__, s__); } } } }
impl sdk__::typed::FromValid for ChannelDepositWithNotesResponse { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { match sdk__::schema::select_arm(&S__ChannelDepositWithNotesResponse, v__)? { 0 => ::core::option::Option::Some(Self::Submitted(<ChannelDepositWithNotesResponse_Submitted as sdk__::typed::FromValid>::from_valid(v__)?)), 1 => ::core::option::Option::Some(Self::Unavailable(<ChannelDepositWithNotesResponse_Unavailable as sdk__::typed::FromValid>::from_valid(v__)?)), _ => ::core::option::Option::None } } }
impl sdk__::wipe::Wipe for ChannelDepositWithNotesResponse { fn wipe(&mut self) { match self { Self::Submitted(x1__) => { sdk__::wipe::Wipe::wipe(x1__); } Self::Unavailable(x1__) => { sdk__::wipe::Wipe::wipe(x1__); } }} }
impl sdk__::typed::Typed for ChannelDepositWithNotesResponse { fn schema() -> &'static sdk__::schema::Node { &S__ChannelDepositWithNotesResponse } }
pub static S__ChannelDepositWithNotesResponse: sdk__::schema::Node = sdk__::schema::Node::Choice(&I__190, &P__194);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ChannelDepositWithNotesResponse_Submitted {
    pub tx_hash: Hash,
}
impl sdk__::typed::Encode for ChannelDepositWithNotesResponse_Submitted { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 2usize); sdk__::cbor::write_text(s__, "status"); sdk__::cbor::write_text(s__, "submitted"); sdk__::cbor::write_text(s__, "tx_hash"); sdk__::typed::Encode::encode(&self.tx_hash, s__);  } }
impl sdk__::typed::FromValid for ChannelDepositWithNotesResponse_Submitted { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { tx_hash: <Hash as sdk__::typed::FromValid>::from_valid(v__.get("tx_hash")?)?, }) } }
impl sdk__::wipe::Wipe for ChannelDepositWithNotesResponse_Submitted { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.tx_hash); } }
impl sdk__::typed::Typed for ChannelDepositWithNotesResponse_Submitted { fn schema() -> &'static sdk__::schema::Node { &S__ChannelDepositWithNotesResponse_Submitted } }
static S__ChannelDepositWithNotesResponse_Submitted: sdk__::schema::Node = sdk__::schema::Node::Map(&F__196);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ChannelDepositWithNotesResponse_Unavailable {
    pub code: Code,
    pub reason: Reason,
}
impl sdk__::typed::Encode for ChannelDepositWithNotesResponse_Unavailable { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 3usize); sdk__::cbor::write_text(s__, "code"); sdk__::typed::Encode::encode(&self.code, s__); sdk__::cbor::write_text(s__, "reason"); sdk__::typed::Encode::encode(&self.reason, s__); sdk__::cbor::write_text(s__, "status"); sdk__::cbor::write_text(s__, "unavailable");  } }
impl sdk__::typed::FromValid for ChannelDepositWithNotesResponse_Unavailable { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { code: <Code as sdk__::typed::FromValid>::from_valid(v__.get("code")?)?, reason: <Reason as sdk__::typed::FromValid>::from_valid(v__.get("reason")?)?, }) } }
impl sdk__::wipe::Wipe for ChannelDepositWithNotesResponse_Unavailable { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.code); sdk__::wipe::Wipe::wipe(&mut self.reason); } }
impl sdk__::typed::Typed for ChannelDepositWithNotesResponse_Unavailable { fn schema() -> &'static sdk__::schema::Node { &S__ChannelDepositWithNotesResponse_Unavailable } }
static S__ChannelDepositWithNotesResponse_Unavailable: sdk__::schema::Node = sdk__::schema::Node::Map(&F__198);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ChannelInscribeOp {
    pub channel_id: Hash,
    pub inscription: ::std::vec::Vec<u8>,
    pub parent: Hash,
    pub signer: Key,
}
impl sdk__::typed::Encode for ChannelInscribeOp { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 5usize); sdk__::cbor::write_text(s__, "kind"); sdk__::cbor::write_text(s__, "channel-inscribe"); sdk__::cbor::write_text(s__, "parent"); sdk__::typed::Encode::encode(&self.parent, s__); sdk__::cbor::write_text(s__, "signer"); sdk__::typed::Encode::encode(&self.signer, s__); sdk__::cbor::write_text(s__, "channel_id"); sdk__::typed::Encode::encode(&self.channel_id, s__); sdk__::cbor::write_text(s__, "inscription"); sdk__::cbor::write_bytes(s__, &self.inscription);  } }
impl sdk__::typed::FromValid for ChannelInscribeOp { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { channel_id: <Hash as sdk__::typed::FromValid>::from_valid(v__.get("channel_id")?)?, inscription: (v__.get("inscription")?).as_bytes()?.to_vec(), parent: <Hash as sdk__::typed::FromValid>::from_valid(v__.get("parent")?)?, signer: <Key as sdk__::typed::FromValid>::from_valid(v__.get("signer")?)?, }) } }
impl sdk__::wipe::Wipe for ChannelInscribeOp { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.channel_id); sdk__::wipe::Wipe::wipe(&mut self.inscription); sdk__::wipe::Wipe::wipe(&mut self.parent); sdk__::wipe::Wipe::wipe(&mut self.signer); } }
impl sdk__::typed::Typed for ChannelInscribeOp { fn schema() -> &'static sdk__::schema::Node { &S__ChannelInscribeOp } }
pub static S__ChannelInscribeOp: sdk__::schema::Node = sdk__::schema::Node::Map(&F__200);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ChannelMultiSigProof {
    pub signatures: ::std::vec::Vec<ChannelSignature>,
}
impl sdk__::typed::Encode for ChannelMultiSigProof { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 2usize); sdk__::cbor::write_text(s__, "kind"); sdk__::cbor::write_text(s__, "channel-multi-sig"); sdk__::cbor::write_text(s__, "signatures"); { let l1__ = &self.signatures; sdk__::cbor::write_array_head(s__, l1__.len()); for x1__ in l1__.iter() { sdk__::typed::Encode::encode(x1__, s__); } }  } }
impl sdk__::typed::FromValid for ChannelMultiSigProof { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { signatures: { let xs1__ = (v__.get("signatures")?).as_array()?; let mut o1__: ::std::vec::Vec<ChannelSignature> = ::std::vec::Vec::with_capacity(xs1__.len()); for x1__ in xs1__ { o1__.push(<ChannelSignature as sdk__::typed::FromValid>::from_valid(x1__)?); } o1__ }, }) } }
impl sdk__::wipe::Wipe for ChannelMultiSigProof { fn wipe(&mut self) { { let l1__ = &mut self.signatures; for x1__ in l1__.iter_mut() { sdk__::wipe::Wipe::wipe(x1__); } sdk__::typed::wipe_storage(l1__); } } }
impl sdk__::typed::Typed for ChannelMultiSigProof { fn schema() -> &'static sdk__::schema::Node { &S__ChannelMultiSigProof } }
pub static S__ChannelMultiSigProof: sdk__::schema::Node = sdk__::schema::Node::Map(&F__203);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ChannelSignature {
    pub key_index: u16,
    pub signature: Signature,
}
impl sdk__::typed::Encode for ChannelSignature { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 2usize); sdk__::cbor::write_text(s__, "key_index"); sdk__::cbor::write_uint(s__, u64::from(*(&self.key_index))); sdk__::cbor::write_text(s__, "signature"); sdk__::typed::Encode::encode(&self.signature, s__);  } }
impl sdk__::typed::FromValid for ChannelSignature { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { key_index: <u16>::try_from((v__.get("key_index")?).as_u64()?).ok()?, signature: <Signature as sdk__::typed::FromValid>::from_valid(v__.get("signature")?)?, }) } }
impl sdk__::wipe::Wipe for ChannelSignature { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.key_index); sdk__::wipe::Wipe::wipe(&mut self.signature); } }
impl sdk__::typed::Typed for ChannelSignature { fn schema() -> &'static sdk__::schema::Node { &S__ChannelSignature } }
pub static S__ChannelSignature: sdk__::schema::Node = sdk__::schema::Node::Map(&F__204);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ChannelStateRequest {
    pub channel_id: Hash,
}
impl sdk__::typed::Encode for ChannelStateRequest { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 1usize); sdk__::cbor::write_text(s__, "channel_id"); sdk__::typed::Encode::encode(&self.channel_id, s__);  } }
impl sdk__::typed::FromValid for ChannelStateRequest { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { channel_id: <Hash as sdk__::typed::FromValid>::from_valid(v__.get("channel_id")?)?, }) } }
impl sdk__::wipe::Wipe for ChannelStateRequest { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.channel_id); } }
impl sdk__::typed::Typed for ChannelStateRequest { fn schema() -> &'static sdk__::schema::Node { &S__ChannelStateRequest } }
pub static S__ChannelStateRequest: sdk__::schema::Node = sdk__::schema::Node::Map(&F__205);
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ChannelStateResponse {
    NotFound(ChannelStateResponse_NotFound),
    Unavailable(ChannelStateResponse_Unavailable),
    Ok(ChannelStateResponse_Ok),
}
impl sdk__::typed::Encode for ChannelStateResponse { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { match self { Self::NotFound(x1__) => { sdk__::typed::Encode::encode(x1__, s__); } Self::Unavailable(x1__) => { sdk__::typed::Encode::encode(x1__, s__); } Self::Ok(x1__) => { sdk__::typed::Encode::encode(x1__, s__); } } } }
impl sdk__::typed::FromValid for ChannelStateResponse { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { match sdk__::schema::select_arm(&S__ChannelStateResponse, v__)? { 0 => ::core::option::Option::Some(Self::NotFound(<ChannelStateResponse_NotFound as sdk__::typed::FromValid>::from_valid(v__)?)), 1 => ::core::option::Option::Some(Self::Unavailable(<ChannelStateResponse_Unavailable as sdk__::typed::FromValid>::from_valid(v__)?)), 2 => ::core::option::Option::Some(Self::Ok(<ChannelStateResponse_Ok as sdk__::typed::FromValid>::from_valid(v__)?)), _ => ::core::option::Option::None } } }
impl sdk__::wipe::Wipe for ChannelStateResponse { fn wipe(&mut self) { match self { Self::NotFound(x1__) => { sdk__::wipe::Wipe::wipe(x1__); } Self::Unavailable(x1__) => { sdk__::wipe::Wipe::wipe(x1__); } Self::Ok(x1__) => { sdk__::wipe::Wipe::wipe(x1__); } }} }
impl sdk__::typed::Typed for ChannelStateResponse { fn schema() -> &'static sdk__::schema::Node { &S__ChannelStateResponse } }
pub static S__ChannelStateResponse: sdk__::schema::Node = sdk__::schema::Node::Choice(&I__206, &P__213);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ChannelStateResponse_NotFound {
}
impl sdk__::typed::Encode for ChannelStateResponse_NotFound { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 1usize); sdk__::cbor::write_text(s__, "status"); sdk__::cbor::write_text(s__, "not-found");  } }
impl sdk__::typed::FromValid for ChannelStateResponse_NotFound { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { }) } }
impl sdk__::wipe::Wipe for ChannelStateResponse_NotFound { fn wipe(&mut self) { } }
impl sdk__::typed::Typed for ChannelStateResponse_NotFound { fn schema() -> &'static sdk__::schema::Node { &S__ChannelStateResponse_NotFound } }
static S__ChannelStateResponse_NotFound: sdk__::schema::Node = sdk__::schema::Node::Map(&F__215);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ChannelStateResponse_Unavailable {
    pub code: Code,
    pub reason: Reason,
}
impl sdk__::typed::Encode for ChannelStateResponse_Unavailable { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 3usize); sdk__::cbor::write_text(s__, "code"); sdk__::typed::Encode::encode(&self.code, s__); sdk__::cbor::write_text(s__, "reason"); sdk__::typed::Encode::encode(&self.reason, s__); sdk__::cbor::write_text(s__, "status"); sdk__::cbor::write_text(s__, "unavailable");  } }
impl sdk__::typed::FromValid for ChannelStateResponse_Unavailable { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { code: <Code as sdk__::typed::FromValid>::from_valid(v__.get("code")?)?, reason: <Reason as sdk__::typed::FromValid>::from_valid(v__.get("reason")?)?, }) } }
impl sdk__::wipe::Wipe for ChannelStateResponse_Unavailable { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.code); sdk__::wipe::Wipe::wipe(&mut self.reason); } }
impl sdk__::typed::Typed for ChannelStateResponse_Unavailable { fn schema() -> &'static sdk__::schema::Node { &S__ChannelStateResponse_Unavailable } }
static S__ChannelStateResponse_Unavailable: sdk__::schema::Node = sdk__::schema::Node::Map(&F__217);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ChannelStateResponse_Ok {
    pub accredited_keys: ::std::vec::Vec<Key>,
    pub config_tip_hash: Hash,
    pub configuration_threshold: u16,
    pub posting_timeframe: u32,
    pub posting_timeout: u32,
    pub tip_message: Hash,
    pub tip_sequencer: u16,
    pub tip_sequencer_starting_slot: u64,
    pub tip_slot: u64,
    pub transfer_threshold: u16,
}
impl sdk__::typed::Encode for ChannelStateResponse_Ok { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 11usize); sdk__::cbor::write_text(s__, "status"); sdk__::cbor::write_text(s__, "ok"); sdk__::cbor::write_text(s__, "tip_slot"); sdk__::cbor::write_uint(s__, *(&self.tip_slot)); sdk__::cbor::write_text(s__, "tip_message"); sdk__::typed::Encode::encode(&self.tip_message, s__); sdk__::cbor::write_text(s__, "tip_sequencer"); sdk__::cbor::write_uint(s__, u64::from(*(&self.tip_sequencer))); sdk__::cbor::write_text(s__, "accredited_keys"); { let l1__ = &self.accredited_keys; sdk__::cbor::write_array_head(s__, l1__.len()); for x1__ in l1__.iter() { sdk__::typed::Encode::encode(x1__, s__); } } sdk__::cbor::write_text(s__, "config_tip_hash"); sdk__::typed::Encode::encode(&self.config_tip_hash, s__); sdk__::cbor::write_text(s__, "posting_timeout"); sdk__::cbor::write_uint(s__, u64::from(*(&self.posting_timeout))); sdk__::cbor::write_text(s__, "posting_timeframe"); sdk__::cbor::write_uint(s__, u64::from(*(&self.posting_timeframe))); sdk__::cbor::write_text(s__, "transfer_threshold"); sdk__::cbor::write_uint(s__, u64::from(*(&self.transfer_threshold))); sdk__::cbor::write_text(s__, "configuration_threshold"); sdk__::cbor::write_uint(s__, u64::from(*(&self.configuration_threshold))); sdk__::cbor::write_text(s__, "tip_sequencer_starting_slot"); sdk__::cbor::write_uint(s__, *(&self.tip_sequencer_starting_slot));  } }
impl sdk__::typed::FromValid for ChannelStateResponse_Ok { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { accredited_keys: { let xs1__ = (v__.get("accredited_keys")?).as_array()?; let mut o1__: ::std::vec::Vec<Key> = ::std::vec::Vec::with_capacity(xs1__.len()); for x1__ in xs1__ { o1__.push(<Key as sdk__::typed::FromValid>::from_valid(x1__)?); } o1__ }, config_tip_hash: <Hash as sdk__::typed::FromValid>::from_valid(v__.get("config_tip_hash")?)?, configuration_threshold: <u16>::try_from((v__.get("configuration_threshold")?).as_u64()?).ok()?, posting_timeframe: <u32>::try_from((v__.get("posting_timeframe")?).as_u64()?).ok()?, posting_timeout: <u32>::try_from((v__.get("posting_timeout")?).as_u64()?).ok()?, tip_message: <Hash as sdk__::typed::FromValid>::from_valid(v__.get("tip_message")?)?, tip_sequencer: <u16>::try_from((v__.get("tip_sequencer")?).as_u64()?).ok()?, tip_sequencer_starting_slot: (v__.get("tip_sequencer_starting_slot")?).as_u64()?, tip_slot: (v__.get("tip_slot")?).as_u64()?, transfer_threshold: <u16>::try_from((v__.get("transfer_threshold")?).as_u64()?).ok()?, }) } }
impl sdk__::wipe::Wipe for ChannelStateResponse_Ok { fn wipe(&mut self) { { let l1__ = &mut self.accredited_keys; for x1__ in l1__.iter_mut() { sdk__::wipe::Wipe::wipe(x1__); } sdk__::typed::wipe_storage(l1__); } sdk__::wipe::Wipe::wipe(&mut self.config_tip_hash); sdk__::wipe::Wipe::wipe(&mut self.configuration_threshold); sdk__::wipe::Wipe::wipe(&mut self.posting_timeframe); sdk__::wipe::Wipe::wipe(&mut self.posting_timeout); sdk__::wipe::Wipe::wipe(&mut self.tip_message); sdk__::wipe::Wipe::wipe(&mut self.tip_sequencer); sdk__::wipe::Wipe::wipe(&mut self.tip_sequencer_starting_slot); sdk__::wipe::Wipe::wipe(&mut self.tip_slot); sdk__::wipe::Wipe::wipe(&mut self.transfer_threshold); } }
impl sdk__::typed::Typed for ChannelStateResponse_Ok { fn schema() -> &'static sdk__::schema::Node { &S__ChannelStateResponse_Ok } }
static S__ChannelStateResponse_Ok: sdk__::schema::Node = sdk__::schema::Node::Map(&F__220);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ChannelTransferOp {
    pub channel_id: Hash,
    pub inputs: ::std::vec::Vec<NoteId>,
    pub outputs: ::std::vec::Vec<Note>,
}
impl sdk__::typed::Encode for ChannelTransferOp { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 4usize); sdk__::cbor::write_text(s__, "kind"); sdk__::cbor::write_text(s__, "channel-transfer"); sdk__::cbor::write_text(s__, "inputs"); { let l1__ = &self.inputs; sdk__::cbor::write_array_head(s__, l1__.len()); for x1__ in l1__.iter() { sdk__::typed::Encode::encode(x1__, s__); } } sdk__::cbor::write_text(s__, "outputs"); { let l1__ = &self.outputs; sdk__::cbor::write_array_head(s__, l1__.len()); for x1__ in l1__.iter() { sdk__::typed::Encode::encode(x1__, s__); } } sdk__::cbor::write_text(s__, "channel_id"); sdk__::typed::Encode::encode(&self.channel_id, s__);  } }
impl sdk__::typed::FromValid for ChannelTransferOp { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { channel_id: <Hash as sdk__::typed::FromValid>::from_valid(v__.get("channel_id")?)?, inputs: { let xs1__ = (v__.get("inputs")?).as_array()?; let mut o1__: ::std::vec::Vec<NoteId> = ::std::vec::Vec::with_capacity(xs1__.len()); for x1__ in xs1__ { o1__.push(<NoteId as sdk__::typed::FromValid>::from_valid(x1__)?); } o1__ }, outputs: { let xs1__ = (v__.get("outputs")?).as_array()?; let mut o1__: ::std::vec::Vec<Note> = ::std::vec::Vec::with_capacity(xs1__.len()); for x1__ in xs1__ { o1__.push(<Note as sdk__::typed::FromValid>::from_valid(x1__)?); } o1__ }, }) } }
impl sdk__::wipe::Wipe for ChannelTransferOp { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.channel_id); { let l1__ = &mut self.inputs; for x1__ in l1__.iter_mut() { sdk__::wipe::Wipe::wipe(x1__); } sdk__::typed::wipe_storage(l1__); } { let l1__ = &mut self.outputs; for x1__ in l1__.iter_mut() { sdk__::wipe::Wipe::wipe(x1__); } sdk__::typed::wipe_storage(l1__); } } }
impl sdk__::typed::Typed for ChannelTransferOp { fn schema() -> &'static sdk__::schema::Node { &S__ChannelTransferOp } }
pub static S__ChannelTransferOp: sdk__::schema::Node = sdk__::schema::Node::Map(&F__224);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ChannelWithdrawOp {
    pub channel_id: Hash,
    pub inputs: ::std::vec::Vec<NoteId>,
}
impl sdk__::typed::Encode for ChannelWithdrawOp { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 3usize); sdk__::cbor::write_text(s__, "kind"); sdk__::cbor::write_text(s__, "channel-withdraw"); sdk__::cbor::write_text(s__, "inputs"); { let l1__ = &self.inputs; sdk__::cbor::write_array_head(s__, l1__.len()); for x1__ in l1__.iter() { sdk__::typed::Encode::encode(x1__, s__); } } sdk__::cbor::write_text(s__, "channel_id"); sdk__::typed::Encode::encode(&self.channel_id, s__);  } }
impl sdk__::typed::FromValid for ChannelWithdrawOp { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { channel_id: <Hash as sdk__::typed::FromValid>::from_valid(v__.get("channel_id")?)?, inputs: { let xs1__ = (v__.get("inputs")?).as_array()?; let mut o1__: ::std::vec::Vec<NoteId> = ::std::vec::Vec::with_capacity(xs1__.len()); for x1__ in xs1__ { o1__.push(<NoteId as sdk__::typed::FromValid>::from_valid(x1__)?); } o1__ }, }) } }
impl sdk__::wipe::Wipe for ChannelWithdrawOp { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.channel_id); { let l1__ = &mut self.inputs; for x1__ in l1__.iter_mut() { sdk__::wipe::Wipe::wipe(x1__); } sdk__::typed::wipe_storage(l1__); } } }
impl sdk__::typed::Typed for ChannelWithdrawOp { fn schema() -> &'static sdk__::schema::Node { &S__ChannelWithdrawOp } }
pub static S__ChannelWithdrawOp: sdk__::schema::Node = sdk__::schema::Node::Map(&F__227);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ClaimableVoucher {
    pub commitment: Hash,
    pub nullifier: Hash,
}
impl sdk__::typed::Encode for ClaimableVoucher { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 2usize); sdk__::cbor::write_text(s__, "nullifier"); sdk__::typed::Encode::encode(&self.nullifier, s__); sdk__::cbor::write_text(s__, "commitment"); sdk__::typed::Encode::encode(&self.commitment, s__);  } }
impl sdk__::typed::FromValid for ClaimableVoucher { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { commitment: <Hash as sdk__::typed::FromValid>::from_valid(v__.get("commitment")?)?, nullifier: <Hash as sdk__::typed::FromValid>::from_valid(v__.get("nullifier")?)?, }) } }
impl sdk__::wipe::Wipe for ClaimableVoucher { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.commitment); sdk__::wipe::Wipe::wipe(&mut self.nullifier); } }
impl sdk__::typed::Typed for ClaimableVoucher { fn schema() -> &'static sdk__::schema::Node { &S__ClaimableVoucher } }
pub static S__ClaimableVoucher: sdk__::schema::Node = sdk__::schema::Node::Map(&F__228);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ClaimableVouchersRequest {
    pub tip: ::core::option::Option<HeaderId>,
}
impl sdk__::typed::Encode for ClaimableVouchersRequest { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 0usize + usize::from(self.tip.is_some())); if let ::core::option::Option::Some(x1__) = &self.tip { sdk__::cbor::write_text(s__, "tip"); sdk__::typed::Encode::encode(x1__, s__); }  } }
impl sdk__::typed::FromValid for ClaimableVouchersRequest { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { tip: match v__.get("tip") { ::core::option::Option::Some(x1__) => ::core::option::Option::Some(<HeaderId as sdk__::typed::FromValid>::from_valid(x1__)?), ::core::option::Option::None => ::core::option::Option::None }, }) } }
impl sdk__::wipe::Wipe for ClaimableVouchersRequest { fn wipe(&mut self) { if let ::core::option::Option::Some(x1__) = &mut self.tip { sdk__::wipe::Wipe::wipe(x1__); } self.tip = ::core::option::Option::None; } }
impl sdk__::typed::Typed for ClaimableVouchersRequest { fn schema() -> &'static sdk__::schema::Node { &S__ClaimableVouchersRequest } }
pub static S__ClaimableVouchersRequest: sdk__::schema::Node = sdk__::schema::Node::Map(&F__229);
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ClaimableVouchersResponse {
    Unavailable(ClaimableVouchersResponse_Unavailable),
    Ok(ClaimableVouchersResponse_Ok),
}
impl sdk__::typed::Encode for ClaimableVouchersResponse { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { match self { Self::Unavailable(x1__) => { sdk__::typed::Encode::encode(x1__, s__); } Self::Ok(x1__) => { sdk__::typed::Encode::encode(x1__, s__); } } } }
impl sdk__::typed::FromValid for ClaimableVouchersResponse { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { match sdk__::schema::select_arm(&S__ClaimableVouchersResponse, v__)? { 0 => ::core::option::Option::Some(Self::Unavailable(<ClaimableVouchersResponse_Unavailable as sdk__::typed::FromValid>::from_valid(v__)?)), 1 => ::core::option::Option::Some(Self::Ok(<ClaimableVouchersResponse_Ok as sdk__::typed::FromValid>::from_valid(v__)?)), _ => ::core::option::Option::None } } }
impl sdk__::wipe::Wipe for ClaimableVouchersResponse { fn wipe(&mut self) { match self { Self::Unavailable(x1__) => { sdk__::wipe::Wipe::wipe(x1__); } Self::Ok(x1__) => { sdk__::wipe::Wipe::wipe(x1__); } }} }
impl sdk__::typed::Typed for ClaimableVouchersResponse { fn schema() -> &'static sdk__::schema::Node { &S__ClaimableVouchersResponse } }
pub static S__ClaimableVouchersResponse: sdk__::schema::Node = sdk__::schema::Node::Choice(&I__230, &P__234);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ClaimableVouchersResponse_Unavailable {
    pub code: Code,
    pub reason: Reason,
}
impl sdk__::typed::Encode for ClaimableVouchersResponse_Unavailable { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 3usize); sdk__::cbor::write_text(s__, "code"); sdk__::typed::Encode::encode(&self.code, s__); sdk__::cbor::write_text(s__, "reason"); sdk__::typed::Encode::encode(&self.reason, s__); sdk__::cbor::write_text(s__, "status"); sdk__::cbor::write_text(s__, "unavailable");  } }
impl sdk__::typed::FromValid for ClaimableVouchersResponse_Unavailable { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { code: <Code as sdk__::typed::FromValid>::from_valid(v__.get("code")?)?, reason: <Reason as sdk__::typed::FromValid>::from_valid(v__.get("reason")?)?, }) } }
impl sdk__::wipe::Wipe for ClaimableVouchersResponse_Unavailable { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.code); sdk__::wipe::Wipe::wipe(&mut self.reason); } }
impl sdk__::typed::Typed for ClaimableVouchersResponse_Unavailable { fn schema() -> &'static sdk__::schema::Node { &S__ClaimableVouchersResponse_Unavailable } }
static S__ClaimableVouchersResponse_Unavailable: sdk__::schema::Node = sdk__::schema::Node::Map(&F__236);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ClaimableVouchersResponse_Ok {
    pub reward_amount: u64,
    pub tip: HeaderId,
    pub total_claimable: u64,
    pub vouchers: ::std::vec::Vec<ClaimableVoucher>,
}
impl sdk__::typed::Encode for ClaimableVouchersResponse_Ok { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 5usize); sdk__::cbor::write_text(s__, "tip"); sdk__::typed::Encode::encode(&self.tip, s__); sdk__::cbor::write_text(s__, "status"); sdk__::cbor::write_text(s__, "ok"); sdk__::cbor::write_text(s__, "vouchers"); { let l1__ = &self.vouchers; sdk__::cbor::write_array_head(s__, l1__.len()); for x1__ in l1__.iter() { sdk__::typed::Encode::encode(x1__, s__); } } sdk__::cbor::write_text(s__, "reward_amount"); sdk__::cbor::write_uint(s__, *(&self.reward_amount)); sdk__::cbor::write_text(s__, "total_claimable"); sdk__::cbor::write_uint(s__, *(&self.total_claimable));  } }
impl sdk__::typed::FromValid for ClaimableVouchersResponse_Ok { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { reward_amount: (v__.get("reward_amount")?).as_u64()?, tip: <HeaderId as sdk__::typed::FromValid>::from_valid(v__.get("tip")?)?, total_claimable: (v__.get("total_claimable")?).as_u64()?, vouchers: { let xs1__ = (v__.get("vouchers")?).as_array()?; let mut o1__: ::std::vec::Vec<ClaimableVoucher> = ::std::vec::Vec::with_capacity(xs1__.len()); for x1__ in xs1__ { o1__.push(<ClaimableVoucher as sdk__::typed::FromValid>::from_valid(x1__)?); } o1__ }, }) } }
impl sdk__::wipe::Wipe for ClaimableVouchersResponse_Ok { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.reward_amount); sdk__::wipe::Wipe::wipe(&mut self.tip); sdk__::wipe::Wipe::wipe(&mut self.total_claimable); { let l1__ = &mut self.vouchers; for x1__ in l1__.iter_mut() { sdk__::wipe::Wipe::wipe(x1__); } sdk__::typed::wipe_storage(l1__); } } }
impl sdk__::typed::Typed for ClaimableVouchersResponse_Ok { fn schema() -> &'static sdk__::schema::Node { &S__ClaimableVouchersResponse_Ok } }
static S__ClaimableVouchersResponse_Ok: sdk__::schema::Node = sdk__::schema::Node::Map(&F__239);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Code(pub sdk__::typed::BoundedText<1, 64>);
impl sdk__::typed::Encode for Code { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_text(s__, (&self.0).as_str()); } }
impl sdk__::typed::FromValid for Code { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self(<sdk__::typed::BoundedText<1, 64>>::new((v__).as_str()?).ok()?)) } }
impl sdk__::wipe::Wipe for Code { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.0);} }
impl sdk__::typed::Typed for Code { fn schema() -> &'static sdk__::schema::Node { &S__Code } }
pub static S__Code: sdk__::schema::Node = sdk__::schema::Node::Text(sdk__::schema::Size { min: 1, max: 64 });
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CryptarchiaInfoRequest {
}
impl sdk__::typed::Encode for CryptarchiaInfoRequest { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 0usize);  } }
impl sdk__::typed::FromValid for CryptarchiaInfoRequest { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { }) } }
impl sdk__::wipe::Wipe for CryptarchiaInfoRequest { fn wipe(&mut self) { } }
impl sdk__::typed::Typed for CryptarchiaInfoRequest { fn schema() -> &'static sdk__::schema::Node { &S__CryptarchiaInfoRequest } }
pub static S__CryptarchiaInfoRequest: sdk__::schema::Node = sdk__::schema::Node::Map(&F__240);
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CryptarchiaInfoResponse {
    Unavailable(CryptarchiaInfoResponse_Unavailable),
    Ok(CryptarchiaInfoResponse_Ok),
}
impl sdk__::typed::Encode for CryptarchiaInfoResponse { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { match self { Self::Unavailable(x1__) => { sdk__::typed::Encode::encode(x1__, s__); } Self::Ok(x1__) => { sdk__::typed::Encode::encode(x1__, s__); } } } }
impl sdk__::typed::FromValid for CryptarchiaInfoResponse { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { match sdk__::schema::select_arm(&S__CryptarchiaInfoResponse, v__)? { 0 => ::core::option::Option::Some(Self::Unavailable(<CryptarchiaInfoResponse_Unavailable as sdk__::typed::FromValid>::from_valid(v__)?)), 1 => ::core::option::Option::Some(Self::Ok(<CryptarchiaInfoResponse_Ok as sdk__::typed::FromValid>::from_valid(v__)?)), _ => ::core::option::Option::None } } }
impl sdk__::wipe::Wipe for CryptarchiaInfoResponse { fn wipe(&mut self) { match self { Self::Unavailable(x1__) => { sdk__::wipe::Wipe::wipe(x1__); } Self::Ok(x1__) => { sdk__::wipe::Wipe::wipe(x1__); } }} }
impl sdk__::typed::Typed for CryptarchiaInfoResponse { fn schema() -> &'static sdk__::schema::Node { &S__CryptarchiaInfoResponse } }
pub static S__CryptarchiaInfoResponse: sdk__::schema::Node = sdk__::schema::Node::Choice(&I__241, &P__245);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CryptarchiaInfoResponse_Unavailable {
    pub code: Code,
    pub reason: Reason,
}
impl sdk__::typed::Encode for CryptarchiaInfoResponse_Unavailable { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 3usize); sdk__::cbor::write_text(s__, "code"); sdk__::typed::Encode::encode(&self.code, s__); sdk__::cbor::write_text(s__, "reason"); sdk__::typed::Encode::encode(&self.reason, s__); sdk__::cbor::write_text(s__, "status"); sdk__::cbor::write_text(s__, "unavailable");  } }
impl sdk__::typed::FromValid for CryptarchiaInfoResponse_Unavailable { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { code: <Code as sdk__::typed::FromValid>::from_valid(v__.get("code")?)?, reason: <Reason as sdk__::typed::FromValid>::from_valid(v__.get("reason")?)?, }) } }
impl sdk__::wipe::Wipe for CryptarchiaInfoResponse_Unavailable { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.code); sdk__::wipe::Wipe::wipe(&mut self.reason); } }
impl sdk__::typed::Typed for CryptarchiaInfoResponse_Unavailable { fn schema() -> &'static sdk__::schema::Node { &S__CryptarchiaInfoResponse_Unavailable } }
static S__CryptarchiaInfoResponse_Unavailable: sdk__::schema::Node = sdk__::schema::Node::Map(&F__247);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CryptarchiaInfoResponse_Ok {
    pub height: u64,
    pub lib: HeaderId,
    pub mode: CryptarchiaInfoResponse_Ok_Mode,
    pub slot: u64,
    pub tip: HeaderId,
}
impl sdk__::typed::Encode for CryptarchiaInfoResponse_Ok { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 6usize); sdk__::cbor::write_text(s__, "lib"); sdk__::typed::Encode::encode(&self.lib, s__); sdk__::cbor::write_text(s__, "tip"); sdk__::typed::Encode::encode(&self.tip, s__); sdk__::cbor::write_text(s__, "mode"); sdk__::typed::Encode::encode(&self.mode, s__); sdk__::cbor::write_text(s__, "slot"); sdk__::cbor::write_uint(s__, *(&self.slot)); sdk__::cbor::write_text(s__, "height"); sdk__::cbor::write_uint(s__, *(&self.height)); sdk__::cbor::write_text(s__, "status"); sdk__::cbor::write_text(s__, "ok");  } }
impl sdk__::typed::FromValid for CryptarchiaInfoResponse_Ok { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { height: (v__.get("height")?).as_u64()?, lib: <HeaderId as sdk__::typed::FromValid>::from_valid(v__.get("lib")?)?, mode: <CryptarchiaInfoResponse_Ok_Mode as sdk__::typed::FromValid>::from_valid(v__.get("mode")?)?, slot: (v__.get("slot")?).as_u64()?, tip: <HeaderId as sdk__::typed::FromValid>::from_valid(v__.get("tip")?)?, }) } }
impl sdk__::wipe::Wipe for CryptarchiaInfoResponse_Ok { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.height); sdk__::wipe::Wipe::wipe(&mut self.lib); sdk__::wipe::Wipe::wipe(&mut self.mode); sdk__::wipe::Wipe::wipe(&mut self.slot); sdk__::wipe::Wipe::wipe(&mut self.tip); } }
impl sdk__::typed::Typed for CryptarchiaInfoResponse_Ok { fn schema() -> &'static sdk__::schema::Node { &S__CryptarchiaInfoResponse_Ok } }
static S__CryptarchiaInfoResponse_Ok: sdk__::schema::Node = sdk__::schema::Node::Map(&F__249);
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CryptarchiaInfoResponse_Ok_Mode {
    Other,
    Online,
    Bootstrapping,
}
impl sdk__::typed::Encode for CryptarchiaInfoResponse_Ok_Mode { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { match self { Self::Other => { sdk__::cbor::write_text(s__, "other"); } Self::Online => { sdk__::cbor::write_text(s__, "online"); } Self::Bootstrapping => { sdk__::cbor::write_text(s__, "bootstrapping"); } } } }
impl sdk__::typed::FromValid for CryptarchiaInfoResponse_Ok_Mode { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { match sdk__::schema::select_arm(&S__CryptarchiaInfoResponse_Ok_Mode, v__)? { 0 => ::core::option::Option::Some(Self::Other), 1 => ::core::option::Option::Some(Self::Online), 2 => ::core::option::Option::Some(Self::Bootstrapping), _ => ::core::option::Option::None } } }
impl sdk__::wipe::Wipe for CryptarchiaInfoResponse_Ok_Mode { fn wipe(&mut self) { match self { Self::Other => {} Self::Online => {} Self::Bootstrapping => {} }} }
impl sdk__::typed::Typed for CryptarchiaInfoResponse_Ok_Mode { fn schema() -> &'static sdk__::schema::Node { &S__CryptarchiaInfoResponse_Ok_Mode } }
static S__CryptarchiaInfoResponse_Ok_Mode: sdk__::schema::Node = sdk__::schema::Node::Choice(&I__253, &P__258);
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum DeclarationState {
    Active,
    Pending,
    Inactive,
    Withdrawn,
    Activating,
    NotDeclared,
}
impl sdk__::typed::Encode for DeclarationState { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { match self { Self::Active => { sdk__::cbor::write_text(s__, "active"); } Self::Pending => { sdk__::cbor::write_text(s__, "pending"); } Self::Inactive => { sdk__::cbor::write_text(s__, "inactive"); } Self::Withdrawn => { sdk__::cbor::write_text(s__, "withdrawn"); } Self::Activating => { sdk__::cbor::write_text(s__, "activating"); } Self::NotDeclared => { sdk__::cbor::write_text(s__, "not-declared"); } } } }
impl sdk__::typed::FromValid for DeclarationState { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { match sdk__::schema::select_arm(&S__DeclarationState, v__)? { 0 => ::core::option::Option::Some(Self::Active), 1 => ::core::option::Option::Some(Self::Pending), 2 => ::core::option::Option::Some(Self::Inactive), 3 => ::core::option::Option::Some(Self::Withdrawn), 4 => ::core::option::Option::Some(Self::Activating), 5 => ::core::option::Option::Some(Self::NotDeclared), _ => ::core::option::Option::None } } }
impl sdk__::wipe::Wipe for DeclarationState { fn wipe(&mut self) { match self { Self::Active => {} Self::Pending => {} Self::Inactive => {} Self::Withdrawn => {} Self::Activating => {} Self::NotDeclared => {} }} }
impl sdk__::typed::Typed for DeclarationState { fn schema() -> &'static sdk__::schema::Node { &S__DeclarationState } }
pub static S__DeclarationState: sdk__::schema::Node = sdk__::schema::Node::Choice(&I__265, &P__273);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DeploymentInfoRequest {
}
impl sdk__::typed::Encode for DeploymentInfoRequest { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 0usize);  } }
impl sdk__::typed::FromValid for DeploymentInfoRequest { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { }) } }
impl sdk__::wipe::Wipe for DeploymentInfoRequest { fn wipe(&mut self) { } }
impl sdk__::typed::Typed for DeploymentInfoRequest { fn schema() -> &'static sdk__::schema::Node { &S__DeploymentInfoRequest } }
pub static S__DeploymentInfoRequest: sdk__::schema::Node = sdk__::schema::Node::Map(&F__274);
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum DeploymentInfoResponse {
    Unavailable(DeploymentInfoResponse_Unavailable),
    Ok(DeploymentInfoResponse_Ok),
}
impl sdk__::typed::Encode for DeploymentInfoResponse { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { match self { Self::Unavailable(x1__) => { sdk__::typed::Encode::encode(x1__, s__); } Self::Ok(x1__) => { sdk__::typed::Encode::encode(x1__, s__); } } } }
impl sdk__::typed::FromValid for DeploymentInfoResponse { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { match sdk__::schema::select_arm(&S__DeploymentInfoResponse, v__)? { 0 => ::core::option::Option::Some(Self::Unavailable(<DeploymentInfoResponse_Unavailable as sdk__::typed::FromValid>::from_valid(v__)?)), 1 => ::core::option::Option::Some(Self::Ok(<DeploymentInfoResponse_Ok as sdk__::typed::FromValid>::from_valid(v__)?)), _ => ::core::option::Option::None } } }
impl sdk__::wipe::Wipe for DeploymentInfoResponse { fn wipe(&mut self) { match self { Self::Unavailable(x1__) => { sdk__::wipe::Wipe::wipe(x1__); } Self::Ok(x1__) => { sdk__::wipe::Wipe::wipe(x1__); } }} }
impl sdk__::typed::Typed for DeploymentInfoResponse { fn schema() -> &'static sdk__::schema::Node { &S__DeploymentInfoResponse } }
pub static S__DeploymentInfoResponse: sdk__::schema::Node = sdk__::schema::Node::Choice(&I__275, &P__279);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DeploymentInfoResponse_Unavailable {
    pub code: Code,
    pub reason: Reason,
}
impl sdk__::typed::Encode for DeploymentInfoResponse_Unavailable { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 3usize); sdk__::cbor::write_text(s__, "code"); sdk__::typed::Encode::encode(&self.code, s__); sdk__::cbor::write_text(s__, "reason"); sdk__::typed::Encode::encode(&self.reason, s__); sdk__::cbor::write_text(s__, "status"); sdk__::cbor::write_text(s__, "unavailable");  } }
impl sdk__::typed::FromValid for DeploymentInfoResponse_Unavailable { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { code: <Code as sdk__::typed::FromValid>::from_valid(v__.get("code")?)?, reason: <Reason as sdk__::typed::FromValid>::from_valid(v__.get("reason")?)?, }) } }
impl sdk__::wipe::Wipe for DeploymentInfoResponse_Unavailable { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.code); sdk__::wipe::Wipe::wipe(&mut self.reason); } }
impl sdk__::typed::Typed for DeploymentInfoResponse_Unavailable { fn schema() -> &'static sdk__::schema::Node { &S__DeploymentInfoResponse_Unavailable } }
static S__DeploymentInfoResponse_Unavailable: sdk__::schema::Node = sdk__::schema::Node::Map(&F__281);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DeploymentInfoResponse_Ok {
    pub chain_id: sdk__::typed::BoundedText<1, 256>,
    pub genesis_time: u32,
    pub node_version: sdk__::typed::BoundedText<1, 64>,
    pub protocol_names: ProtocolNames,
}
impl sdk__::typed::Encode for DeploymentInfoResponse_Ok { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 5usize); sdk__::cbor::write_text(s__, "status"); sdk__::cbor::write_text(s__, "ok"); sdk__::cbor::write_text(s__, "chain_id"); sdk__::cbor::write_text(s__, (&self.chain_id).as_str()); sdk__::cbor::write_text(s__, "genesis_time"); sdk__::cbor::write_uint(s__, u64::from(*(&self.genesis_time))); sdk__::cbor::write_text(s__, "node_version"); sdk__::cbor::write_text(s__, (&self.node_version).as_str()); sdk__::cbor::write_text(s__, "protocol_names"); sdk__::typed::Encode::encode(&self.protocol_names, s__);  } }
impl sdk__::typed::FromValid for DeploymentInfoResponse_Ok { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { chain_id: <sdk__::typed::BoundedText<1, 256>>::new((v__.get("chain_id")?).as_str()?).ok()?, genesis_time: <u32>::try_from((v__.get("genesis_time")?).as_u64()?).ok()?, node_version: <sdk__::typed::BoundedText<1, 64>>::new((v__.get("node_version")?).as_str()?).ok()?, protocol_names: <ProtocolNames as sdk__::typed::FromValid>::from_valid(v__.get("protocol_names")?)?, }) } }
impl sdk__::wipe::Wipe for DeploymentInfoResponse_Ok { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.chain_id); sdk__::wipe::Wipe::wipe(&mut self.genesis_time); sdk__::wipe::Wipe::wipe(&mut self.node_version); sdk__::wipe::Wipe::wipe(&mut self.protocol_names); } }
impl sdk__::typed::Typed for DeploymentInfoResponse_Ok { fn schema() -> &'static sdk__::schema::Node { &S__DeploymentInfoResponse_Ok } }
static S__DeploymentInfoResponse_Ok: sdk__::schema::Node = sdk__::schema::Node::Map(&F__285);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Deposit {
    pub amount: u64,
    pub channel_id: Hash,
    pub metadata: ::std::vec::Vec<u8>,
    pub notes: ::std::vec::Vec<DepositNote>,
    pub op_id: Hash,
    pub tx_hash: Hash,
}
impl sdk__::typed::Encode for Deposit { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 7usize); sdk__::cbor::write_text(s__, "kind"); sdk__::cbor::write_text(s__, "deposit"); sdk__::cbor::write_text(s__, "notes"); { let l1__ = &self.notes; sdk__::cbor::write_array_head(s__, l1__.len()); for x1__ in l1__.iter() { sdk__::typed::Encode::encode(x1__, s__); } } sdk__::cbor::write_text(s__, "op_id"); sdk__::typed::Encode::encode(&self.op_id, s__); sdk__::cbor::write_text(s__, "amount"); sdk__::cbor::write_uint(s__, *(&self.amount)); sdk__::cbor::write_text(s__, "tx_hash"); sdk__::typed::Encode::encode(&self.tx_hash, s__); sdk__::cbor::write_text(s__, "metadata"); sdk__::cbor::write_bytes(s__, &self.metadata); sdk__::cbor::write_text(s__, "channel_id"); sdk__::typed::Encode::encode(&self.channel_id, s__);  } }
impl sdk__::typed::FromValid for Deposit { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { amount: (v__.get("amount")?).as_u64()?, channel_id: <Hash as sdk__::typed::FromValid>::from_valid(v__.get("channel_id")?)?, metadata: (v__.get("metadata")?).as_bytes()?.to_vec(), notes: { let xs1__ = (v__.get("notes")?).as_array()?; let mut o1__: ::std::vec::Vec<DepositNote> = ::std::vec::Vec::with_capacity(xs1__.len()); for x1__ in xs1__ { o1__.push(<DepositNote as sdk__::typed::FromValid>::from_valid(x1__)?); } o1__ }, op_id: <Hash as sdk__::typed::FromValid>::from_valid(v__.get("op_id")?)?, tx_hash: <Hash as sdk__::typed::FromValid>::from_valid(v__.get("tx_hash")?)?, }) } }
impl sdk__::wipe::Wipe for Deposit { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.amount); sdk__::wipe::Wipe::wipe(&mut self.channel_id); sdk__::wipe::Wipe::wipe(&mut self.metadata); { let l1__ = &mut self.notes; for x1__ in l1__.iter_mut() { sdk__::wipe::Wipe::wipe(x1__); } sdk__::typed::wipe_storage(l1__); } sdk__::wipe::Wipe::wipe(&mut self.op_id); sdk__::wipe::Wipe::wipe(&mut self.tx_hash); } }
impl sdk__::typed::Typed for Deposit { fn schema() -> &'static sdk__::schema::Node { &S__Deposit } }
pub static S__Deposit: sdk__::schema::Node = sdk__::schema::Node::Map(&F__288);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DepositNote {
    pub note_id: NoteId,
    pub public_key: Key,
    pub value: u64,
}
impl sdk__::typed::Encode for DepositNote { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 3usize); sdk__::cbor::write_text(s__, "value"); sdk__::cbor::write_uint(s__, *(&self.value)); sdk__::cbor::write_text(s__, "note_id"); sdk__::typed::Encode::encode(&self.note_id, s__); sdk__::cbor::write_text(s__, "public_key"); sdk__::typed::Encode::encode(&self.public_key, s__);  } }
impl sdk__::typed::FromValid for DepositNote { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { note_id: <NoteId as sdk__::typed::FromValid>::from_valid(v__.get("note_id")?)?, public_key: <Key as sdk__::typed::FromValid>::from_valid(v__.get("public_key")?)?, value: (v__.get("value")?).as_u64()?, }) } }
impl sdk__::wipe::Wipe for DepositNote { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.note_id); sdk__::wipe::Wipe::wipe(&mut self.public_key); sdk__::wipe::Wipe::wipe(&mut self.value); } }
impl sdk__::typed::Typed for DepositNote { fn schema() -> &'static sdk__::schema::Node { &S__DepositNote } }
pub static S__DepositNote: sdk__::schema::Node = sdk__::schema::Node::Map(&F__289);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Ed25519Proof {
    pub signature: Signature,
}
impl sdk__::typed::Encode for Ed25519Proof { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 2usize); sdk__::cbor::write_text(s__, "kind"); sdk__::cbor::write_text(s__, "ed25519"); sdk__::cbor::write_text(s__, "signature"); sdk__::typed::Encode::encode(&self.signature, s__);  } }
impl sdk__::typed::FromValid for Ed25519Proof { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { signature: <Signature as sdk__::typed::FromValid>::from_valid(v__.get("signature")?)?, }) } }
impl sdk__::wipe::Wipe for Ed25519Proof { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.signature); } }
impl sdk__::typed::Typed for Ed25519Proof { fn schema() -> &'static sdk__::schema::Node { &S__Ed25519Proof } }
pub static S__Ed25519Proof: sdk__::schema::Node = sdk__::schema::Node::Map(&F__291);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EraTiming {
    pub first_epoch: u32,
    pub slot_duration_ms: u64,
    pub slots_per_epoch: u64,
}
impl sdk__::typed::Encode for EraTiming { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 3usize); sdk__::cbor::write_text(s__, "first_epoch"); sdk__::cbor::write_uint(s__, u64::from(*(&self.first_epoch))); sdk__::cbor::write_text(s__, "slots_per_epoch"); sdk__::cbor::write_uint(s__, *(&self.slots_per_epoch)); sdk__::cbor::write_text(s__, "slot_duration_ms"); sdk__::cbor::write_uint(s__, *(&self.slot_duration_ms));  } }
impl sdk__::typed::FromValid for EraTiming { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { first_epoch: <u32>::try_from((v__.get("first_epoch")?).as_u64()?).ok()?, slot_duration_ms: (v__.get("slot_duration_ms")?).as_u64()?, slots_per_epoch: (v__.get("slots_per_epoch")?).as_u64()?, }) } }
impl sdk__::wipe::Wipe for EraTiming { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.first_epoch); sdk__::wipe::Wipe::wipe(&mut self.slot_duration_ms); sdk__::wipe::Wipe::wipe(&mut self.slots_per_epoch); } }
impl sdk__::typed::Typed for EraTiming { fn schema() -> &'static sdk__::schema::Node { &S__EraTiming } }
pub static S__EraTiming: sdk__::schema::Node = sdk__::schema::Node::Map(&F__292);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ForkDigestRequest {
}
impl sdk__::typed::Encode for ForkDigestRequest { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 0usize);  } }
impl sdk__::typed::FromValid for ForkDigestRequest { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { }) } }
impl sdk__::wipe::Wipe for ForkDigestRequest { fn wipe(&mut self) { } }
impl sdk__::typed::Typed for ForkDigestRequest { fn schema() -> &'static sdk__::schema::Node { &S__ForkDigestRequest } }
pub static S__ForkDigestRequest: sdk__::schema::Node = sdk__::schema::Node::Map(&F__293);
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ForkDigestResponse {
    Ok(ForkDigestResponse_Ok),
    Unavailable(ForkDigestResponse_Unavailable),
}
impl sdk__::typed::Encode for ForkDigestResponse { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { match self { Self::Ok(x1__) => { sdk__::typed::Encode::encode(x1__, s__); } Self::Unavailable(x1__) => { sdk__::typed::Encode::encode(x1__, s__); } } } }
impl sdk__::typed::FromValid for ForkDigestResponse { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { match sdk__::schema::select_arm(&S__ForkDigestResponse, v__)? { 0 => ::core::option::Option::Some(Self::Ok(<ForkDigestResponse_Ok as sdk__::typed::FromValid>::from_valid(v__)?)), 1 => ::core::option::Option::Some(Self::Unavailable(<ForkDigestResponse_Unavailable as sdk__::typed::FromValid>::from_valid(v__)?)), _ => ::core::option::Option::None } } }
impl sdk__::wipe::Wipe for ForkDigestResponse { fn wipe(&mut self) { match self { Self::Ok(x1__) => { sdk__::wipe::Wipe::wipe(x1__); } Self::Unavailable(x1__) => { sdk__::wipe::Wipe::wipe(x1__); } }} }
impl sdk__::typed::Typed for ForkDigestResponse { fn schema() -> &'static sdk__::schema::Node { &S__ForkDigestResponse } }
pub static S__ForkDigestResponse: sdk__::schema::Node = sdk__::schema::Node::Choice(&I__294, &P__298);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ForkDigestResponse_Ok {
    pub fork_digest: [u8; 32],
}
impl sdk__::typed::Encode for ForkDigestResponse_Ok { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 2usize); sdk__::cbor::write_text(s__, "status"); sdk__::cbor::write_text(s__, "ok"); sdk__::cbor::write_text(s__, "fork_digest"); sdk__::cbor::write_bytes(s__, &self.fork_digest);  } }
impl sdk__::typed::FromValid for ForkDigestResponse_Ok { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { fork_digest: <[u8; 32]>::try_from((v__.get("fork_digest")?).as_bytes()?).ok()?, }) } }
impl sdk__::wipe::Wipe for ForkDigestResponse_Ok { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.fork_digest); } }
impl sdk__::typed::Typed for ForkDigestResponse_Ok { fn schema() -> &'static sdk__::schema::Node { &S__ForkDigestResponse_Ok } }
static S__ForkDigestResponse_Ok: sdk__::schema::Node = sdk__::schema::Node::Map(&F__301);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ForkDigestResponse_Unavailable {
    pub code: Code,
    pub reason: Reason,
}
impl sdk__::typed::Encode for ForkDigestResponse_Unavailable { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 3usize); sdk__::cbor::write_text(s__, "code"); sdk__::typed::Encode::encode(&self.code, s__); sdk__::cbor::write_text(s__, "reason"); sdk__::typed::Encode::encode(&self.reason, s__); sdk__::cbor::write_text(s__, "status"); sdk__::cbor::write_text(s__, "unavailable");  } }
impl sdk__::typed::FromValid for ForkDigestResponse_Unavailable { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { code: <Code as sdk__::typed::FromValid>::from_valid(v__.get("code")?)?, reason: <Reason as sdk__::typed::FromValid>::from_valid(v__.get("reason")?)?, }) } }
impl sdk__::wipe::Wipe for ForkDigestResponse_Unavailable { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.code); sdk__::wipe::Wipe::wipe(&mut self.reason); } }
impl sdk__::typed::Typed for ForkDigestResponse_Unavailable { fn schema() -> &'static sdk__::schema::Node { &S__ForkDigestResponse_Unavailable } }
static S__ForkDigestResponse_Unavailable: sdk__::schema::Node = sdk__::schema::Node::Map(&F__303);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GenerateKeyRequest {
    pub key_type: KeyType,
    pub title: KeyTitle,
}
impl sdk__::typed::Encode for GenerateKeyRequest { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 2usize); sdk__::cbor::write_text(s__, "title"); sdk__::typed::Encode::encode(&self.title, s__); sdk__::cbor::write_text(s__, "key_type"); sdk__::typed::Encode::encode(&self.key_type, s__);  } }
impl sdk__::typed::FromValid for GenerateKeyRequest { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { key_type: <KeyType as sdk__::typed::FromValid>::from_valid(v__.get("key_type")?)?, title: <KeyTitle as sdk__::typed::FromValid>::from_valid(v__.get("title")?)?, }) } }
impl sdk__::wipe::Wipe for GenerateKeyRequest { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.key_type); sdk__::wipe::Wipe::wipe(&mut self.title); } }
impl sdk__::typed::Typed for GenerateKeyRequest { fn schema() -> &'static sdk__::schema::Node { &S__GenerateKeyRequest } }
pub static S__GenerateKeyRequest: sdk__::schema::Node = sdk__::schema::Node::Map(&F__304);
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum GenerateKeyResponse {
    Unavailable(GenerateKeyResponse_Unavailable),
    NextStartOk(GenerateKeyResponse_NextStartOk),
}
impl sdk__::typed::Encode for GenerateKeyResponse { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { match self { Self::Unavailable(x1__) => { sdk__::typed::Encode::encode(x1__, s__); } Self::NextStartOk(x1__) => { sdk__::typed::Encode::encode(x1__, s__); } } } }
impl sdk__::typed::FromValid for GenerateKeyResponse { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { match sdk__::schema::select_arm(&S__GenerateKeyResponse, v__)? { 0 => ::core::option::Option::Some(Self::Unavailable(<GenerateKeyResponse_Unavailable as sdk__::typed::FromValid>::from_valid(v__)?)), 1 => ::core::option::Option::Some(Self::NextStartOk(<GenerateKeyResponse_NextStartOk as sdk__::typed::FromValid>::from_valid(v__)?)), _ => ::core::option::Option::None } } }
impl sdk__::wipe::Wipe for GenerateKeyResponse { fn wipe(&mut self) { match self { Self::Unavailable(x1__) => { sdk__::wipe::Wipe::wipe(x1__); } Self::NextStartOk(x1__) => { sdk__::wipe::Wipe::wipe(x1__); } }} }
impl sdk__::typed::Typed for GenerateKeyResponse { fn schema() -> &'static sdk__::schema::Node { &S__GenerateKeyResponse } }
pub static S__GenerateKeyResponse: sdk__::schema::Node = sdk__::schema::Node::Choice(&I__305, &P__309);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GenerateKeyResponse_Unavailable {
    pub code: Code,
    pub reason: Reason,
}
impl sdk__::typed::Encode for GenerateKeyResponse_Unavailable { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 3usize); sdk__::cbor::write_text(s__, "code"); sdk__::typed::Encode::encode(&self.code, s__); sdk__::cbor::write_text(s__, "reason"); sdk__::typed::Encode::encode(&self.reason, s__); sdk__::cbor::write_text(s__, "status"); sdk__::cbor::write_text(s__, "unavailable");  } }
impl sdk__::typed::FromValid for GenerateKeyResponse_Unavailable { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { code: <Code as sdk__::typed::FromValid>::from_valid(v__.get("code")?)?, reason: <Reason as sdk__::typed::FromValid>::from_valid(v__.get("reason")?)?, }) } }
impl sdk__::wipe::Wipe for GenerateKeyResponse_Unavailable { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.code); sdk__::wipe::Wipe::wipe(&mut self.reason); } }
impl sdk__::typed::Typed for GenerateKeyResponse_Unavailable { fn schema() -> &'static sdk__::schema::Node { &S__GenerateKeyResponse_Unavailable } }
static S__GenerateKeyResponse_Unavailable: sdk__::schema::Node = sdk__::schema::Node::Map(&F__311);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GenerateKeyResponse_NextStartOk {
    pub public_key: Key,
    pub title: KeyTitle,
}
impl sdk__::typed::Encode for GenerateKeyResponse_NextStartOk { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 4usize); sdk__::cbor::write_text(s__, "title"); sdk__::typed::Encode::encode(&self.title, s__); sdk__::cbor::write_text(s__, "status"); sdk__::cbor::write_text(s__, "ok"); sdk__::cbor::write_text(s__, "applies"); sdk__::cbor::write_text(s__, "next-start"); sdk__::cbor::write_text(s__, "public_key"); sdk__::typed::Encode::encode(&self.public_key, s__);  } }
impl sdk__::typed::FromValid for GenerateKeyResponse_NextStartOk { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { public_key: <Key as sdk__::typed::FromValid>::from_valid(v__.get("public_key")?)?, title: <KeyTitle as sdk__::typed::FromValid>::from_valid(v__.get("title")?)?, }) } }
impl sdk__::wipe::Wipe for GenerateKeyResponse_NextStartOk { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.public_key); sdk__::wipe::Wipe::wipe(&mut self.title); } }
impl sdk__::typed::Typed for GenerateKeyResponse_NextStartOk { fn schema() -> &'static sdk__::schema::Node { &S__GenerateKeyResponse_NextStartOk } }
static S__GenerateKeyResponse_NextStartOk: sdk__::schema::Node = sdk__::schema::Node::Map(&F__314);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Groth16Proof {
    pub pi_a: [u8; 32],
    pub pi_b: [u8; 64],
    pub pi_c: [u8; 32],
}
impl sdk__::typed::Encode for Groth16Proof { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 3usize); sdk__::cbor::write_text(s__, "pi_a"); sdk__::cbor::write_bytes(s__, &self.pi_a); sdk__::cbor::write_text(s__, "pi_b"); sdk__::cbor::write_bytes(s__, &self.pi_b); sdk__::cbor::write_text(s__, "pi_c"); sdk__::cbor::write_bytes(s__, &self.pi_c);  } }
impl sdk__::typed::FromValid for Groth16Proof { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { pi_a: <[u8; 32]>::try_from((v__.get("pi_a")?).as_bytes()?).ok()?, pi_b: <[u8; 64]>::try_from((v__.get("pi_b")?).as_bytes()?).ok()?, pi_c: <[u8; 32]>::try_from((v__.get("pi_c")?).as_bytes()?).ok()?, }) } }
impl sdk__::wipe::Wipe for Groth16Proof { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.pi_a); sdk__::wipe::Wipe::wipe(&mut self.pi_b); sdk__::wipe::Wipe::wipe(&mut self.pi_c); } }
impl sdk__::typed::Typed for Groth16Proof { fn schema() -> &'static sdk__::schema::Node { &S__Groth16Proof } }
pub static S__Groth16Proof: sdk__::schema::Node = sdk__::schema::Node::Map(&F__318);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Hash(pub [u8; 32]);
impl sdk__::typed::Encode for Hash { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_bytes(s__, &self.0); } }
impl sdk__::typed::FromValid for Hash { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self(<[u8; 32]>::try_from((v__).as_bytes()?).ok()?)) } }
impl sdk__::wipe::Wipe for Hash { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.0);} }
impl sdk__::typed::Typed for Hash { fn schema() -> &'static sdk__::schema::Node { &S__Hash } }
pub static S__Hash: sdk__::schema::Node = sdk__::schema::Node::Bytes(sdk__::schema::Size { min: 32, max: 32 });
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Header {
    pub body_root: Hash,
    pub leader_proof: LeaderProof,
    pub parent: HeaderId,
    pub slot: u64,
}
impl sdk__::typed::Encode for Header { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 4usize); sdk__::cbor::write_text(s__, "slot"); sdk__::cbor::write_uint(s__, *(&self.slot)); sdk__::cbor::write_text(s__, "parent"); sdk__::typed::Encode::encode(&self.parent, s__); sdk__::cbor::write_text(s__, "body_root"); sdk__::typed::Encode::encode(&self.body_root, s__); sdk__::cbor::write_text(s__, "leader_proof"); sdk__::typed::Encode::encode(&self.leader_proof, s__);  } }
impl sdk__::typed::FromValid for Header { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { body_root: <Hash as sdk__::typed::FromValid>::from_valid(v__.get("body_root")?)?, leader_proof: <LeaderProof as sdk__::typed::FromValid>::from_valid(v__.get("leader_proof")?)?, parent: <HeaderId as sdk__::typed::FromValid>::from_valid(v__.get("parent")?)?, slot: (v__.get("slot")?).as_u64()?, }) } }
impl sdk__::wipe::Wipe for Header { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.body_root); sdk__::wipe::Wipe::wipe(&mut self.leader_proof); sdk__::wipe::Wipe::wipe(&mut self.parent); sdk__::wipe::Wipe::wipe(&mut self.slot); } }
impl sdk__::typed::Typed for Header { fn schema() -> &'static sdk__::schema::Node { &S__Header } }
pub static S__Header: sdk__::schema::Node = sdk__::schema::Node::Map(&F__319);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HeaderId(pub [u8; 32]);
impl sdk__::typed::Encode for HeaderId { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_bytes(s__, &self.0); } }
impl sdk__::typed::FromValid for HeaderId { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self(<[u8; 32]>::try_from((v__).as_bytes()?).ok()?)) } }
impl sdk__::wipe::Wipe for HeaderId { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.0);} }
impl sdk__::typed::Typed for HeaderId { fn schema() -> &'static sdk__::schema::Node { &S__HeaderId } }
pub static S__HeaderId: sdk__::schema::Node = sdk__::schema::Node::Bytes(sdk__::schema::Size { min: 32, max: 32 });
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Key(pub [u8; 32]);
impl sdk__::typed::Encode for Key { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_bytes(s__, &self.0); } }
impl sdk__::typed::FromValid for Key { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self(<[u8; 32]>::try_from((v__).as_bytes()?).ok()?)) } }
impl sdk__::wipe::Wipe for Key { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.0);} }
impl sdk__::typed::Typed for Key { fn schema() -> &'static sdk__::schema::Node { &S__Key } }
pub static S__Key: sdk__::schema::Node = sdk__::schema::Node::Bytes(sdk__::schema::Size { min: 32, max: 32 });
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct KeyTitle(pub sdk__::typed::BoundedText<1, 64>);
impl sdk__::typed::Encode for KeyTitle { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_text(s__, (&self.0).as_str()); } }
impl sdk__::typed::FromValid for KeyTitle { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self(<sdk__::typed::BoundedText<1, 64>>::new((v__).as_str()?).ok()?)) } }
impl sdk__::wipe::Wipe for KeyTitle { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.0);} }
impl sdk__::typed::Typed for KeyTitle { fn schema() -> &'static sdk__::schema::Node { &S__KeyTitle } }
pub static S__KeyTitle: sdk__::schema::Node = sdk__::schema::Node::Text(sdk__::schema::Size { min: 1, max: 64 });
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum KeyType {
    Zk,
    Ed25519,
}
impl sdk__::typed::Encode for KeyType { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { match self { Self::Zk => { sdk__::cbor::write_text(s__, "zk"); } Self::Ed25519 => { sdk__::cbor::write_text(s__, "ed25519"); } } } }
impl sdk__::typed::FromValid for KeyType { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { match sdk__::schema::select_arm(&S__KeyType, v__)? { 0 => ::core::option::Option::Some(Self::Zk), 1 => ::core::option::Option::Some(Self::Ed25519), _ => ::core::option::Option::None } } }
impl sdk__::wipe::Wipe for KeyType { fn wipe(&mut self) { match self { Self::Zk => {} Self::Ed25519 => {} }} }
impl sdk__::typed::Typed for KeyType { fn schema() -> &'static sdk__::schema::Node { &S__KeyType } }
pub static S__KeyType: sdk__::schema::Node = sdk__::schema::Node::Choice(&I__322, &P__326);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct KnownAddressesRequest {
}
impl sdk__::typed::Encode for KnownAddressesRequest { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 0usize);  } }
impl sdk__::typed::FromValid for KnownAddressesRequest { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { }) } }
impl sdk__::wipe::Wipe for KnownAddressesRequest { fn wipe(&mut self) { } }
impl sdk__::typed::Typed for KnownAddressesRequest { fn schema() -> &'static sdk__::schema::Node { &S__KnownAddressesRequest } }
pub static S__KnownAddressesRequest: sdk__::schema::Node = sdk__::schema::Node::Map(&F__327);
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum KnownAddressesResponse {
    Ok(KnownAddressesResponse_Ok),
    Unavailable(KnownAddressesResponse_Unavailable),
}
impl sdk__::typed::Encode for KnownAddressesResponse { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { match self { Self::Ok(x1__) => { sdk__::typed::Encode::encode(x1__, s__); } Self::Unavailable(x1__) => { sdk__::typed::Encode::encode(x1__, s__); } } } }
impl sdk__::typed::FromValid for KnownAddressesResponse { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { match sdk__::schema::select_arm(&S__KnownAddressesResponse, v__)? { 0 => ::core::option::Option::Some(Self::Ok(<KnownAddressesResponse_Ok as sdk__::typed::FromValid>::from_valid(v__)?)), 1 => ::core::option::Option::Some(Self::Unavailable(<KnownAddressesResponse_Unavailable as sdk__::typed::FromValid>::from_valid(v__)?)), _ => ::core::option::Option::None } } }
impl sdk__::wipe::Wipe for KnownAddressesResponse { fn wipe(&mut self) { match self { Self::Ok(x1__) => { sdk__::wipe::Wipe::wipe(x1__); } Self::Unavailable(x1__) => { sdk__::wipe::Wipe::wipe(x1__); } }} }
impl sdk__::typed::Typed for KnownAddressesResponse { fn schema() -> &'static sdk__::schema::Node { &S__KnownAddressesResponse } }
pub static S__KnownAddressesResponse: sdk__::schema::Node = sdk__::schema::Node::Choice(&I__328, &P__332);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct KnownAddressesResponse_Ok {
    pub addresses: ::std::vec::Vec<Key>,
}
impl sdk__::typed::Encode for KnownAddressesResponse_Ok { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 2usize); sdk__::cbor::write_text(s__, "status"); sdk__::cbor::write_text(s__, "ok"); sdk__::cbor::write_text(s__, "addresses"); { let l1__ = &self.addresses; sdk__::cbor::write_array_head(s__, l1__.len()); for x1__ in l1__.iter() { sdk__::typed::Encode::encode(x1__, s__); } }  } }
impl sdk__::typed::FromValid for KnownAddressesResponse_Ok { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { addresses: { let xs1__ = (v__.get("addresses")?).as_array()?; let mut o1__: ::std::vec::Vec<Key> = ::std::vec::Vec::with_capacity(xs1__.len()); for x1__ in xs1__ { o1__.push(<Key as sdk__::typed::FromValid>::from_valid(x1__)?); } o1__ }, }) } }
impl sdk__::wipe::Wipe for KnownAddressesResponse_Ok { fn wipe(&mut self) { { let l1__ = &mut self.addresses; for x1__ in l1__.iter_mut() { sdk__::wipe::Wipe::wipe(x1__); } sdk__::typed::wipe_storage(l1__); } } }
impl sdk__::typed::Typed for KnownAddressesResponse_Ok { fn schema() -> &'static sdk__::schema::Node { &S__KnownAddressesResponse_Ok } }
static S__KnownAddressesResponse_Ok: sdk__::schema::Node = sdk__::schema::Node::Map(&F__335);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct KnownAddressesResponse_Unavailable {
    pub code: Code,
    pub reason: Reason,
}
impl sdk__::typed::Encode for KnownAddressesResponse_Unavailable { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 3usize); sdk__::cbor::write_text(s__, "code"); sdk__::typed::Encode::encode(&self.code, s__); sdk__::cbor::write_text(s__, "reason"); sdk__::typed::Encode::encode(&self.reason, s__); sdk__::cbor::write_text(s__, "status"); sdk__::cbor::write_text(s__, "unavailable");  } }
impl sdk__::typed::FromValid for KnownAddressesResponse_Unavailable { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { code: <Code as sdk__::typed::FromValid>::from_valid(v__.get("code")?)?, reason: <Reason as sdk__::typed::FromValid>::from_valid(v__.get("reason")?)?, }) } }
impl sdk__::wipe::Wipe for KnownAddressesResponse_Unavailable { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.code); sdk__::wipe::Wipe::wipe(&mut self.reason); } }
impl sdk__::typed::Typed for KnownAddressesResponse_Unavailable { fn schema() -> &'static sdk__::schema::Node { &S__KnownAddressesResponse_Unavailable } }
static S__KnownAddressesResponse_Unavailable: sdk__::schema::Node = sdk__::schema::Node::Map(&F__337);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LeaderAgedNote {
    pub id: NoteId,
    pub public_key: Key,
    pub value: u64,
}
impl sdk__::typed::Encode for LeaderAgedNote { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 3usize); sdk__::cbor::write_text(s__, "id"); sdk__::typed::Encode::encode(&self.id, s__); sdk__::cbor::write_text(s__, "value"); sdk__::cbor::write_uint(s__, *(&self.value)); sdk__::cbor::write_text(s__, "public_key"); sdk__::typed::Encode::encode(&self.public_key, s__);  } }
impl sdk__::typed::FromValid for LeaderAgedNote { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { id: <NoteId as sdk__::typed::FromValid>::from_valid(v__.get("id")?)?, public_key: <Key as sdk__::typed::FromValid>::from_valid(v__.get("public_key")?)?, value: (v__.get("value")?).as_u64()?, }) } }
impl sdk__::wipe::Wipe for LeaderAgedNote { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.id); sdk__::wipe::Wipe::wipe(&mut self.public_key); sdk__::wipe::Wipe::wipe(&mut self.value); } }
impl sdk__::typed::Typed for LeaderAgedNote { fn schema() -> &'static sdk__::schema::Node { &S__LeaderAgedNote } }
pub static S__LeaderAgedNote: sdk__::schema::Node = sdk__::schema::Node::Map(&F__338);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LeaderAgedNotesRequest {
    pub tip: ::core::option::Option<HeaderId>,
}
impl sdk__::typed::Encode for LeaderAgedNotesRequest { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 0usize + usize::from(self.tip.is_some())); if let ::core::option::Option::Some(x1__) = &self.tip { sdk__::cbor::write_text(s__, "tip"); sdk__::typed::Encode::encode(x1__, s__); }  } }
impl sdk__::typed::FromValid for LeaderAgedNotesRequest { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { tip: match v__.get("tip") { ::core::option::Option::Some(x1__) => ::core::option::Option::Some(<HeaderId as sdk__::typed::FromValid>::from_valid(x1__)?), ::core::option::Option::None => ::core::option::Option::None }, }) } }
impl sdk__::wipe::Wipe for LeaderAgedNotesRequest { fn wipe(&mut self) { if let ::core::option::Option::Some(x1__) = &mut self.tip { sdk__::wipe::Wipe::wipe(x1__); } self.tip = ::core::option::Option::None; } }
impl sdk__::typed::Typed for LeaderAgedNotesRequest { fn schema() -> &'static sdk__::schema::Node { &S__LeaderAgedNotesRequest } }
pub static S__LeaderAgedNotesRequest: sdk__::schema::Node = sdk__::schema::Node::Map(&F__339);
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum LeaderAgedNotesResponse {
    Unavailable(LeaderAgedNotesResponse_Unavailable),
    Ok(LeaderAgedNotesResponse_Ok),
}
impl sdk__::typed::Encode for LeaderAgedNotesResponse { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { match self { Self::Unavailable(x1__) => { sdk__::typed::Encode::encode(x1__, s__); } Self::Ok(x1__) => { sdk__::typed::Encode::encode(x1__, s__); } } } }
impl sdk__::typed::FromValid for LeaderAgedNotesResponse { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { match sdk__::schema::select_arm(&S__LeaderAgedNotesResponse, v__)? { 0 => ::core::option::Option::Some(Self::Unavailable(<LeaderAgedNotesResponse_Unavailable as sdk__::typed::FromValid>::from_valid(v__)?)), 1 => ::core::option::Option::Some(Self::Ok(<LeaderAgedNotesResponse_Ok as sdk__::typed::FromValid>::from_valid(v__)?)), _ => ::core::option::Option::None } } }
impl sdk__::wipe::Wipe for LeaderAgedNotesResponse { fn wipe(&mut self) { match self { Self::Unavailable(x1__) => { sdk__::wipe::Wipe::wipe(x1__); } Self::Ok(x1__) => { sdk__::wipe::Wipe::wipe(x1__); } }} }
impl sdk__::typed::Typed for LeaderAgedNotesResponse { fn schema() -> &'static sdk__::schema::Node { &S__LeaderAgedNotesResponse } }
pub static S__LeaderAgedNotesResponse: sdk__::schema::Node = sdk__::schema::Node::Choice(&I__340, &P__344);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LeaderAgedNotesResponse_Unavailable {
    pub code: Code,
    pub reason: Reason,
}
impl sdk__::typed::Encode for LeaderAgedNotesResponse_Unavailable { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 3usize); sdk__::cbor::write_text(s__, "code"); sdk__::typed::Encode::encode(&self.code, s__); sdk__::cbor::write_text(s__, "reason"); sdk__::typed::Encode::encode(&self.reason, s__); sdk__::cbor::write_text(s__, "status"); sdk__::cbor::write_text(s__, "unavailable");  } }
impl sdk__::typed::FromValid for LeaderAgedNotesResponse_Unavailable { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { code: <Code as sdk__::typed::FromValid>::from_valid(v__.get("code")?)?, reason: <Reason as sdk__::typed::FromValid>::from_valid(v__.get("reason")?)?, }) } }
impl sdk__::wipe::Wipe for LeaderAgedNotesResponse_Unavailable { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.code); sdk__::wipe::Wipe::wipe(&mut self.reason); } }
impl sdk__::typed::Typed for LeaderAgedNotesResponse_Unavailable { fn schema() -> &'static sdk__::schema::Node { &S__LeaderAgedNotesResponse_Unavailable } }
static S__LeaderAgedNotesResponse_Unavailable: sdk__::schema::Node = sdk__::schema::Node::Map(&F__346);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LeaderAgedNotesResponse_Ok {
    pub notes: ::std::vec::Vec<LeaderAgedNote>,
    pub tip: HeaderId,
    pub total_value: u64,
}
impl sdk__::typed::Encode for LeaderAgedNotesResponse_Ok { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 4usize); sdk__::cbor::write_text(s__, "tip"); sdk__::typed::Encode::encode(&self.tip, s__); sdk__::cbor::write_text(s__, "notes"); { let l1__ = &self.notes; sdk__::cbor::write_array_head(s__, l1__.len()); for x1__ in l1__.iter() { sdk__::typed::Encode::encode(x1__, s__); } } sdk__::cbor::write_text(s__, "status"); sdk__::cbor::write_text(s__, "ok"); sdk__::cbor::write_text(s__, "total_value"); sdk__::cbor::write_uint(s__, *(&self.total_value));  } }
impl sdk__::typed::FromValid for LeaderAgedNotesResponse_Ok { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { notes: { let xs1__ = (v__.get("notes")?).as_array()?; let mut o1__: ::std::vec::Vec<LeaderAgedNote> = ::std::vec::Vec::with_capacity(xs1__.len()); for x1__ in xs1__ { o1__.push(<LeaderAgedNote as sdk__::typed::FromValid>::from_valid(x1__)?); } o1__ }, tip: <HeaderId as sdk__::typed::FromValid>::from_valid(v__.get("tip")?)?, total_value: (v__.get("total_value")?).as_u64()?, }) } }
impl sdk__::wipe::Wipe for LeaderAgedNotesResponse_Ok { fn wipe(&mut self) { { let l1__ = &mut self.notes; for x1__ in l1__.iter_mut() { sdk__::wipe::Wipe::wipe(x1__); } sdk__::typed::wipe_storage(l1__); } sdk__::wipe::Wipe::wipe(&mut self.tip); sdk__::wipe::Wipe::wipe(&mut self.total_value); } }
impl sdk__::typed::Typed for LeaderAgedNotesResponse_Ok { fn schema() -> &'static sdk__::schema::Node { &S__LeaderAgedNotesResponse_Ok } }
static S__LeaderAgedNotesResponse_Ok: sdk__::schema::Node = sdk__::schema::Node::Map(&F__349);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LeaderClaimOp {
    pub public_key: Key,
    pub rewards_root: Hash,
    pub voucher_nullifier: Hash,
}
impl sdk__::typed::Encode for LeaderClaimOp { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 4usize); sdk__::cbor::write_text(s__, "kind"); sdk__::cbor::write_text(s__, "leader-claim"); sdk__::cbor::write_text(s__, "public_key"); sdk__::typed::Encode::encode(&self.public_key, s__); sdk__::cbor::write_text(s__, "rewards_root"); sdk__::typed::Encode::encode(&self.rewards_root, s__); sdk__::cbor::write_text(s__, "voucher_nullifier"); sdk__::typed::Encode::encode(&self.voucher_nullifier, s__);  } }
impl sdk__::typed::FromValid for LeaderClaimOp { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { public_key: <Key as sdk__::typed::FromValid>::from_valid(v__.get("public_key")?)?, rewards_root: <Hash as sdk__::typed::FromValid>::from_valid(v__.get("rewards_root")?)?, voucher_nullifier: <Hash as sdk__::typed::FromValid>::from_valid(v__.get("voucher_nullifier")?)?, }) } }
impl sdk__::wipe::Wipe for LeaderClaimOp { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.public_key); sdk__::wipe::Wipe::wipe(&mut self.rewards_root); sdk__::wipe::Wipe::wipe(&mut self.voucher_nullifier); } }
impl sdk__::typed::Typed for LeaderClaimOp { fn schema() -> &'static sdk__::schema::Node { &S__LeaderClaimOp } }
pub static S__LeaderClaimOp: sdk__::schema::Node = sdk__::schema::Node::Map(&F__351);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LeaderClaimProof {
    pub proof: [u8; 128],
}
impl sdk__::typed::Encode for LeaderClaimProof { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 2usize); sdk__::cbor::write_text(s__, "kind"); sdk__::cbor::write_text(s__, "leader-claim"); sdk__::cbor::write_text(s__, "proof"); sdk__::cbor::write_bytes(s__, &self.proof);  } }
impl sdk__::typed::FromValid for LeaderClaimProof { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { proof: <[u8; 128]>::try_from((v__.get("proof")?).as_bytes()?).ok()?, }) } }
impl sdk__::wipe::Wipe for LeaderClaimProof { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.proof); } }
impl sdk__::typed::Typed for LeaderClaimProof { fn schema() -> &'static sdk__::schema::Node { &S__LeaderClaimProof } }
pub static S__LeaderClaimProof: sdk__::schema::Node = sdk__::schema::Node::Map(&F__354);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LeaderClaimRequest {
    pub request_id: RequestId,
}
impl sdk__::typed::Encode for LeaderClaimRequest { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 1usize); sdk__::cbor::write_text(s__, "request_id"); sdk__::typed::Encode::encode(&self.request_id, s__);  } }
impl sdk__::typed::FromValid for LeaderClaimRequest { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { request_id: <RequestId as sdk__::typed::FromValid>::from_valid(v__.get("request_id")?)?, }) } }
impl sdk__::wipe::Wipe for LeaderClaimRequest { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.request_id); } }
impl sdk__::typed::Typed for LeaderClaimRequest { fn schema() -> &'static sdk__::schema::Node { &S__LeaderClaimRequest } }
pub static S__LeaderClaimRequest: sdk__::schema::Node = sdk__::schema::Node::Map(&F__355);
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum LeaderClaimResponse {
    Submitted(LeaderClaimResponse_Submitted),
    Unavailable(LeaderClaimResponse_Unavailable),
}
impl sdk__::typed::Encode for LeaderClaimResponse { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { match self { Self::Submitted(x1__) => { sdk__::typed::Encode::encode(x1__, s__); } Self::Unavailable(x1__) => { sdk__::typed::Encode::encode(x1__, s__); } } } }
impl sdk__::typed::FromValid for LeaderClaimResponse { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { match sdk__::schema::select_arm(&S__LeaderClaimResponse, v__)? { 0 => ::core::option::Option::Some(Self::Submitted(<LeaderClaimResponse_Submitted as sdk__::typed::FromValid>::from_valid(v__)?)), 1 => ::core::option::Option::Some(Self::Unavailable(<LeaderClaimResponse_Unavailable as sdk__::typed::FromValid>::from_valid(v__)?)), _ => ::core::option::Option::None } } }
impl sdk__::wipe::Wipe for LeaderClaimResponse { fn wipe(&mut self) { match self { Self::Submitted(x1__) => { sdk__::wipe::Wipe::wipe(x1__); } Self::Unavailable(x1__) => { sdk__::wipe::Wipe::wipe(x1__); } }} }
impl sdk__::typed::Typed for LeaderClaimResponse { fn schema() -> &'static sdk__::schema::Node { &S__LeaderClaimResponse } }
pub static S__LeaderClaimResponse: sdk__::schema::Node = sdk__::schema::Node::Choice(&I__356, &P__360);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LeaderClaimResponse_Submitted {
    pub tx_hash: Hash,
}
impl sdk__::typed::Encode for LeaderClaimResponse_Submitted { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 2usize); sdk__::cbor::write_text(s__, "status"); sdk__::cbor::write_text(s__, "submitted"); sdk__::cbor::write_text(s__, "tx_hash"); sdk__::typed::Encode::encode(&self.tx_hash, s__);  } }
impl sdk__::typed::FromValid for LeaderClaimResponse_Submitted { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { tx_hash: <Hash as sdk__::typed::FromValid>::from_valid(v__.get("tx_hash")?)?, }) } }
impl sdk__::wipe::Wipe for LeaderClaimResponse_Submitted { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.tx_hash); } }
impl sdk__::typed::Typed for LeaderClaimResponse_Submitted { fn schema() -> &'static sdk__::schema::Node { &S__LeaderClaimResponse_Submitted } }
static S__LeaderClaimResponse_Submitted: sdk__::schema::Node = sdk__::schema::Node::Map(&F__362);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LeaderClaimResponse_Unavailable {
    pub code: Code,
    pub reason: Reason,
}
impl sdk__::typed::Encode for LeaderClaimResponse_Unavailable { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 3usize); sdk__::cbor::write_text(s__, "code"); sdk__::typed::Encode::encode(&self.code, s__); sdk__::cbor::write_text(s__, "reason"); sdk__::typed::Encode::encode(&self.reason, s__); sdk__::cbor::write_text(s__, "status"); sdk__::cbor::write_text(s__, "unavailable");  } }
impl sdk__::typed::FromValid for LeaderClaimResponse_Unavailable { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { code: <Code as sdk__::typed::FromValid>::from_valid(v__.get("code")?)?, reason: <Reason as sdk__::typed::FromValid>::from_valid(v__.get("reason")?)?, }) } }
impl sdk__::wipe::Wipe for LeaderClaimResponse_Unavailable { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.code); sdk__::wipe::Wipe::wipe(&mut self.reason); } }
impl sdk__::typed::Typed for LeaderClaimResponse_Unavailable { fn schema() -> &'static sdk__::schema::Node { &S__LeaderClaimResponse_Unavailable } }
static S__LeaderClaimResponse_Unavailable: sdk__::schema::Node = sdk__::schema::Node::Map(&F__364);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LeaderProof {
    pub entropy_contribution: Hash,
    pub leader_key: Key,
    pub proof: [u8; 128],
    pub voucher_cm: Hash,
}
impl sdk__::typed::Encode for LeaderProof { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 4usize); sdk__::cbor::write_text(s__, "proof"); sdk__::cbor::write_bytes(s__, &self.proof); sdk__::cbor::write_text(s__, "leader_key"); sdk__::typed::Encode::encode(&self.leader_key, s__); sdk__::cbor::write_text(s__, "voucher_cm"); sdk__::typed::Encode::encode(&self.voucher_cm, s__); sdk__::cbor::write_text(s__, "entropy_contribution"); sdk__::typed::Encode::encode(&self.entropy_contribution, s__);  } }
impl sdk__::typed::FromValid for LeaderProof { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { entropy_contribution: <Hash as sdk__::typed::FromValid>::from_valid(v__.get("entropy_contribution")?)?, leader_key: <Key as sdk__::typed::FromValid>::from_valid(v__.get("leader_key")?)?, proof: <[u8; 128]>::try_from((v__.get("proof")?).as_bytes()?).ok()?, voucher_cm: <Hash as sdk__::typed::FromValid>::from_valid(v__.get("voucher_cm")?)?, }) } }
impl sdk__::wipe::Wipe for LeaderProof { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.entropy_contribution); sdk__::wipe::Wipe::wipe(&mut self.leader_key); sdk__::wipe::Wipe::wipe(&mut self.proof); sdk__::wipe::Wipe::wipe(&mut self.voucher_cm); } }
impl sdk__::typed::Typed for LeaderProof { fn schema() -> &'static sdk__::schema::Node { &S__LeaderProof } }
pub static S__LeaderProof: sdk__::schema::Node = sdk__::schema::Node::Map(&F__366);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LeaderRewardClaimed {
    pub op_id: Hash,
    pub tx_hash: Hash,
    pub utxo: Utxo,
    pub voucher_nullifier: Hash,
}
impl sdk__::typed::Encode for LeaderRewardClaimed { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 5usize); sdk__::cbor::write_text(s__, "kind"); sdk__::cbor::write_text(s__, "leader-reward-claimed"); sdk__::cbor::write_text(s__, "utxo"); sdk__::typed::Encode::encode(&self.utxo, s__); sdk__::cbor::write_text(s__, "op_id"); sdk__::typed::Encode::encode(&self.op_id, s__); sdk__::cbor::write_text(s__, "tx_hash"); sdk__::typed::Encode::encode(&self.tx_hash, s__); sdk__::cbor::write_text(s__, "voucher_nullifier"); sdk__::typed::Encode::encode(&self.voucher_nullifier, s__);  } }
impl sdk__::typed::FromValid for LeaderRewardClaimed { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { op_id: <Hash as sdk__::typed::FromValid>::from_valid(v__.get("op_id")?)?, tx_hash: <Hash as sdk__::typed::FromValid>::from_valid(v__.get("tx_hash")?)?, utxo: <Utxo as sdk__::typed::FromValid>::from_valid(v__.get("utxo")?)?, voucher_nullifier: <Hash as sdk__::typed::FromValid>::from_valid(v__.get("voucher_nullifier")?)?, }) } }
impl sdk__::wipe::Wipe for LeaderRewardClaimed { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.op_id); sdk__::wipe::Wipe::wipe(&mut self.tx_hash); sdk__::wipe::Wipe::wipe(&mut self.utxo); sdk__::wipe::Wipe::wipe(&mut self.voucher_nullifier); } }
impl sdk__::typed::Typed for LeaderRewardClaimed { fn schema() -> &'static sdk__::schema::Node { &S__LeaderRewardClaimed } }
pub static S__LeaderRewardClaimed: sdk__::schema::Node = sdk__::schema::Node::Map(&F__368);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LibEvent {
    pub header_id: HeaderId,
    pub height: u64,
}
impl sdk__::typed::Encode for LibEvent { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 2usize); sdk__::cbor::write_text(s__, "height"); sdk__::cbor::write_uint(s__, *(&self.height)); sdk__::cbor::write_text(s__, "header_id"); sdk__::typed::Encode::encode(&self.header_id, s__);  } }
impl sdk__::typed::FromValid for LibEvent { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { header_id: <HeaderId as sdk__::typed::FromValid>::from_valid(v__.get("header_id")?)?, height: (v__.get("height")?).as_u64()?, }) } }
impl sdk__::wipe::Wipe for LibEvent { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.header_id); sdk__::wipe::Wipe::wipe(&mut self.height); } }
impl sdk__::typed::Typed for LibEvent { fn schema() -> &'static sdk__::schema::Node { &S__LibEvent } }
impl sdk__::provider::Event for LibEvent { const EVENT_ID: &'static ::core::ffi::CStr = c"blockchain.lib_event"; }
pub static S__LibEvent: sdk__::schema::Node = sdk__::schema::Node::Map(&F__369);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NetworkInfoRequest {
}
impl sdk__::typed::Encode for NetworkInfoRequest { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 0usize);  } }
impl sdk__::typed::FromValid for NetworkInfoRequest { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { }) } }
impl sdk__::wipe::Wipe for NetworkInfoRequest { fn wipe(&mut self) { } }
impl sdk__::typed::Typed for NetworkInfoRequest { fn schema() -> &'static sdk__::schema::Node { &S__NetworkInfoRequest } }
pub static S__NetworkInfoRequest: sdk__::schema::Node = sdk__::schema::Node::Map(&F__370);
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum NetworkInfoResponse {
    Unavailable(NetworkInfoResponse_Unavailable),
    Ok(NetworkInfoResponse_Ok),
}
impl sdk__::typed::Encode for NetworkInfoResponse { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { match self { Self::Unavailable(x1__) => { sdk__::typed::Encode::encode(x1__, s__); } Self::Ok(x1__) => { sdk__::typed::Encode::encode(x1__, s__); } } } }
impl sdk__::typed::FromValid for NetworkInfoResponse { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { match sdk__::schema::select_arm(&S__NetworkInfoResponse, v__)? { 0 => ::core::option::Option::Some(Self::Unavailable(<NetworkInfoResponse_Unavailable as sdk__::typed::FromValid>::from_valid(v__)?)), 1 => ::core::option::Option::Some(Self::Ok(<NetworkInfoResponse_Ok as sdk__::typed::FromValid>::from_valid(v__)?)), _ => ::core::option::Option::None } } }
impl sdk__::wipe::Wipe for NetworkInfoResponse { fn wipe(&mut self) { match self { Self::Unavailable(x1__) => { sdk__::wipe::Wipe::wipe(x1__); } Self::Ok(x1__) => { sdk__::wipe::Wipe::wipe(x1__); } }} }
impl sdk__::typed::Typed for NetworkInfoResponse { fn schema() -> &'static sdk__::schema::Node { &S__NetworkInfoResponse } }
pub static S__NetworkInfoResponse: sdk__::schema::Node = sdk__::schema::Node::Choice(&I__371, &P__375);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NetworkInfoResponse_Unavailable {
    pub code: Code,
    pub reason: Reason,
}
impl sdk__::typed::Encode for NetworkInfoResponse_Unavailable { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 3usize); sdk__::cbor::write_text(s__, "code"); sdk__::typed::Encode::encode(&self.code, s__); sdk__::cbor::write_text(s__, "reason"); sdk__::typed::Encode::encode(&self.reason, s__); sdk__::cbor::write_text(s__, "status"); sdk__::cbor::write_text(s__, "unavailable");  } }
impl sdk__::typed::FromValid for NetworkInfoResponse_Unavailable { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { code: <Code as sdk__::typed::FromValid>::from_valid(v__.get("code")?)?, reason: <Reason as sdk__::typed::FromValid>::from_valid(v__.get("reason")?)?, }) } }
impl sdk__::wipe::Wipe for NetworkInfoResponse_Unavailable { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.code); sdk__::wipe::Wipe::wipe(&mut self.reason); } }
impl sdk__::typed::Typed for NetworkInfoResponse_Unavailable { fn schema() -> &'static sdk__::schema::Node { &S__NetworkInfoResponse_Unavailable } }
static S__NetworkInfoResponse_Unavailable: sdk__::schema::Node = sdk__::schema::Node::Map(&F__377);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NetworkInfoResponse_Ok {
    pub connections: u32,
    pub discovered_peers: u32,
    pub peers: u32,
    pub pending_connections: u32,
}
impl sdk__::typed::Encode for NetworkInfoResponse_Ok { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 5usize); sdk__::cbor::write_text(s__, "peers"); sdk__::cbor::write_uint(s__, u64::from(*(&self.peers))); sdk__::cbor::write_text(s__, "status"); sdk__::cbor::write_text(s__, "ok"); sdk__::cbor::write_text(s__, "connections"); sdk__::cbor::write_uint(s__, u64::from(*(&self.connections))); sdk__::cbor::write_text(s__, "discovered_peers"); sdk__::cbor::write_uint(s__, u64::from(*(&self.discovered_peers))); sdk__::cbor::write_text(s__, "pending_connections"); sdk__::cbor::write_uint(s__, u64::from(*(&self.pending_connections)));  } }
impl sdk__::typed::FromValid for NetworkInfoResponse_Ok { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { connections: <u32>::try_from((v__.get("connections")?).as_u64()?).ok()?, discovered_peers: <u32>::try_from((v__.get("discovered_peers")?).as_u64()?).ok()?, peers: <u32>::try_from((v__.get("peers")?).as_u64()?).ok()?, pending_connections: <u32>::try_from((v__.get("pending_connections")?).as_u64()?).ok()?, }) } }
impl sdk__::wipe::Wipe for NetworkInfoResponse_Ok { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.connections); sdk__::wipe::Wipe::wipe(&mut self.discovered_peers); sdk__::wipe::Wipe::wipe(&mut self.peers); sdk__::wipe::Wipe::wipe(&mut self.pending_connections); } }
impl sdk__::typed::Typed for NetworkInfoResponse_Ok { fn schema() -> &'static sdk__::schema::Node { &S__NetworkInfoResponse_Ok } }
static S__NetworkInfoResponse_Ok: sdk__::schema::Node = sdk__::schema::Node::Map(&F__379);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NewBlockEvent {
    pub header_id: HeaderId,
    pub parent_id: HeaderId,
    pub slot: u64,
    pub transactions: ::std::vec::Vec<Hash>,
}
impl sdk__::typed::Encode for NewBlockEvent { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 4usize); sdk__::cbor::write_text(s__, "slot"); sdk__::cbor::write_uint(s__, *(&self.slot)); sdk__::cbor::write_text(s__, "header_id"); sdk__::typed::Encode::encode(&self.header_id, s__); sdk__::cbor::write_text(s__, "parent_id"); sdk__::typed::Encode::encode(&self.parent_id, s__); sdk__::cbor::write_text(s__, "transactions"); { let l1__ = &self.transactions; sdk__::cbor::write_array_head(s__, l1__.len()); for x1__ in l1__.iter() { sdk__::typed::Encode::encode(x1__, s__); } }  } }
impl sdk__::typed::FromValid for NewBlockEvent { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { header_id: <HeaderId as sdk__::typed::FromValid>::from_valid(v__.get("header_id")?)?, parent_id: <HeaderId as sdk__::typed::FromValid>::from_valid(v__.get("parent_id")?)?, slot: (v__.get("slot")?).as_u64()?, transactions: { let xs1__ = (v__.get("transactions")?).as_array()?; let mut o1__: ::std::vec::Vec<Hash> = ::std::vec::Vec::with_capacity(xs1__.len()); for x1__ in xs1__ { o1__.push(<Hash as sdk__::typed::FromValid>::from_valid(x1__)?); } o1__ }, }) } }
impl sdk__::wipe::Wipe for NewBlockEvent { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.header_id); sdk__::wipe::Wipe::wipe(&mut self.parent_id); sdk__::wipe::Wipe::wipe(&mut self.slot); { let l1__ = &mut self.transactions; for x1__ in l1__.iter_mut() { sdk__::wipe::Wipe::wipe(x1__); } sdk__::typed::wipe_storage(l1__); } } }
impl sdk__::typed::Typed for NewBlockEvent { fn schema() -> &'static sdk__::schema::Node { &S__NewBlockEvent } }
impl sdk__::provider::Event for NewBlockEvent { const EVENT_ID: &'static ::core::ffi::CStr = c"blockchain.new_block_event"; }
pub static S__NewBlockEvent: sdk__::schema::Node = sdk__::schema::Node::Map(&F__381);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NoProof {
}
impl sdk__::typed::Encode for NoProof { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 1usize); sdk__::cbor::write_text(s__, "kind"); sdk__::cbor::write_text(s__, "none");  } }
impl sdk__::typed::FromValid for NoProof { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { }) } }
impl sdk__::wipe::Wipe for NoProof { fn wipe(&mut self) { } }
impl sdk__::typed::Typed for NoProof { fn schema() -> &'static sdk__::schema::Node { &S__NoProof } }
pub static S__NoProof: sdk__::schema::Node = sdk__::schema::Node::Map(&F__383);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NodeInfoRequest {
}
impl sdk__::typed::Encode for NodeInfoRequest { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 0usize);  } }
impl sdk__::typed::FromValid for NodeInfoRequest { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { }) } }
impl sdk__::wipe::Wipe for NodeInfoRequest { fn wipe(&mut self) { } }
impl sdk__::typed::Typed for NodeInfoRequest { fn schema() -> &'static sdk__::schema::Node { &S__NodeInfoRequest } }
pub static S__NodeInfoRequest: sdk__::schema::Node = sdk__::schema::Node::Map(&F__384);
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum NodeInfoResponse {
    Unavailable(NodeInfoResponse_Unavailable),
    Ok(NodeInfoResponse_Ok),
}
impl sdk__::typed::Encode for NodeInfoResponse { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { match self { Self::Unavailable(x1__) => { sdk__::typed::Encode::encode(x1__, s__); } Self::Ok(x1__) => { sdk__::typed::Encode::encode(x1__, s__); } } } }
impl sdk__::typed::FromValid for NodeInfoResponse { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { match sdk__::schema::select_arm(&S__NodeInfoResponse, v__)? { 0 => ::core::option::Option::Some(Self::Unavailable(<NodeInfoResponse_Unavailable as sdk__::typed::FromValid>::from_valid(v__)?)), 1 => ::core::option::Option::Some(Self::Ok(<NodeInfoResponse_Ok as sdk__::typed::FromValid>::from_valid(v__)?)), _ => ::core::option::Option::None } } }
impl sdk__::wipe::Wipe for NodeInfoResponse { fn wipe(&mut self) { match self { Self::Unavailable(x1__) => { sdk__::wipe::Wipe::wipe(x1__); } Self::Ok(x1__) => { sdk__::wipe::Wipe::wipe(x1__); } }} }
impl sdk__::typed::Typed for NodeInfoResponse { fn schema() -> &'static sdk__::schema::Node { &S__NodeInfoResponse } }
pub static S__NodeInfoResponse: sdk__::schema::Node = sdk__::schema::Node::Choice(&I__385, &P__389);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NodeInfoResponse_Unavailable {
    pub code: Code,
    pub reason: Reason,
}
impl sdk__::typed::Encode for NodeInfoResponse_Unavailable { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 3usize); sdk__::cbor::write_text(s__, "code"); sdk__::typed::Encode::encode(&self.code, s__); sdk__::cbor::write_text(s__, "reason"); sdk__::typed::Encode::encode(&self.reason, s__); sdk__::cbor::write_text(s__, "status"); sdk__::cbor::write_text(s__, "unavailable");  } }
impl sdk__::typed::FromValid for NodeInfoResponse_Unavailable { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { code: <Code as sdk__::typed::FromValid>::from_valid(v__.get("code")?)?, reason: <Reason as sdk__::typed::FromValid>::from_valid(v__.get("reason")?)?, }) } }
impl sdk__::wipe::Wipe for NodeInfoResponse_Unavailable { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.code); sdk__::wipe::Wipe::wipe(&mut self.reason); } }
impl sdk__::typed::Typed for NodeInfoResponse_Unavailable { fn schema() -> &'static sdk__::schema::Node { &S__NodeInfoResponse_Unavailable } }
static S__NodeInfoResponse_Unavailable: sdk__::schema::Node = sdk__::schema::Node::Map(&F__391);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NodeInfoResponse_Ok {
    pub chain_id: sdk__::typed::BoundedText<1, 256>,
    pub commit: sdk__::typed::BoundedText<0, 64>,
    pub peer_id: sdk__::typed::BoundedText<1, 128>,
    pub version: sdk__::typed::BoundedText<1, 64>,
}
impl sdk__::typed::Encode for NodeInfoResponse_Ok { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 5usize); sdk__::cbor::write_text(s__, "commit"); sdk__::cbor::write_text(s__, (&self.commit).as_str()); sdk__::cbor::write_text(s__, "status"); sdk__::cbor::write_text(s__, "ok"); sdk__::cbor::write_text(s__, "peer_id"); sdk__::cbor::write_text(s__, (&self.peer_id).as_str()); sdk__::cbor::write_text(s__, "version"); sdk__::cbor::write_text(s__, (&self.version).as_str()); sdk__::cbor::write_text(s__, "chain_id"); sdk__::cbor::write_text(s__, (&self.chain_id).as_str());  } }
impl sdk__::typed::FromValid for NodeInfoResponse_Ok { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { chain_id: <sdk__::typed::BoundedText<1, 256>>::new((v__.get("chain_id")?).as_str()?).ok()?, commit: <sdk__::typed::BoundedText<0, 64>>::new((v__.get("commit")?).as_str()?).ok()?, peer_id: <sdk__::typed::BoundedText<1, 128>>::new((v__.get("peer_id")?).as_str()?).ok()?, version: <sdk__::typed::BoundedText<1, 64>>::new((v__.get("version")?).as_str()?).ok()?, }) } }
impl sdk__::wipe::Wipe for NodeInfoResponse_Ok { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.chain_id); sdk__::wipe::Wipe::wipe(&mut self.commit); sdk__::wipe::Wipe::wipe(&mut self.peer_id); sdk__::wipe::Wipe::wipe(&mut self.version); } }
impl sdk__::typed::Typed for NodeInfoResponse_Ok { fn schema() -> &'static sdk__::schema::Node { &S__NodeInfoResponse_Ok } }
static S__NodeInfoResponse_Ok: sdk__::schema::Node = sdk__::schema::Node::Map(&F__397);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Note {
    pub public_key: Key,
    pub value: u64,
}
impl sdk__::typed::Encode for Note { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 2usize); sdk__::cbor::write_text(s__, "value"); sdk__::cbor::write_uint(s__, *(&self.value)); sdk__::cbor::write_text(s__, "public_key"); sdk__::typed::Encode::encode(&self.public_key, s__);  } }
impl sdk__::typed::FromValid for Note { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { public_key: <Key as sdk__::typed::FromValid>::from_valid(v__.get("public_key")?)?, value: (v__.get("value")?).as_u64()?, }) } }
impl sdk__::wipe::Wipe for Note { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.public_key); sdk__::wipe::Wipe::wipe(&mut self.value); } }
impl sdk__::typed::Typed for Note { fn schema() -> &'static sdk__::schema::Node { &S__Note } }
pub static S__Note: sdk__::schema::Node = sdk__::schema::Node::Map(&F__398);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NoteId(pub [u8; 32]);
impl sdk__::typed::Encode for NoteId { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_bytes(s__, &self.0); } }
impl sdk__::typed::FromValid for NoteId { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self(<[u8; 32]>::try_from((v__).as_bytes()?).ok()?)) } }
impl sdk__::wipe::Wipe for NoteId { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.0);} }
impl sdk__::typed::Typed for NoteId { fn schema() -> &'static sdk__::schema::Node { &S__NoteId } }
pub static S__NoteId: sdk__::schema::Node = sdk__::schema::Node::Bytes(sdk__::schema::Size { min: 32, max: 32 });
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Op {
    BlockchainTransferOp(TransferOp),
    BlockchainPowClaimOp(PowClaimOp),
    BlockchainSdpActiveOp(SdpActiveOp),
    BlockchainSdpDeclareOp(SdpDeclareOp),
    BlockchainLeaderClaimOp(LeaderClaimOp),
    BlockchainSdpWithdrawOp(SdpWithdrawOp),
    BlockchainChannelConfigOp(ChannelConfigOp),
    BlockchainChannelDepositOp(ChannelDepositOp),
    BlockchainChannelInscribeOp(ChannelInscribeOp),
    BlockchainChannelTransferOp(ChannelTransferOp),
    BlockchainChannelWithdrawOp(ChannelWithdrawOp),
}
impl sdk__::typed::Encode for Op { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { match self { Self::BlockchainTransferOp(x1__) => { sdk__::typed::Encode::encode(x1__, s__); } Self::BlockchainPowClaimOp(x1__) => { sdk__::typed::Encode::encode(x1__, s__); } Self::BlockchainSdpActiveOp(x1__) => { sdk__::typed::Encode::encode(x1__, s__); } Self::BlockchainSdpDeclareOp(x1__) => { sdk__::typed::Encode::encode(x1__, s__); } Self::BlockchainLeaderClaimOp(x1__) => { sdk__::typed::Encode::encode(x1__, s__); } Self::BlockchainSdpWithdrawOp(x1__) => { sdk__::typed::Encode::encode(x1__, s__); } Self::BlockchainChannelConfigOp(x1__) => { sdk__::typed::Encode::encode(x1__, s__); } Self::BlockchainChannelDepositOp(x1__) => { sdk__::typed::Encode::encode(x1__, s__); } Self::BlockchainChannelInscribeOp(x1__) => { sdk__::typed::Encode::encode(x1__, s__); } Self::BlockchainChannelTransferOp(x1__) => { sdk__::typed::Encode::encode(x1__, s__); } Self::BlockchainChannelWithdrawOp(x1__) => { sdk__::typed::Encode::encode(x1__, s__); } } } }
impl sdk__::typed::FromValid for Op { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { match sdk__::schema::select_arm(&S__Op, v__)? { 0 => ::core::option::Option::Some(Self::BlockchainTransferOp(<TransferOp as sdk__::typed::FromValid>::from_valid(v__)?)), 1 => ::core::option::Option::Some(Self::BlockchainPowClaimOp(<PowClaimOp as sdk__::typed::FromValid>::from_valid(v__)?)), 2 => ::core::option::Option::Some(Self::BlockchainSdpActiveOp(<SdpActiveOp as sdk__::typed::FromValid>::from_valid(v__)?)), 3 => ::core::option::Option::Some(Self::BlockchainSdpDeclareOp(<SdpDeclareOp as sdk__::typed::FromValid>::from_valid(v__)?)), 4 => ::core::option::Option::Some(Self::BlockchainLeaderClaimOp(<LeaderClaimOp as sdk__::typed::FromValid>::from_valid(v__)?)), 5 => ::core::option::Option::Some(Self::BlockchainSdpWithdrawOp(<SdpWithdrawOp as sdk__::typed::FromValid>::from_valid(v__)?)), 6 => ::core::option::Option::Some(Self::BlockchainChannelConfigOp(<ChannelConfigOp as sdk__::typed::FromValid>::from_valid(v__)?)), 7 => ::core::option::Option::Some(Self::BlockchainChannelDepositOp(<ChannelDepositOp as sdk__::typed::FromValid>::from_valid(v__)?)), 8 => ::core::option::Option::Some(Self::BlockchainChannelInscribeOp(<ChannelInscribeOp as sdk__::typed::FromValid>::from_valid(v__)?)), 9 => ::core::option::Option::Some(Self::BlockchainChannelTransferOp(<ChannelTransferOp as sdk__::typed::FromValid>::from_valid(v__)?)), 10 => ::core::option::Option::Some(Self::BlockchainChannelWithdrawOp(<ChannelWithdrawOp as sdk__::typed::FromValid>::from_valid(v__)?)), _ => ::core::option::Option::None } } }
impl sdk__::wipe::Wipe for Op { fn wipe(&mut self) { match self { Self::BlockchainTransferOp(x1__) => { sdk__::wipe::Wipe::wipe(x1__); } Self::BlockchainPowClaimOp(x1__) => { sdk__::wipe::Wipe::wipe(x1__); } Self::BlockchainSdpActiveOp(x1__) => { sdk__::wipe::Wipe::wipe(x1__); } Self::BlockchainSdpDeclareOp(x1__) => { sdk__::wipe::Wipe::wipe(x1__); } Self::BlockchainLeaderClaimOp(x1__) => { sdk__::wipe::Wipe::wipe(x1__); } Self::BlockchainSdpWithdrawOp(x1__) => { sdk__::wipe::Wipe::wipe(x1__); } Self::BlockchainChannelConfigOp(x1__) => { sdk__::wipe::Wipe::wipe(x1__); } Self::BlockchainChannelDepositOp(x1__) => { sdk__::wipe::Wipe::wipe(x1__); } Self::BlockchainChannelInscribeOp(x1__) => { sdk__::wipe::Wipe::wipe(x1__); } Self::BlockchainChannelTransferOp(x1__) => { sdk__::wipe::Wipe::wipe(x1__); } Self::BlockchainChannelWithdrawOp(x1__) => { sdk__::wipe::Wipe::wipe(x1__); } }} }
impl sdk__::typed::Typed for Op { fn schema() -> &'static sdk__::schema::Node { &S__Op } }
pub static S__Op: sdk__::schema::Node = sdk__::schema::Node::Choice(&I__399, &P__428);
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum OpProof {
    BlockchainNoProof(NoProof),
    BlockchainZkProof(ZkProof),
    BlockchainEd25519Proof(Ed25519Proof),
    BlockchainLeaderClaimProof(LeaderClaimProof),
    BlockchainZkAndEd25519Proof(ZkAndEd25519Proof),
    BlockchainChannelMultiSigProof(ChannelMultiSigProof),
}
impl sdk__::typed::Encode for OpProof { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { match self { Self::BlockchainNoProof(x1__) => { sdk__::typed::Encode::encode(x1__, s__); } Self::BlockchainZkProof(x1__) => { sdk__::typed::Encode::encode(x1__, s__); } Self::BlockchainEd25519Proof(x1__) => { sdk__::typed::Encode::encode(x1__, s__); } Self::BlockchainLeaderClaimProof(x1__) => { sdk__::typed::Encode::encode(x1__, s__); } Self::BlockchainZkAndEd25519Proof(x1__) => { sdk__::typed::Encode::encode(x1__, s__); } Self::BlockchainChannelMultiSigProof(x1__) => { sdk__::typed::Encode::encode(x1__, s__); } } } }
impl sdk__::typed::FromValid for OpProof { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { match sdk__::schema::select_arm(&S__OpProof, v__)? { 0 => ::core::option::Option::Some(Self::BlockchainNoProof(<NoProof as sdk__::typed::FromValid>::from_valid(v__)?)), 1 => ::core::option::Option::Some(Self::BlockchainZkProof(<ZkProof as sdk__::typed::FromValid>::from_valid(v__)?)), 2 => ::core::option::Option::Some(Self::BlockchainEd25519Proof(<Ed25519Proof as sdk__::typed::FromValid>::from_valid(v__)?)), 3 => ::core::option::Option::Some(Self::BlockchainLeaderClaimProof(<LeaderClaimProof as sdk__::typed::FromValid>::from_valid(v__)?)), 4 => ::core::option::Option::Some(Self::BlockchainZkAndEd25519Proof(<ZkAndEd25519Proof as sdk__::typed::FromValid>::from_valid(v__)?)), 5 => ::core::option::Option::Some(Self::BlockchainChannelMultiSigProof(<ChannelMultiSigProof as sdk__::typed::FromValid>::from_valid(v__)?)), _ => ::core::option::Option::None } } }
impl sdk__::wipe::Wipe for OpProof { fn wipe(&mut self) { match self { Self::BlockchainNoProof(x1__) => { sdk__::wipe::Wipe::wipe(x1__); } Self::BlockchainZkProof(x1__) => { sdk__::wipe::Wipe::wipe(x1__); } Self::BlockchainEd25519Proof(x1__) => { sdk__::wipe::Wipe::wipe(x1__); } Self::BlockchainLeaderClaimProof(x1__) => { sdk__::wipe::Wipe::wipe(x1__); } Self::BlockchainZkAndEd25519Proof(x1__) => { sdk__::wipe::Wipe::wipe(x1__); } Self::BlockchainChannelMultiSigProof(x1__) => { sdk__::wipe::Wipe::wipe(x1__); } }} }
impl sdk__::typed::Typed for OpProof { fn schema() -> &'static sdk__::schema::Node { &S__OpProof } }
pub static S__OpProof: sdk__::schema::Node = sdk__::schema::Node::Choice(&I__429, &P__439);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OpenMetricsRequest {
}
impl sdk__::typed::Encode for OpenMetricsRequest { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 0usize);  } }
impl sdk__::typed::FromValid for OpenMetricsRequest { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { }) } }
impl sdk__::wipe::Wipe for OpenMetricsRequest { fn wipe(&mut self) { } }
impl sdk__::typed::Typed for OpenMetricsRequest { fn schema() -> &'static sdk__::schema::Node { &S__OpenMetricsRequest } }
pub static S__OpenMetricsRequest: sdk__::schema::Node = sdk__::schema::Node::Map(&F__440);
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum OpenMetricsResponse {
    Ok(OpenMetricsResponse_Ok),
    Unavailable(OpenMetricsResponse_Unavailable),
}
impl sdk__::typed::Encode for OpenMetricsResponse { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { match self { Self::Ok(x1__) => { sdk__::typed::Encode::encode(x1__, s__); } Self::Unavailable(x1__) => { sdk__::typed::Encode::encode(x1__, s__); } } } }
impl sdk__::typed::FromValid for OpenMetricsResponse { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { match sdk__::schema::select_arm(&S__OpenMetricsResponse, v__)? { 0 => ::core::option::Option::Some(Self::Ok(<OpenMetricsResponse_Ok as sdk__::typed::FromValid>::from_valid(v__)?)), 1 => ::core::option::Option::Some(Self::Unavailable(<OpenMetricsResponse_Unavailable as sdk__::typed::FromValid>::from_valid(v__)?)), _ => ::core::option::Option::None } } }
impl sdk__::wipe::Wipe for OpenMetricsResponse { fn wipe(&mut self) { match self { Self::Ok(x1__) => { sdk__::wipe::Wipe::wipe(x1__); } Self::Unavailable(x1__) => { sdk__::wipe::Wipe::wipe(x1__); } }} }
impl sdk__::typed::Typed for OpenMetricsResponse { fn schema() -> &'static sdk__::schema::Node { &S__OpenMetricsResponse } }
pub static S__OpenMetricsResponse: sdk__::schema::Node = sdk__::schema::Node::Choice(&I__441, &P__445);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OpenMetricsResponse_Ok {
    pub text: ::std::string::String,
}
impl sdk__::typed::Encode for OpenMetricsResponse_Ok { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 2usize); sdk__::cbor::write_text(s__, "text"); sdk__::cbor::write_text(s__, &self.text); sdk__::cbor::write_text(s__, "status"); sdk__::cbor::write_text(s__, "ok");  } }
impl sdk__::typed::FromValid for OpenMetricsResponse_Ok { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { text: ::std::string::String::from((v__.get("text")?).as_str()?), }) } }
impl sdk__::wipe::Wipe for OpenMetricsResponse_Ok { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.text); } }
impl sdk__::typed::Typed for OpenMetricsResponse_Ok { fn schema() -> &'static sdk__::schema::Node { &S__OpenMetricsResponse_Ok } }
static S__OpenMetricsResponse_Ok: sdk__::schema::Node = sdk__::schema::Node::Map(&F__447);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OpenMetricsResponse_Unavailable {
    pub code: Code,
    pub reason: Reason,
}
impl sdk__::typed::Encode for OpenMetricsResponse_Unavailable { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 3usize); sdk__::cbor::write_text(s__, "code"); sdk__::typed::Encode::encode(&self.code, s__); sdk__::cbor::write_text(s__, "reason"); sdk__::typed::Encode::encode(&self.reason, s__); sdk__::cbor::write_text(s__, "status"); sdk__::cbor::write_text(s__, "unavailable");  } }
impl sdk__::typed::FromValid for OpenMetricsResponse_Unavailable { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { code: <Code as sdk__::typed::FromValid>::from_valid(v__.get("code")?)?, reason: <Reason as sdk__::typed::FromValid>::from_valid(v__.get("reason")?)?, }) } }
impl sdk__::wipe::Wipe for OpenMetricsResponse_Unavailable { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.code); sdk__::wipe::Wipe::wipe(&mut self.reason); } }
impl sdk__::typed::Typed for OpenMetricsResponse_Unavailable { fn schema() -> &'static sdk__::schema::Node { &S__OpenMetricsResponse_Unavailable } }
static S__OpenMetricsResponse_Unavailable: sdk__::schema::Node = sdk__::schema::Node::Map(&F__449);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ParticipationDataRequest {
}
impl sdk__::typed::Encode for ParticipationDataRequest { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 0usize);  } }
impl sdk__::typed::FromValid for ParticipationDataRequest { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { }) } }
impl sdk__::wipe::Wipe for ParticipationDataRequest { fn wipe(&mut self) { } }
impl sdk__::typed::Typed for ParticipationDataRequest { fn schema() -> &'static sdk__::schema::Node { &S__ParticipationDataRequest } }
pub static S__ParticipationDataRequest: sdk__::schema::Node = sdk__::schema::Node::Map(&F__450);
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ParticipationDataResponse {
    Unavailable(ParticipationDataResponse_Unavailable),
    Ok(ParticipationDataResponse_Ok),
}
impl sdk__::typed::Encode for ParticipationDataResponse { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { match self { Self::Unavailable(x1__) => { sdk__::typed::Encode::encode(x1__, s__); } Self::Ok(x1__) => { sdk__::typed::Encode::encode(x1__, s__); } } } }
impl sdk__::typed::FromValid for ParticipationDataResponse { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { match sdk__::schema::select_arm(&S__ParticipationDataResponse, v__)? { 0 => ::core::option::Option::Some(Self::Unavailable(<ParticipationDataResponse_Unavailable as sdk__::typed::FromValid>::from_valid(v__)?)), 1 => ::core::option::Option::Some(Self::Ok(<ParticipationDataResponse_Ok as sdk__::typed::FromValid>::from_valid(v__)?)), _ => ::core::option::Option::None } } }
impl sdk__::wipe::Wipe for ParticipationDataResponse { fn wipe(&mut self) { match self { Self::Unavailable(x1__) => { sdk__::wipe::Wipe::wipe(x1__); } Self::Ok(x1__) => { sdk__::wipe::Wipe::wipe(x1__); } }} }
impl sdk__::typed::Typed for ParticipationDataResponse { fn schema() -> &'static sdk__::schema::Node { &S__ParticipationDataResponse } }
pub static S__ParticipationDataResponse: sdk__::schema::Node = sdk__::schema::Node::Choice(&I__451, &P__455);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ParticipationDataResponse_Unavailable {
    pub code: Code,
    pub reason: Reason,
}
impl sdk__::typed::Encode for ParticipationDataResponse_Unavailable { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 3usize); sdk__::cbor::write_text(s__, "code"); sdk__::typed::Encode::encode(&self.code, s__); sdk__::cbor::write_text(s__, "reason"); sdk__::typed::Encode::encode(&self.reason, s__); sdk__::cbor::write_text(s__, "status"); sdk__::cbor::write_text(s__, "unavailable");  } }
impl sdk__::typed::FromValid for ParticipationDataResponse_Unavailable { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { code: <Code as sdk__::typed::FromValid>::from_valid(v__.get("code")?)?, reason: <Reason as sdk__::typed::FromValid>::from_valid(v__.get("reason")?)?, }) } }
impl sdk__::wipe::Wipe for ParticipationDataResponse_Unavailable { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.code); sdk__::wipe::Wipe::wipe(&mut self.reason); } }
impl sdk__::typed::Typed for ParticipationDataResponse_Unavailable { fn schema() -> &'static sdk__::schema::Node { &S__ParticipationDataResponse_Unavailable } }
static S__ParticipationDataResponse_Unavailable: sdk__::schema::Node = sdk__::schema::Node::Map(&F__457);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ParticipationDataResponse_Ok {
    pub blend: ::core::option::Option<BlendParticipation>,
    pub leader_funding_key: Key,
    pub sdp_funding_key: Key,
    pub stake_key: Key,
}
impl sdk__::typed::Encode for ParticipationDataResponse_Ok { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 4usize + usize::from(self.blend.is_some())); if let ::core::option::Option::Some(x1__) = &self.blend { sdk__::cbor::write_text(s__, "blend"); sdk__::typed::Encode::encode(x1__, s__); } sdk__::cbor::write_text(s__, "status"); sdk__::cbor::write_text(s__, "ok"); sdk__::cbor::write_text(s__, "stake_key"); sdk__::typed::Encode::encode(&self.stake_key, s__); sdk__::cbor::write_text(s__, "sdp_funding_key"); sdk__::typed::Encode::encode(&self.sdp_funding_key, s__); sdk__::cbor::write_text(s__, "leader_funding_key"); sdk__::typed::Encode::encode(&self.leader_funding_key, s__);  } }
impl sdk__::typed::FromValid for ParticipationDataResponse_Ok { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { blend: match v__.get("blend") { ::core::option::Option::Some(x1__) => ::core::option::Option::Some(<BlendParticipation as sdk__::typed::FromValid>::from_valid(x1__)?), ::core::option::Option::None => ::core::option::Option::None }, leader_funding_key: <Key as sdk__::typed::FromValid>::from_valid(v__.get("leader_funding_key")?)?, sdp_funding_key: <Key as sdk__::typed::FromValid>::from_valid(v__.get("sdp_funding_key")?)?, stake_key: <Key as sdk__::typed::FromValid>::from_valid(v__.get("stake_key")?)?, }) } }
impl sdk__::wipe::Wipe for ParticipationDataResponse_Ok { fn wipe(&mut self) { if let ::core::option::Option::Some(x1__) = &mut self.blend { sdk__::wipe::Wipe::wipe(x1__); } self.blend = ::core::option::Option::None; sdk__::wipe::Wipe::wipe(&mut self.leader_funding_key); sdk__::wipe::Wipe::wipe(&mut self.sdp_funding_key); sdk__::wipe::Wipe::wipe(&mut self.stake_key); } }
impl sdk__::typed::Typed for ParticipationDataResponse_Ok { fn schema() -> &'static sdk__::schema::Node { &S__ParticipationDataResponse_Ok } }
static S__ParticipationDataResponse_Ok: sdk__::schema::Node = sdk__::schema::Node::Map(&F__459);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PeerId(pub sdk__::typed::BoundedText<1, 128>);
impl sdk__::typed::Encode for PeerId { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_text(s__, (&self.0).as_str()); } }
impl sdk__::typed::FromValid for PeerId { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self(<sdk__::typed::BoundedText<1, 128>>::new((v__).as_str()?).ok()?)) } }
impl sdk__::wipe::Wipe for PeerId { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.0);} }
impl sdk__::typed::Typed for PeerId { fn schema() -> &'static sdk__::schema::Node { &S__PeerId } }
pub static S__PeerId: sdk__::schema::Node = sdk__::schema::Node::Text(sdk__::schema::Size { min: 1, max: 128 });
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PowAutoClaim {
    pub armed: bool,
    pub targets: ::std::vec::Vec<PowClaimTarget>,
    pub tick: u64,
    pub tick_unit: TickUnit,
}
impl sdk__::typed::Encode for PowAutoClaim { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 4usize); sdk__::cbor::write_text(s__, "tick"); sdk__::cbor::write_uint(s__, *(&self.tick)); sdk__::cbor::write_text(s__, "armed"); sdk__::cbor::write_bool(s__, *(&self.armed)); sdk__::cbor::write_text(s__, "targets"); { let l1__ = &self.targets; sdk__::cbor::write_array_head(s__, l1__.len()); for x1__ in l1__.iter() { sdk__::typed::Encode::encode(x1__, s__); } } sdk__::cbor::write_text(s__, "tick_unit"); sdk__::typed::Encode::encode(&self.tick_unit, s__);  } }
impl sdk__::typed::FromValid for PowAutoClaim { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { armed: (v__.get("armed")?).as_bool()?, targets: { let xs1__ = (v__.get("targets")?).as_array()?; let mut o1__: ::std::vec::Vec<PowClaimTarget> = ::std::vec::Vec::with_capacity(xs1__.len()); for x1__ in xs1__ { o1__.push(<PowClaimTarget as sdk__::typed::FromValid>::from_valid(x1__)?); } o1__ }, tick: (v__.get("tick")?).as_u64()?, tick_unit: <TickUnit as sdk__::typed::FromValid>::from_valid(v__.get("tick_unit")?)?, }) } }
impl sdk__::wipe::Wipe for PowAutoClaim { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.armed); { let l1__ = &mut self.targets; for x1__ in l1__.iter_mut() { sdk__::wipe::Wipe::wipe(x1__); } sdk__::typed::wipe_storage(l1__); } sdk__::wipe::Wipe::wipe(&mut self.tick); sdk__::wipe::Wipe::wipe(&mut self.tick_unit); } }
impl sdk__::typed::Typed for PowAutoClaim { fn schema() -> &'static sdk__::schema::Node { &S__PowAutoClaim } }
pub static S__PowAutoClaim: sdk__::schema::Node = sdk__::schema::Node::Map(&F__461);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PowClaimOp {
    pub block_hash: Hash,
    pub epoch_nonce: Hash,
    pub public_key: Key,
}
impl sdk__::typed::Encode for PowClaimOp { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 4usize); sdk__::cbor::write_text(s__, "kind"); sdk__::cbor::write_text(s__, "pow-claim"); sdk__::cbor::write_text(s__, "block_hash"); sdk__::typed::Encode::encode(&self.block_hash, s__); sdk__::cbor::write_text(s__, "public_key"); sdk__::typed::Encode::encode(&self.public_key, s__); sdk__::cbor::write_text(s__, "epoch_nonce"); sdk__::typed::Encode::encode(&self.epoch_nonce, s__);  } }
impl sdk__::typed::FromValid for PowClaimOp { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { block_hash: <Hash as sdk__::typed::FromValid>::from_valid(v__.get("block_hash")?)?, epoch_nonce: <Hash as sdk__::typed::FromValid>::from_valid(v__.get("epoch_nonce")?)?, public_key: <Key as sdk__::typed::FromValid>::from_valid(v__.get("public_key")?)?, }) } }
impl sdk__::wipe::Wipe for PowClaimOp { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.block_hash); sdk__::wipe::Wipe::wipe(&mut self.epoch_nonce); sdk__::wipe::Wipe::wipe(&mut self.public_key); } }
impl sdk__::typed::Typed for PowClaimOp { fn schema() -> &'static sdk__::schema::Node { &S__PowClaimOp } }
pub static S__PowClaimOp: sdk__::schema::Node = sdk__::schema::Node::Map(&F__463);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PowClaimRequest {
    pub claim_address: ::core::option::Option<Key>,
    pub request_id: RequestId,
}
impl sdk__::typed::Encode for PowClaimRequest { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 1usize + usize::from(self.claim_address.is_some())); sdk__::cbor::write_text(s__, "request_id"); sdk__::typed::Encode::encode(&self.request_id, s__); if let ::core::option::Option::Some(x1__) = &self.claim_address { sdk__::cbor::write_text(s__, "claim_address"); sdk__::typed::Encode::encode(x1__, s__); }  } }
impl sdk__::typed::FromValid for PowClaimRequest { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { claim_address: match v__.get("claim_address") { ::core::option::Option::Some(x1__) => ::core::option::Option::Some(<Key as sdk__::typed::FromValid>::from_valid(x1__)?), ::core::option::Option::None => ::core::option::Option::None }, request_id: <RequestId as sdk__::typed::FromValid>::from_valid(v__.get("request_id")?)?, }) } }
impl sdk__::wipe::Wipe for PowClaimRequest { fn wipe(&mut self) { if let ::core::option::Option::Some(x1__) = &mut self.claim_address { sdk__::wipe::Wipe::wipe(x1__); } self.claim_address = ::core::option::Option::None; sdk__::wipe::Wipe::wipe(&mut self.request_id); } }
impl sdk__::typed::Typed for PowClaimRequest { fn schema() -> &'static sdk__::schema::Node { &S__PowClaimRequest } }
pub static S__PowClaimRequest: sdk__::schema::Node = sdk__::schema::Node::Map(&F__464);
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PowClaimResponse {
    Submitted(PowClaimResponse_Submitted),
    Unavailable(PowClaimResponse_Unavailable),
}
impl sdk__::typed::Encode for PowClaimResponse { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { match self { Self::Submitted(x1__) => { sdk__::typed::Encode::encode(x1__, s__); } Self::Unavailable(x1__) => { sdk__::typed::Encode::encode(x1__, s__); } } } }
impl sdk__::typed::FromValid for PowClaimResponse { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { match sdk__::schema::select_arm(&S__PowClaimResponse, v__)? { 0 => ::core::option::Option::Some(Self::Submitted(<PowClaimResponse_Submitted as sdk__::typed::FromValid>::from_valid(v__)?)), 1 => ::core::option::Option::Some(Self::Unavailable(<PowClaimResponse_Unavailable as sdk__::typed::FromValid>::from_valid(v__)?)), _ => ::core::option::Option::None } } }
impl sdk__::wipe::Wipe for PowClaimResponse { fn wipe(&mut self) { match self { Self::Submitted(x1__) => { sdk__::wipe::Wipe::wipe(x1__); } Self::Unavailable(x1__) => { sdk__::wipe::Wipe::wipe(x1__); } }} }
impl sdk__::typed::Typed for PowClaimResponse { fn schema() -> &'static sdk__::schema::Node { &S__PowClaimResponse } }
pub static S__PowClaimResponse: sdk__::schema::Node = sdk__::schema::Node::Choice(&I__465, &P__469);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PowClaimResponse_Submitted {
    pub tx_hash: Hash,
}
impl sdk__::typed::Encode for PowClaimResponse_Submitted { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 2usize); sdk__::cbor::write_text(s__, "status"); sdk__::cbor::write_text(s__, "submitted"); sdk__::cbor::write_text(s__, "tx_hash"); sdk__::typed::Encode::encode(&self.tx_hash, s__);  } }
impl sdk__::typed::FromValid for PowClaimResponse_Submitted { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { tx_hash: <Hash as sdk__::typed::FromValid>::from_valid(v__.get("tx_hash")?)?, }) } }
impl sdk__::wipe::Wipe for PowClaimResponse_Submitted { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.tx_hash); } }
impl sdk__::typed::Typed for PowClaimResponse_Submitted { fn schema() -> &'static sdk__::schema::Node { &S__PowClaimResponse_Submitted } }
static S__PowClaimResponse_Submitted: sdk__::schema::Node = sdk__::schema::Node::Map(&F__471);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PowClaimResponse_Unavailable {
    pub code: Code,
    pub reason: Reason,
}
impl sdk__::typed::Encode for PowClaimResponse_Unavailable { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 3usize); sdk__::cbor::write_text(s__, "code"); sdk__::typed::Encode::encode(&self.code, s__); sdk__::cbor::write_text(s__, "reason"); sdk__::typed::Encode::encode(&self.reason, s__); sdk__::cbor::write_text(s__, "status"); sdk__::cbor::write_text(s__, "unavailable");  } }
impl sdk__::typed::FromValid for PowClaimResponse_Unavailable { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { code: <Code as sdk__::typed::FromValid>::from_valid(v__.get("code")?)?, reason: <Reason as sdk__::typed::FromValid>::from_valid(v__.get("reason")?)?, }) } }
impl sdk__::wipe::Wipe for PowClaimResponse_Unavailable { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.code); sdk__::wipe::Wipe::wipe(&mut self.reason); } }
impl sdk__::typed::Typed for PowClaimResponse_Unavailable { fn schema() -> &'static sdk__::schema::Node { &S__PowClaimResponse_Unavailable } }
static S__PowClaimResponse_Unavailable: sdk__::schema::Node = sdk__::schema::Node::Map(&F__473);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PowClaimTarget {
    pub balance: ::core::option::Option<u64>,
    pub public_key: Key,
    pub threshold: u64,
}
impl sdk__::typed::Encode for PowClaimTarget { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 2usize + usize::from(self.balance.is_some())); if let ::core::option::Option::Some(x1__) = &self.balance { sdk__::cbor::write_text(s__, "balance"); sdk__::cbor::write_uint(s__, *(x1__)); } sdk__::cbor::write_text(s__, "threshold"); sdk__::cbor::write_uint(s__, *(&self.threshold)); sdk__::cbor::write_text(s__, "public_key"); sdk__::typed::Encode::encode(&self.public_key, s__);  } }
impl sdk__::typed::FromValid for PowClaimTarget { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { balance: match v__.get("balance") { ::core::option::Option::Some(x1__) => ::core::option::Option::Some((x1__).as_u64()?), ::core::option::Option::None => ::core::option::Option::None }, public_key: <Key as sdk__::typed::FromValid>::from_valid(v__.get("public_key")?)?, threshold: (v__.get("threshold")?).as_u64()?, }) } }
impl sdk__::wipe::Wipe for PowClaimTarget { fn wipe(&mut self) { if let ::core::option::Option::Some(x1__) = &mut self.balance { sdk__::wipe::Wipe::wipe(x1__); } self.balance = ::core::option::Option::None; sdk__::wipe::Wipe::wipe(&mut self.public_key); sdk__::wipe::Wipe::wipe(&mut self.threshold); } }
impl sdk__::typed::Typed for PowClaimTarget { fn schema() -> &'static sdk__::schema::Node { &S__PowClaimTarget } }
pub static S__PowClaimTarget: sdk__::schema::Node = sdk__::schema::Node::Map(&F__474);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PowClaimableRewardsRequest {
}
impl sdk__::typed::Encode for PowClaimableRewardsRequest { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 0usize);  } }
impl sdk__::typed::FromValid for PowClaimableRewardsRequest { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { }) } }
impl sdk__::wipe::Wipe for PowClaimableRewardsRequest { fn wipe(&mut self) { } }
impl sdk__::typed::Typed for PowClaimableRewardsRequest { fn schema() -> &'static sdk__::schema::Node { &S__PowClaimableRewardsRequest } }
pub static S__PowClaimableRewardsRequest: sdk__::schema::Node = sdk__::schema::Node::Map(&F__475);
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PowClaimableRewardsResponse {
    Unavailable(PowClaimableRewardsResponse_Unavailable),
    Ok(PowClaimableRewardsResponse_Ok),
}
impl sdk__::typed::Encode for PowClaimableRewardsResponse { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { match self { Self::Unavailable(x1__) => { sdk__::typed::Encode::encode(x1__, s__); } Self::Ok(x1__) => { sdk__::typed::Encode::encode(x1__, s__); } } } }
impl sdk__::typed::FromValid for PowClaimableRewardsResponse { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { match sdk__::schema::select_arm(&S__PowClaimableRewardsResponse, v__)? { 0 => ::core::option::Option::Some(Self::Unavailable(<PowClaimableRewardsResponse_Unavailable as sdk__::typed::FromValid>::from_valid(v__)?)), 1 => ::core::option::Option::Some(Self::Ok(<PowClaimableRewardsResponse_Ok as sdk__::typed::FromValid>::from_valid(v__)?)), _ => ::core::option::Option::None } } }
impl sdk__::wipe::Wipe for PowClaimableRewardsResponse { fn wipe(&mut self) { match self { Self::Unavailable(x1__) => { sdk__::wipe::Wipe::wipe(x1__); } Self::Ok(x1__) => { sdk__::wipe::Wipe::wipe(x1__); } }} }
impl sdk__::typed::Typed for PowClaimableRewardsResponse { fn schema() -> &'static sdk__::schema::Node { &S__PowClaimableRewardsResponse } }
pub static S__PowClaimableRewardsResponse: sdk__::schema::Node = sdk__::schema::Node::Choice(&I__476, &P__480);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PowClaimableRewardsResponse_Unavailable {
    pub code: Code,
    pub reason: Reason,
}
impl sdk__::typed::Encode for PowClaimableRewardsResponse_Unavailable { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 3usize); sdk__::cbor::write_text(s__, "code"); sdk__::typed::Encode::encode(&self.code, s__); sdk__::cbor::write_text(s__, "reason"); sdk__::typed::Encode::encode(&self.reason, s__); sdk__::cbor::write_text(s__, "status"); sdk__::cbor::write_text(s__, "unavailable");  } }
impl sdk__::typed::FromValid for PowClaimableRewardsResponse_Unavailable { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { code: <Code as sdk__::typed::FromValid>::from_valid(v__.get("code")?)?, reason: <Reason as sdk__::typed::FromValid>::from_valid(v__.get("reason")?)?, }) } }
impl sdk__::wipe::Wipe for PowClaimableRewardsResponse_Unavailable { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.code); sdk__::wipe::Wipe::wipe(&mut self.reason); } }
impl sdk__::typed::Typed for PowClaimableRewardsResponse_Unavailable { fn schema() -> &'static sdk__::schema::Node { &S__PowClaimableRewardsResponse_Unavailable } }
static S__PowClaimableRewardsResponse_Unavailable: sdk__::schema::Node = sdk__::schema::Node::Map(&F__482);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PowClaimableRewardsResponse_Ok {
    pub claimable_tickets: u64,
    pub slots_until_expiry: ::std::vec::Vec<u64>,
}
impl sdk__::typed::Encode for PowClaimableRewardsResponse_Ok { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 3usize); sdk__::cbor::write_text(s__, "status"); sdk__::cbor::write_text(s__, "ok"); sdk__::cbor::write_text(s__, "claimable_tickets"); sdk__::cbor::write_uint(s__, *(&self.claimable_tickets)); sdk__::cbor::write_text(s__, "slots_until_expiry"); { let l1__ = &self.slots_until_expiry; sdk__::cbor::write_array_head(s__, l1__.len()); for x1__ in l1__.iter() { sdk__::cbor::write_uint(s__, *(x1__)); } }  } }
impl sdk__::typed::FromValid for PowClaimableRewardsResponse_Ok { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { claimable_tickets: (v__.get("claimable_tickets")?).as_u64()?, slots_until_expiry: { let xs1__ = (v__.get("slots_until_expiry")?).as_array()?; let mut o1__: ::std::vec::Vec<u64> = ::std::vec::Vec::with_capacity(xs1__.len()); for x1__ in xs1__ { o1__.push((x1__).as_u64()?); } o1__ }, }) } }
impl sdk__::wipe::Wipe for PowClaimableRewardsResponse_Ok { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.claimable_tickets); { let l1__ = &mut self.slots_until_expiry; for x1__ in l1__.iter_mut() { sdk__::wipe::Wipe::wipe(x1__); } sdk__::typed::wipe_storage(l1__); } } }
impl sdk__::typed::Typed for PowClaimableRewardsResponse_Ok { fn schema() -> &'static sdk__::schema::Node { &S__PowClaimableRewardsResponse_Ok } }
static S__PowClaimableRewardsResponse_Ok: sdk__::schema::Node = sdk__::schema::Node::Map(&F__485);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PowRewardClaimed {
    pub op_id: Hash,
    pub pow_nullifier: Hash,
    pub tx_hash: Hash,
    pub utxo: Utxo,
}
impl sdk__::typed::Encode for PowRewardClaimed { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 5usize); sdk__::cbor::write_text(s__, "kind"); sdk__::cbor::write_text(s__, "pow-reward-claimed"); sdk__::cbor::write_text(s__, "utxo"); sdk__::typed::Encode::encode(&self.utxo, s__); sdk__::cbor::write_text(s__, "op_id"); sdk__::typed::Encode::encode(&self.op_id, s__); sdk__::cbor::write_text(s__, "tx_hash"); sdk__::typed::Encode::encode(&self.tx_hash, s__); sdk__::cbor::write_text(s__, "pow_nullifier"); sdk__::typed::Encode::encode(&self.pow_nullifier, s__);  } }
impl sdk__::typed::FromValid for PowRewardClaimed { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { op_id: <Hash as sdk__::typed::FromValid>::from_valid(v__.get("op_id")?)?, pow_nullifier: <Hash as sdk__::typed::FromValid>::from_valid(v__.get("pow_nullifier")?)?, tx_hash: <Hash as sdk__::typed::FromValid>::from_valid(v__.get("tx_hash")?)?, utxo: <Utxo as sdk__::typed::FromValid>::from_valid(v__.get("utxo")?)?, }) } }
impl sdk__::wipe::Wipe for PowRewardClaimed { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.op_id); sdk__::wipe::Wipe::wipe(&mut self.pow_nullifier); sdk__::wipe::Wipe::wipe(&mut self.tx_hash); sdk__::wipe::Wipe::wipe(&mut self.utxo); } }
impl sdk__::typed::Typed for PowRewardClaimed { fn schema() -> &'static sdk__::schema::Node { &S__PowRewardClaimed } }
pub static S__PowRewardClaimed: sdk__::schema::Node = sdk__::schema::Node::Map(&F__487);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PowStartMiningRequest {
}
impl sdk__::typed::Encode for PowStartMiningRequest { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 0usize);  } }
impl sdk__::typed::FromValid for PowStartMiningRequest { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { }) } }
impl sdk__::wipe::Wipe for PowStartMiningRequest { fn wipe(&mut self) { } }
impl sdk__::typed::Typed for PowStartMiningRequest { fn schema() -> &'static sdk__::schema::Node { &S__PowStartMiningRequest } }
pub static S__PowStartMiningRequest: sdk__::schema::Node = sdk__::schema::Node::Map(&F__488);
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PowStartMiningResponse {
    Ok(PowStartMiningResponse_Ok),
    Unavailable(PowStartMiningResponse_Unavailable),
}
impl sdk__::typed::Encode for PowStartMiningResponse { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { match self { Self::Ok(x1__) => { sdk__::typed::Encode::encode(x1__, s__); } Self::Unavailable(x1__) => { sdk__::typed::Encode::encode(x1__, s__); } } } }
impl sdk__::typed::FromValid for PowStartMiningResponse { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { match sdk__::schema::select_arm(&S__PowStartMiningResponse, v__)? { 0 => ::core::option::Option::Some(Self::Ok(<PowStartMiningResponse_Ok as sdk__::typed::FromValid>::from_valid(v__)?)), 1 => ::core::option::Option::Some(Self::Unavailable(<PowStartMiningResponse_Unavailable as sdk__::typed::FromValid>::from_valid(v__)?)), _ => ::core::option::Option::None } } }
impl sdk__::wipe::Wipe for PowStartMiningResponse { fn wipe(&mut self) { match self { Self::Ok(x1__) => { sdk__::wipe::Wipe::wipe(x1__); } Self::Unavailable(x1__) => { sdk__::wipe::Wipe::wipe(x1__); } }} }
impl sdk__::typed::Typed for PowStartMiningResponse { fn schema() -> &'static sdk__::schema::Node { &S__PowStartMiningResponse } }
pub static S__PowStartMiningResponse: sdk__::schema::Node = sdk__::schema::Node::Choice(&I__489, &P__493);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PowStartMiningResponse_Ok {
}
impl sdk__::typed::Encode for PowStartMiningResponse_Ok { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 1usize); sdk__::cbor::write_text(s__, "status"); sdk__::cbor::write_text(s__, "ok");  } }
impl sdk__::typed::FromValid for PowStartMiningResponse_Ok { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { }) } }
impl sdk__::wipe::Wipe for PowStartMiningResponse_Ok { fn wipe(&mut self) { } }
impl sdk__::typed::Typed for PowStartMiningResponse_Ok { fn schema() -> &'static sdk__::schema::Node { &S__PowStartMiningResponse_Ok } }
static S__PowStartMiningResponse_Ok: sdk__::schema::Node = sdk__::schema::Node::Map(&F__495);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PowStartMiningResponse_Unavailable {
    pub code: Code,
    pub reason: Reason,
}
impl sdk__::typed::Encode for PowStartMiningResponse_Unavailable { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 3usize); sdk__::cbor::write_text(s__, "code"); sdk__::typed::Encode::encode(&self.code, s__); sdk__::cbor::write_text(s__, "reason"); sdk__::typed::Encode::encode(&self.reason, s__); sdk__::cbor::write_text(s__, "status"); sdk__::cbor::write_text(s__, "unavailable");  } }
impl sdk__::typed::FromValid for PowStartMiningResponse_Unavailable { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { code: <Code as sdk__::typed::FromValid>::from_valid(v__.get("code")?)?, reason: <Reason as sdk__::typed::FromValid>::from_valid(v__.get("reason")?)?, }) } }
impl sdk__::wipe::Wipe for PowStartMiningResponse_Unavailable { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.code); sdk__::wipe::Wipe::wipe(&mut self.reason); } }
impl sdk__::typed::Typed for PowStartMiningResponse_Unavailable { fn schema() -> &'static sdk__::schema::Node { &S__PowStartMiningResponse_Unavailable } }
static S__PowStartMiningResponse_Unavailable: sdk__::schema::Node = sdk__::schema::Node::Map(&F__497);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PowStatusRequest {
}
impl sdk__::typed::Encode for PowStatusRequest { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 0usize);  } }
impl sdk__::typed::FromValid for PowStatusRequest { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { }) } }
impl sdk__::wipe::Wipe for PowStatusRequest { fn wipe(&mut self) { } }
impl sdk__::typed::Typed for PowStatusRequest { fn schema() -> &'static sdk__::schema::Node { &S__PowStatusRequest } }
pub static S__PowStatusRequest: sdk__::schema::Node = sdk__::schema::Node::Map(&F__498);
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PowStatusResponse {
    Unavailable(PowStatusResponse_Unavailable),
    Ok(PowStatusResponse_Ok),
}
impl sdk__::typed::Encode for PowStatusResponse { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { match self { Self::Unavailable(x1__) => { sdk__::typed::Encode::encode(x1__, s__); } Self::Ok(x1__) => { sdk__::typed::Encode::encode(x1__, s__); } } } }
impl sdk__::typed::FromValid for PowStatusResponse { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { match sdk__::schema::select_arm(&S__PowStatusResponse, v__)? { 0 => ::core::option::Option::Some(Self::Unavailable(<PowStatusResponse_Unavailable as sdk__::typed::FromValid>::from_valid(v__)?)), 1 => ::core::option::Option::Some(Self::Ok(<PowStatusResponse_Ok as sdk__::typed::FromValid>::from_valid(v__)?)), _ => ::core::option::Option::None } } }
impl sdk__::wipe::Wipe for PowStatusResponse { fn wipe(&mut self) { match self { Self::Unavailable(x1__) => { sdk__::wipe::Wipe::wipe(x1__); } Self::Ok(x1__) => { sdk__::wipe::Wipe::wipe(x1__); } }} }
impl sdk__::typed::Typed for PowStatusResponse { fn schema() -> &'static sdk__::schema::Node { &S__PowStatusResponse } }
pub static S__PowStatusResponse: sdk__::schema::Node = sdk__::schema::Node::Choice(&I__499, &P__503);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PowStatusResponse_Unavailable {
    pub code: Code,
    pub reason: Reason,
}
impl sdk__::typed::Encode for PowStatusResponse_Unavailable { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 3usize); sdk__::cbor::write_text(s__, "code"); sdk__::typed::Encode::encode(&self.code, s__); sdk__::cbor::write_text(s__, "reason"); sdk__::typed::Encode::encode(&self.reason, s__); sdk__::cbor::write_text(s__, "status"); sdk__::cbor::write_text(s__, "unavailable");  } }
impl sdk__::typed::FromValid for PowStatusResponse_Unavailable { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { code: <Code as sdk__::typed::FromValid>::from_valid(v__.get("code")?)?, reason: <Reason as sdk__::typed::FromValid>::from_valid(v__.get("reason")?)?, }) } }
impl sdk__::wipe::Wipe for PowStatusResponse_Unavailable { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.code); sdk__::wipe::Wipe::wipe(&mut self.reason); } }
impl sdk__::typed::Typed for PowStatusResponse_Unavailable { fn schema() -> &'static sdk__::schema::Node { &S__PowStatusResponse_Unavailable } }
static S__PowStatusResponse_Unavailable: sdk__::schema::Node = sdk__::schema::Node::Map(&F__505);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PowStatusResponse_Ok {
    pub auto_claim: PowAutoClaim,
    pub mining: bool,
    pub rewards_enabled: bool,
}
impl sdk__::typed::Encode for PowStatusResponse_Ok { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 4usize); sdk__::cbor::write_text(s__, "mining"); sdk__::cbor::write_bool(s__, *(&self.mining)); sdk__::cbor::write_text(s__, "status"); sdk__::cbor::write_text(s__, "ok"); sdk__::cbor::write_text(s__, "auto_claim"); sdk__::typed::Encode::encode(&self.auto_claim, s__); sdk__::cbor::write_text(s__, "rewards_enabled"); sdk__::cbor::write_bool(s__, *(&self.rewards_enabled));  } }
impl sdk__::typed::FromValid for PowStatusResponse_Ok { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { auto_claim: <PowAutoClaim as sdk__::typed::FromValid>::from_valid(v__.get("auto_claim")?)?, mining: (v__.get("mining")?).as_bool()?, rewards_enabled: (v__.get("rewards_enabled")?).as_bool()?, }) } }
impl sdk__::wipe::Wipe for PowStatusResponse_Ok { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.auto_claim); sdk__::wipe::Wipe::wipe(&mut self.mining); sdk__::wipe::Wipe::wipe(&mut self.rewards_enabled); } }
impl sdk__::typed::Typed for PowStatusResponse_Ok { fn schema() -> &'static sdk__::schema::Node { &S__PowStatusResponse_Ok } }
static S__PowStatusResponse_Ok: sdk__::schema::Node = sdk__::schema::Node::Map(&F__507);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PowStopMiningRequest {
}
impl sdk__::typed::Encode for PowStopMiningRequest { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 0usize);  } }
impl sdk__::typed::FromValid for PowStopMiningRequest { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { }) } }
impl sdk__::wipe::Wipe for PowStopMiningRequest { fn wipe(&mut self) { } }
impl sdk__::typed::Typed for PowStopMiningRequest { fn schema() -> &'static sdk__::schema::Node { &S__PowStopMiningRequest } }
pub static S__PowStopMiningRequest: sdk__::schema::Node = sdk__::schema::Node::Map(&F__508);
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PowStopMiningResponse {
    Ok(PowStopMiningResponse_Ok),
    Unavailable(PowStopMiningResponse_Unavailable),
}
impl sdk__::typed::Encode for PowStopMiningResponse { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { match self { Self::Ok(x1__) => { sdk__::typed::Encode::encode(x1__, s__); } Self::Unavailable(x1__) => { sdk__::typed::Encode::encode(x1__, s__); } } } }
impl sdk__::typed::FromValid for PowStopMiningResponse { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { match sdk__::schema::select_arm(&S__PowStopMiningResponse, v__)? { 0 => ::core::option::Option::Some(Self::Ok(<PowStopMiningResponse_Ok as sdk__::typed::FromValid>::from_valid(v__)?)), 1 => ::core::option::Option::Some(Self::Unavailable(<PowStopMiningResponse_Unavailable as sdk__::typed::FromValid>::from_valid(v__)?)), _ => ::core::option::Option::None } } }
impl sdk__::wipe::Wipe for PowStopMiningResponse { fn wipe(&mut self) { match self { Self::Ok(x1__) => { sdk__::wipe::Wipe::wipe(x1__); } Self::Unavailable(x1__) => { sdk__::wipe::Wipe::wipe(x1__); } }} }
impl sdk__::typed::Typed for PowStopMiningResponse { fn schema() -> &'static sdk__::schema::Node { &S__PowStopMiningResponse } }
pub static S__PowStopMiningResponse: sdk__::schema::Node = sdk__::schema::Node::Choice(&I__509, &P__513);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PowStopMiningResponse_Ok {
}
impl sdk__::typed::Encode for PowStopMiningResponse_Ok { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 1usize); sdk__::cbor::write_text(s__, "status"); sdk__::cbor::write_text(s__, "ok");  } }
impl sdk__::typed::FromValid for PowStopMiningResponse_Ok { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { }) } }
impl sdk__::wipe::Wipe for PowStopMiningResponse_Ok { fn wipe(&mut self) { } }
impl sdk__::typed::Typed for PowStopMiningResponse_Ok { fn schema() -> &'static sdk__::schema::Node { &S__PowStopMiningResponse_Ok } }
static S__PowStopMiningResponse_Ok: sdk__::schema::Node = sdk__::schema::Node::Map(&F__515);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PowStopMiningResponse_Unavailable {
    pub code: Code,
    pub reason: Reason,
}
impl sdk__::typed::Encode for PowStopMiningResponse_Unavailable { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 3usize); sdk__::cbor::write_text(s__, "code"); sdk__::typed::Encode::encode(&self.code, s__); sdk__::cbor::write_text(s__, "reason"); sdk__::typed::Encode::encode(&self.reason, s__); sdk__::cbor::write_text(s__, "status"); sdk__::cbor::write_text(s__, "unavailable");  } }
impl sdk__::typed::FromValid for PowStopMiningResponse_Unavailable { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { code: <Code as sdk__::typed::FromValid>::from_valid(v__.get("code")?)?, reason: <Reason as sdk__::typed::FromValid>::from_valid(v__.get("reason")?)?, }) } }
impl sdk__::wipe::Wipe for PowStopMiningResponse_Unavailable { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.code); sdk__::wipe::Wipe::wipe(&mut self.reason); } }
impl sdk__::typed::Typed for PowStopMiningResponse_Unavailable { fn schema() -> &'static sdk__::schema::Node { &S__PowStopMiningResponse_Unavailable } }
static S__PowStopMiningResponse_Unavailable: sdk__::schema::Node = sdk__::schema::Node::Map(&F__517);
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ProofReason {
    NoProof,
    FirstEpoch,
    FundingFailed,
    MempoolRejected,
    DeclarationNotFound,
    NetworkBelowMinimum,
    NotInActivityEpoch,
    TransactionBuildFailed,
}
impl sdk__::typed::Encode for ProofReason { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { match self { Self::NoProof => { sdk__::cbor::write_text(s__, "no-proof"); } Self::FirstEpoch => { sdk__::cbor::write_text(s__, "first-epoch"); } Self::FundingFailed => { sdk__::cbor::write_text(s__, "funding-failed"); } Self::MempoolRejected => { sdk__::cbor::write_text(s__, "mempool-rejected"); } Self::DeclarationNotFound => { sdk__::cbor::write_text(s__, "declaration-not-found"); } Self::NetworkBelowMinimum => { sdk__::cbor::write_text(s__, "network-below-minimum"); } Self::NotInActivityEpoch => { sdk__::cbor::write_text(s__, "not-in-activity-epoch"); } Self::TransactionBuildFailed => { sdk__::cbor::write_text(s__, "transaction-build-failed"); } } } }
impl sdk__::typed::FromValid for ProofReason { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { match sdk__::schema::select_arm(&S__ProofReason, v__)? { 0 => ::core::option::Option::Some(Self::NoProof), 1 => ::core::option::Option::Some(Self::FirstEpoch), 2 => ::core::option::Option::Some(Self::FundingFailed), 3 => ::core::option::Option::Some(Self::MempoolRejected), 4 => ::core::option::Option::Some(Self::DeclarationNotFound), 5 => ::core::option::Option::Some(Self::NetworkBelowMinimum), 6 => ::core::option::Option::Some(Self::NotInActivityEpoch), 7 => ::core::option::Option::Some(Self::TransactionBuildFailed), _ => ::core::option::Option::None } } }
impl sdk__::wipe::Wipe for ProofReason { fn wipe(&mut self) { match self { Self::NoProof => {} Self::FirstEpoch => {} Self::FundingFailed => {} Self::MempoolRejected => {} Self::DeclarationNotFound => {} Self::NetworkBelowMinimum => {} Self::NotInActivityEpoch => {} Self::TransactionBuildFailed => {} }} }
impl sdk__::typed::Typed for ProofReason { fn schema() -> &'static sdk__::schema::Node { &S__ProofReason } }
pub static S__ProofReason: sdk__::schema::Node = sdk__::schema::Node::Choice(&I__526, &P__536);
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ProofState {
    Failed,
    Pending,
    Accepted,
    NotRequired,
}
impl sdk__::typed::Encode for ProofState { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { match self { Self::Failed => { sdk__::cbor::write_text(s__, "failed"); } Self::Pending => { sdk__::cbor::write_text(s__, "pending"); } Self::Accepted => { sdk__::cbor::write_text(s__, "accepted"); } Self::NotRequired => { sdk__::cbor::write_text(s__, "not-required"); } } } }
impl sdk__::typed::FromValid for ProofState { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { match sdk__::schema::select_arm(&S__ProofState, v__)? { 0 => ::core::option::Option::Some(Self::Failed), 1 => ::core::option::Option::Some(Self::Pending), 2 => ::core::option::Option::Some(Self::Accepted), 3 => ::core::option::Option::Some(Self::NotRequired), _ => ::core::option::Option::None } } }
impl sdk__::wipe::Wipe for ProofState { fn wipe(&mut self) { match self { Self::Failed => {} Self::Pending => {} Self::Accepted => {} Self::NotRequired => {} }} }
impl sdk__::typed::Typed for ProofState { fn schema() -> &'static sdk__::schema::Node { &S__ProofState } }
pub static S__ProofState: sdk__::schema::Node = sdk__::schema::Node::Choice(&I__541, &P__547);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ProtocolNames {
    pub blend: sdk__::typed::BoundedText<1, 256>,
    pub chain_sync: sdk__::typed::BoundedText<1, 256>,
    pub cryptarchia: sdk__::typed::BoundedText<1, 256>,
    pub identify: sdk__::typed::BoundedText<1, 256>,
    pub kademlia: sdk__::typed::BoundedText<1, 256>,
    pub mempool: sdk__::typed::BoundedText<1, 256>,
}
impl sdk__::typed::Encode for ProtocolNames { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 6usize); sdk__::cbor::write_text(s__, "blend"); sdk__::cbor::write_text(s__, (&self.blend).as_str()); sdk__::cbor::write_text(s__, "mempool"); sdk__::cbor::write_text(s__, (&self.mempool).as_str()); sdk__::cbor::write_text(s__, "identify"); sdk__::cbor::write_text(s__, (&self.identify).as_str()); sdk__::cbor::write_text(s__, "kademlia"); sdk__::cbor::write_text(s__, (&self.kademlia).as_str()); sdk__::cbor::write_text(s__, "chain_sync"); sdk__::cbor::write_text(s__, (&self.chain_sync).as_str()); sdk__::cbor::write_text(s__, "cryptarchia"); sdk__::cbor::write_text(s__, (&self.cryptarchia).as_str());  } }
impl sdk__::typed::FromValid for ProtocolNames { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { blend: <sdk__::typed::BoundedText<1, 256>>::new((v__.get("blend")?).as_str()?).ok()?, chain_sync: <sdk__::typed::BoundedText<1, 256>>::new((v__.get("chain_sync")?).as_str()?).ok()?, cryptarchia: <sdk__::typed::BoundedText<1, 256>>::new((v__.get("cryptarchia")?).as_str()?).ok()?, identify: <sdk__::typed::BoundedText<1, 256>>::new((v__.get("identify")?).as_str()?).ok()?, kademlia: <sdk__::typed::BoundedText<1, 256>>::new((v__.get("kademlia")?).as_str()?).ok()?, mempool: <sdk__::typed::BoundedText<1, 256>>::new((v__.get("mempool")?).as_str()?).ok()?, }) } }
impl sdk__::wipe::Wipe for ProtocolNames { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.blend); sdk__::wipe::Wipe::wipe(&mut self.chain_sync); sdk__::wipe::Wipe::wipe(&mut self.cryptarchia); sdk__::wipe::Wipe::wipe(&mut self.identify); sdk__::wipe::Wipe::wipe(&mut self.kademlia); sdk__::wipe::Wipe::wipe(&mut self.mempool); } }
impl sdk__::typed::Typed for ProtocolNames { fn schema() -> &'static sdk__::schema::Node { &S__ProtocolNames } }
pub static S__ProtocolNames: sdk__::schema::Node = sdk__::schema::Node::Map(&F__554);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Reason(pub sdk__::typed::BoundedText<0, 512>);
impl sdk__::typed::Encode for Reason { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_text(s__, (&self.0).as_str()); } }
impl sdk__::typed::FromValid for Reason { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self(<sdk__::typed::BoundedText<0, 512>>::new((v__).as_str()?).ok()?)) } }
impl sdk__::wipe::Wipe for Reason { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.0);} }
impl sdk__::typed::Typed for Reason { fn schema() -> &'static sdk__::schema::Node { &S__Reason } }
pub static S__Reason: sdk__::schema::Node = sdk__::schema::Node::Text(sdk__::schema::Size { min: 0, max: 512 });
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RequestId(pub [u8; 16]);
impl sdk__::typed::Encode for RequestId { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_bytes(s__, &self.0); } }
impl sdk__::typed::FromValid for RequestId { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self(<[u8; 16]>::try_from((v__).as_bytes()?).ok()?)) } }
impl sdk__::wipe::Wipe for RequestId { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.0);} }
impl sdk__::typed::Typed for RequestId { fn schema() -> &'static sdk__::schema::Node { &S__RequestId } }
pub static S__RequestId: sdk__::schema::Node = sdk__::schema::Node::Bytes(sdk__::schema::Size { min: 16, max: 16 });
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SdpActiveOp {
    pub activity: BlendActivityProof,
    pub declaration_id: Hash,
    pub nonce: u64,
}
impl sdk__::typed::Encode for SdpActiveOp { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 4usize); sdk__::cbor::write_text(s__, "kind"); sdk__::cbor::write_text(s__, "sdp-active"); sdk__::cbor::write_text(s__, "nonce"); sdk__::cbor::write_uint(s__, *(&self.nonce)); sdk__::cbor::write_text(s__, "activity"); sdk__::typed::Encode::encode(&self.activity, s__); sdk__::cbor::write_text(s__, "declaration_id"); sdk__::typed::Encode::encode(&self.declaration_id, s__);  } }
impl sdk__::typed::FromValid for SdpActiveOp { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { activity: <BlendActivityProof as sdk__::typed::FromValid>::from_valid(v__.get("activity")?)?, declaration_id: <Hash as sdk__::typed::FromValid>::from_valid(v__.get("declaration_id")?)?, nonce: (v__.get("nonce")?).as_u64()?, }) } }
impl sdk__::wipe::Wipe for SdpActiveOp { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.activity); sdk__::wipe::Wipe::wipe(&mut self.declaration_id); sdk__::wipe::Wipe::wipe(&mut self.nonce); } }
impl sdk__::typed::Typed for SdpActiveOp { fn schema() -> &'static sdk__::schema::Node { &S__SdpActiveOp } }
pub static S__SdpActiveOp: sdk__::schema::Node = sdk__::schema::Node::Map(&F__556);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SdpDeclareOp {
    pub locators: ::std::vec::Vec<sdk__::typed::BoundedText<1, 512>>,
    pub provider_id: Key,
    pub service_note_id: NoteId,
    pub service_type: ServiceType,
    pub zk_id: Key,
}
impl sdk__::typed::Encode for SdpDeclareOp { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 6usize); sdk__::cbor::write_text(s__, "kind"); sdk__::cbor::write_text(s__, "sdp-declare"); sdk__::cbor::write_text(s__, "zk_id"); sdk__::typed::Encode::encode(&self.zk_id, s__); sdk__::cbor::write_text(s__, "locators"); { let l1__ = &self.locators; sdk__::cbor::write_array_head(s__, l1__.len()); for x1__ in l1__.iter() { sdk__::cbor::write_text(s__, (x1__).as_str()); } } sdk__::cbor::write_text(s__, "provider_id"); sdk__::typed::Encode::encode(&self.provider_id, s__); sdk__::cbor::write_text(s__, "service_type"); sdk__::typed::Encode::encode(&self.service_type, s__); sdk__::cbor::write_text(s__, "service_note_id"); sdk__::typed::Encode::encode(&self.service_note_id, s__);  } }
impl sdk__::typed::FromValid for SdpDeclareOp { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { locators: { let xs1__ = (v__.get("locators")?).as_array()?; let mut o1__: ::std::vec::Vec<sdk__::typed::BoundedText<1, 512>> = ::std::vec::Vec::with_capacity(xs1__.len()); for x1__ in xs1__ { o1__.push(<sdk__::typed::BoundedText<1, 512>>::new((x1__).as_str()?).ok()?); } o1__ }, provider_id: <Key as sdk__::typed::FromValid>::from_valid(v__.get("provider_id")?)?, service_note_id: <NoteId as sdk__::typed::FromValid>::from_valid(v__.get("service_note_id")?)?, service_type: <ServiceType as sdk__::typed::FromValid>::from_valid(v__.get("service_type")?)?, zk_id: <Key as sdk__::typed::FromValid>::from_valid(v__.get("zk_id")?)?, }) } }
impl sdk__::wipe::Wipe for SdpDeclareOp { fn wipe(&mut self) { { let l1__ = &mut self.locators; for x1__ in l1__.iter_mut() { sdk__::wipe::Wipe::wipe(x1__); } sdk__::typed::wipe_storage(l1__); } sdk__::wipe::Wipe::wipe(&mut self.provider_id); sdk__::wipe::Wipe::wipe(&mut self.service_note_id); sdk__::wipe::Wipe::wipe(&mut self.service_type); sdk__::wipe::Wipe::wipe(&mut self.zk_id); } }
impl sdk__::typed::Typed for SdpDeclareOp { fn schema() -> &'static sdk__::schema::Node { &S__SdpDeclareOp } }
pub static S__SdpDeclareOp: sdk__::schema::Node = sdk__::schema::Node::Map(&F__560);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SdpNoteUnlocked {
    pub declaration_id: Hash,
    pub note_id: NoteId,
    pub service_type: ServiceType,
}
impl sdk__::typed::Encode for SdpNoteUnlocked { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 4usize); sdk__::cbor::write_text(s__, "kind"); sdk__::cbor::write_text(s__, "sdp-note-unlocked"); sdk__::cbor::write_text(s__, "note_id"); sdk__::typed::Encode::encode(&self.note_id, s__); sdk__::cbor::write_text(s__, "service_type"); sdk__::typed::Encode::encode(&self.service_type, s__); sdk__::cbor::write_text(s__, "declaration_id"); sdk__::typed::Encode::encode(&self.declaration_id, s__);  } }
impl sdk__::typed::FromValid for SdpNoteUnlocked { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { declaration_id: <Hash as sdk__::typed::FromValid>::from_valid(v__.get("declaration_id")?)?, note_id: <NoteId as sdk__::typed::FromValid>::from_valid(v__.get("note_id")?)?, service_type: <ServiceType as sdk__::typed::FromValid>::from_valid(v__.get("service_type")?)?, }) } }
impl sdk__::wipe::Wipe for SdpNoteUnlocked { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.declaration_id); sdk__::wipe::Wipe::wipe(&mut self.note_id); sdk__::wipe::Wipe::wipe(&mut self.service_type); } }
impl sdk__::typed::Typed for SdpNoteUnlocked { fn schema() -> &'static sdk__::schema::Node { &S__SdpNoteUnlocked } }
pub static S__SdpNoteUnlocked: sdk__::schema::Node = sdk__::schema::Node::Map(&F__562);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SdpRewardDistributed {
    pub service_type: ServiceType,
    pub utxo: Utxo,
}
impl sdk__::typed::Encode for SdpRewardDistributed { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 3usize); sdk__::cbor::write_text(s__, "kind"); sdk__::cbor::write_text(s__, "sdp-reward-distributed"); sdk__::cbor::write_text(s__, "utxo"); sdk__::typed::Encode::encode(&self.utxo, s__); sdk__::cbor::write_text(s__, "service_type"); sdk__::typed::Encode::encode(&self.service_type, s__);  } }
impl sdk__::typed::FromValid for SdpRewardDistributed { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { service_type: <ServiceType as sdk__::typed::FromValid>::from_valid(v__.get("service_type")?)?, utxo: <Utxo as sdk__::typed::FromValid>::from_valid(v__.get("utxo")?)?, }) } }
impl sdk__::wipe::Wipe for SdpRewardDistributed { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.service_type); sdk__::wipe::Wipe::wipe(&mut self.utxo); } }
impl sdk__::typed::Typed for SdpRewardDistributed { fn schema() -> &'static sdk__::schema::Node { &S__SdpRewardDistributed } }
pub static S__SdpRewardDistributed: sdk__::schema::Node = sdk__::schema::Node::Map(&F__564);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SdpWithdrawOp {
    pub declaration_id: Hash,
    pub nonce: u64,
}
impl sdk__::typed::Encode for SdpWithdrawOp { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 3usize); sdk__::cbor::write_text(s__, "kind"); sdk__::cbor::write_text(s__, "sdp-withdraw"); sdk__::cbor::write_text(s__, "nonce"); sdk__::cbor::write_uint(s__, *(&self.nonce)); sdk__::cbor::write_text(s__, "declaration_id"); sdk__::typed::Encode::encode(&self.declaration_id, s__);  } }
impl sdk__::typed::FromValid for SdpWithdrawOp { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { declaration_id: <Hash as sdk__::typed::FromValid>::from_valid(v__.get("declaration_id")?)?, nonce: (v__.get("nonce")?).as_u64()?, }) } }
impl sdk__::wipe::Wipe for SdpWithdrawOp { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.declaration_id); sdk__::wipe::Wipe::wipe(&mut self.nonce); } }
impl sdk__::typed::Typed for SdpWithdrawOp { fn schema() -> &'static sdk__::schema::Node { &S__SdpWithdrawOp } }
pub static S__SdpWithdrawOp: sdk__::schema::Node = sdk__::schema::Node::Map(&F__566);
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ServiceType;
impl sdk__::typed::Encode for ServiceType { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_text(s__, "blend"); } }
impl sdk__::typed::FromValid for ServiceType { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { let _ = v__; ::core::option::Option::Some(Self) } }
impl sdk__::wipe::Wipe for ServiceType { fn wipe(&mut self) { } }
impl sdk__::typed::Typed for ServiceType { fn schema() -> &'static sdk__::schema::Node { &S__ServiceType } }
pub static S__ServiceType: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("blend"));
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Signature(pub [u8; 64]);
impl sdk__::typed::Encode for Signature { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_bytes(s__, &self.0); } }
impl sdk__::typed::FromValid for Signature { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self(<[u8; 64]>::try_from((v__).as_bytes()?).ok()?)) } }
impl sdk__::wipe::Wipe for Signature { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.0);} }
impl sdk__::typed::Typed for Signature { fn schema() -> &'static sdk__::schema::Node { &S__Signature } }
pub static S__Signature: sdk__::schema::Node = sdk__::schema::Node::Bytes(sdk__::schema::Size { min: 64, max: 64 });
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SignedOp {
    pub op: Op,
    pub proof: OpProof,
}
impl sdk__::typed::Encode for SignedOp { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 2usize); sdk__::cbor::write_text(s__, "op"); sdk__::typed::Encode::encode(&self.op, s__); sdk__::cbor::write_text(s__, "proof"); sdk__::typed::Encode::encode(&self.proof, s__);  } }
impl sdk__::typed::FromValid for SignedOp { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { op: <Op as sdk__::typed::FromValid>::from_valid(v__.get("op")?)?, proof: <OpProof as sdk__::typed::FromValid>::from_valid(v__.get("proof")?)?, }) } }
impl sdk__::wipe::Wipe for SignedOp { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.op); sdk__::wipe::Wipe::wipe(&mut self.proof); } }
impl sdk__::typed::Typed for SignedOp { fn schema() -> &'static sdk__::schema::Node { &S__SignedOp } }
pub static S__SignedOp: sdk__::schema::Node = sdk__::schema::Node::Map(&F__567);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SpendStatusRequest {
    pub request_id: RequestId,
}
impl sdk__::typed::Encode for SpendStatusRequest { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 1usize); sdk__::cbor::write_text(s__, "request_id"); sdk__::typed::Encode::encode(&self.request_id, s__);  } }
impl sdk__::typed::FromValid for SpendStatusRequest { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { request_id: <RequestId as sdk__::typed::FromValid>::from_valid(v__.get("request_id")?)?, }) } }
impl sdk__::wipe::Wipe for SpendStatusRequest { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.request_id); } }
impl sdk__::typed::Typed for SpendStatusRequest { fn schema() -> &'static sdk__::schema::Node { &S__SpendStatusRequest } }
pub static S__SpendStatusRequest: sdk__::schema::Node = sdk__::schema::Node::Map(&F__568);
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SpendStatusResponse {
    Running(SpendStatusResponse_Running),
    Unknown(SpendStatusResponse_Unknown),
    Interrupted(SpendStatusResponse_Interrupted),
    Failed(SpendStatusResponse_Failed),
    Submitted(SpendStatusResponse_Submitted),
    Declared(SpendStatusResponse_Declared),
    Unavailable(SpendStatusResponse_Unavailable),
    Withdrawn(SpendStatusResponse_Withdrawn),
    Included(SpendStatusResponse_Included),
}
impl sdk__::typed::Encode for SpendStatusResponse { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { match self { Self::Running(x1__) => { sdk__::typed::Encode::encode(x1__, s__); } Self::Unknown(x1__) => { sdk__::typed::Encode::encode(x1__, s__); } Self::Interrupted(x1__) => { sdk__::typed::Encode::encode(x1__, s__); } Self::Failed(x1__) => { sdk__::typed::Encode::encode(x1__, s__); } Self::Submitted(x1__) => { sdk__::typed::Encode::encode(x1__, s__); } Self::Declared(x1__) => { sdk__::typed::Encode::encode(x1__, s__); } Self::Unavailable(x1__) => { sdk__::typed::Encode::encode(x1__, s__); } Self::Withdrawn(x1__) => { sdk__::typed::Encode::encode(x1__, s__); } Self::Included(x1__) => { sdk__::typed::Encode::encode(x1__, s__); } } } }
impl sdk__::typed::FromValid for SpendStatusResponse { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { match sdk__::schema::select_arm(&S__SpendStatusResponse, v__)? { 0 => ::core::option::Option::Some(Self::Running(<SpendStatusResponse_Running as sdk__::typed::FromValid>::from_valid(v__)?)), 1 => ::core::option::Option::Some(Self::Unknown(<SpendStatusResponse_Unknown as sdk__::typed::FromValid>::from_valid(v__)?)), 2 => ::core::option::Option::Some(Self::Interrupted(<SpendStatusResponse_Interrupted as sdk__::typed::FromValid>::from_valid(v__)?)), 3 => ::core::option::Option::Some(Self::Failed(<SpendStatusResponse_Failed as sdk__::typed::FromValid>::from_valid(v__)?)), 4 => ::core::option::Option::Some(Self::Submitted(<SpendStatusResponse_Submitted as sdk__::typed::FromValid>::from_valid(v__)?)), 5 => ::core::option::Option::Some(Self::Declared(<SpendStatusResponse_Declared as sdk__::typed::FromValid>::from_valid(v__)?)), 6 => ::core::option::Option::Some(Self::Unavailable(<SpendStatusResponse_Unavailable as sdk__::typed::FromValid>::from_valid(v__)?)), 7 => ::core::option::Option::Some(Self::Withdrawn(<SpendStatusResponse_Withdrawn as sdk__::typed::FromValid>::from_valid(v__)?)), 8 => ::core::option::Option::Some(Self::Included(<SpendStatusResponse_Included as sdk__::typed::FromValid>::from_valid(v__)?)), _ => ::core::option::Option::None } } }
impl sdk__::wipe::Wipe for SpendStatusResponse { fn wipe(&mut self) { match self { Self::Running(x1__) => { sdk__::wipe::Wipe::wipe(x1__); } Self::Unknown(x1__) => { sdk__::wipe::Wipe::wipe(x1__); } Self::Interrupted(x1__) => { sdk__::wipe::Wipe::wipe(x1__); } Self::Failed(x1__) => { sdk__::wipe::Wipe::wipe(x1__); } Self::Submitted(x1__) => { sdk__::wipe::Wipe::wipe(x1__); } Self::Declared(x1__) => { sdk__::wipe::Wipe::wipe(x1__); } Self::Unavailable(x1__) => { sdk__::wipe::Wipe::wipe(x1__); } Self::Withdrawn(x1__) => { sdk__::wipe::Wipe::wipe(x1__); } Self::Included(x1__) => { sdk__::wipe::Wipe::wipe(x1__); } }} }
impl sdk__::typed::Typed for SpendStatusResponse { fn schema() -> &'static sdk__::schema::Node { &S__SpendStatusResponse } }
pub static S__SpendStatusResponse: sdk__::schema::Node = sdk__::schema::Node::Choice(&I__569, &P__588);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SpendStatusResponse_Running {
}
impl sdk__::typed::Encode for SpendStatusResponse_Running { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 1usize); sdk__::cbor::write_text(s__, "status"); sdk__::cbor::write_text(s__, "running");  } }
impl sdk__::typed::FromValid for SpendStatusResponse_Running { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { }) } }
impl sdk__::wipe::Wipe for SpendStatusResponse_Running { fn wipe(&mut self) { } }
impl sdk__::typed::Typed for SpendStatusResponse_Running { fn schema() -> &'static sdk__::schema::Node { &S__SpendStatusResponse_Running } }
static S__SpendStatusResponse_Running: sdk__::schema::Node = sdk__::schema::Node::Map(&F__590);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SpendStatusResponse_Unknown {
}
impl sdk__::typed::Encode for SpendStatusResponse_Unknown { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 1usize); sdk__::cbor::write_text(s__, "status"); sdk__::cbor::write_text(s__, "unknown");  } }
impl sdk__::typed::FromValid for SpendStatusResponse_Unknown { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { }) } }
impl sdk__::wipe::Wipe for SpendStatusResponse_Unknown { fn wipe(&mut self) { } }
impl sdk__::typed::Typed for SpendStatusResponse_Unknown { fn schema() -> &'static sdk__::schema::Node { &S__SpendStatusResponse_Unknown } }
static S__SpendStatusResponse_Unknown: sdk__::schema::Node = sdk__::schema::Node::Map(&F__592);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SpendStatusResponse_Interrupted {
}
impl sdk__::typed::Encode for SpendStatusResponse_Interrupted { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 1usize); sdk__::cbor::write_text(s__, "status"); sdk__::cbor::write_text(s__, "interrupted");  } }
impl sdk__::typed::FromValid for SpendStatusResponse_Interrupted { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { }) } }
impl sdk__::wipe::Wipe for SpendStatusResponse_Interrupted { fn wipe(&mut self) { } }
impl sdk__::typed::Typed for SpendStatusResponse_Interrupted { fn schema() -> &'static sdk__::schema::Node { &S__SpendStatusResponse_Interrupted } }
static S__SpendStatusResponse_Interrupted: sdk__::schema::Node = sdk__::schema::Node::Map(&F__594);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SpendStatusResponse_Failed {
    pub code: Code,
}
impl sdk__::typed::Encode for SpendStatusResponse_Failed { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 2usize); sdk__::cbor::write_text(s__, "code"); sdk__::typed::Encode::encode(&self.code, s__); sdk__::cbor::write_text(s__, "status"); sdk__::cbor::write_text(s__, "failed");  } }
impl sdk__::typed::FromValid for SpendStatusResponse_Failed { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { code: <Code as sdk__::typed::FromValid>::from_valid(v__.get("code")?)?, }) } }
impl sdk__::wipe::Wipe for SpendStatusResponse_Failed { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.code); } }
impl sdk__::typed::Typed for SpendStatusResponse_Failed { fn schema() -> &'static sdk__::schema::Node { &S__SpendStatusResponse_Failed } }
static S__SpendStatusResponse_Failed: sdk__::schema::Node = sdk__::schema::Node::Map(&F__596);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SpendStatusResponse_Submitted {
    pub tx_hash: Hash,
}
impl sdk__::typed::Encode for SpendStatusResponse_Submitted { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 2usize); sdk__::cbor::write_text(s__, "status"); sdk__::cbor::write_text(s__, "submitted"); sdk__::cbor::write_text(s__, "tx_hash"); sdk__::typed::Encode::encode(&self.tx_hash, s__);  } }
impl sdk__::typed::FromValid for SpendStatusResponse_Submitted { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { tx_hash: <Hash as sdk__::typed::FromValid>::from_valid(v__.get("tx_hash")?)?, }) } }
impl sdk__::wipe::Wipe for SpendStatusResponse_Submitted { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.tx_hash); } }
impl sdk__::typed::Typed for SpendStatusResponse_Submitted { fn schema() -> &'static sdk__::schema::Node { &S__SpendStatusResponse_Submitted } }
static S__SpendStatusResponse_Submitted: sdk__::schema::Node = sdk__::schema::Node::Map(&F__598);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SpendStatusResponse_Declared {
    pub declaration_id: Hash,
}
impl sdk__::typed::Encode for SpendStatusResponse_Declared { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 2usize); sdk__::cbor::write_text(s__, "status"); sdk__::cbor::write_text(s__, "declared"); sdk__::cbor::write_text(s__, "declaration_id"); sdk__::typed::Encode::encode(&self.declaration_id, s__);  } }
impl sdk__::typed::FromValid for SpendStatusResponse_Declared { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { declaration_id: <Hash as sdk__::typed::FromValid>::from_valid(v__.get("declaration_id")?)?, }) } }
impl sdk__::wipe::Wipe for SpendStatusResponse_Declared { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.declaration_id); } }
impl sdk__::typed::Typed for SpendStatusResponse_Declared { fn schema() -> &'static sdk__::schema::Node { &S__SpendStatusResponse_Declared } }
static S__SpendStatusResponse_Declared: sdk__::schema::Node = sdk__::schema::Node::Map(&F__600);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SpendStatusResponse_Unavailable {
    pub code: Code,
    pub reason: Reason,
}
impl sdk__::typed::Encode for SpendStatusResponse_Unavailable { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 3usize); sdk__::cbor::write_text(s__, "code"); sdk__::typed::Encode::encode(&self.code, s__); sdk__::cbor::write_text(s__, "reason"); sdk__::typed::Encode::encode(&self.reason, s__); sdk__::cbor::write_text(s__, "status"); sdk__::cbor::write_text(s__, "unavailable");  } }
impl sdk__::typed::FromValid for SpendStatusResponse_Unavailable { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { code: <Code as sdk__::typed::FromValid>::from_valid(v__.get("code")?)?, reason: <Reason as sdk__::typed::FromValid>::from_valid(v__.get("reason")?)?, }) } }
impl sdk__::wipe::Wipe for SpendStatusResponse_Unavailable { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.code); sdk__::wipe::Wipe::wipe(&mut self.reason); } }
impl sdk__::typed::Typed for SpendStatusResponse_Unavailable { fn schema() -> &'static sdk__::schema::Node { &S__SpendStatusResponse_Unavailable } }
static S__SpendStatusResponse_Unavailable: sdk__::schema::Node = sdk__::schema::Node::Map(&F__602);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SpendStatusResponse_Withdrawn {
    pub tx_hash: Hash,
    pub unlocks_at_epoch: u32,
}
impl sdk__::typed::Encode for SpendStatusResponse_Withdrawn { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 3usize); sdk__::cbor::write_text(s__, "status"); sdk__::cbor::write_text(s__, "withdrawn"); sdk__::cbor::write_text(s__, "tx_hash"); sdk__::typed::Encode::encode(&self.tx_hash, s__); sdk__::cbor::write_text(s__, "unlocks_at_epoch"); sdk__::cbor::write_uint(s__, u64::from(*(&self.unlocks_at_epoch)));  } }
impl sdk__::typed::FromValid for SpendStatusResponse_Withdrawn { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { tx_hash: <Hash as sdk__::typed::FromValid>::from_valid(v__.get("tx_hash")?)?, unlocks_at_epoch: <u32>::try_from((v__.get("unlocks_at_epoch")?).as_u64()?).ok()?, }) } }
impl sdk__::wipe::Wipe for SpendStatusResponse_Withdrawn { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.tx_hash); sdk__::wipe::Wipe::wipe(&mut self.unlocks_at_epoch); } }
impl sdk__::typed::Typed for SpendStatusResponse_Withdrawn { fn schema() -> &'static sdk__::schema::Node { &S__SpendStatusResponse_Withdrawn } }
static S__SpendStatusResponse_Withdrawn: sdk__::schema::Node = sdk__::schema::Node::Map(&F__604);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SpendStatusResponse_Included {
    pub header_id: HeaderId,
    pub slot: u64,
    pub tx_hash: Hash,
}
impl sdk__::typed::Encode for SpendStatusResponse_Included { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 4usize); sdk__::cbor::write_text(s__, "slot"); sdk__::cbor::write_uint(s__, *(&self.slot)); sdk__::cbor::write_text(s__, "status"); sdk__::cbor::write_text(s__, "included"); sdk__::cbor::write_text(s__, "tx_hash"); sdk__::typed::Encode::encode(&self.tx_hash, s__); sdk__::cbor::write_text(s__, "header_id"); sdk__::typed::Encode::encode(&self.header_id, s__);  } }
impl sdk__::typed::FromValid for SpendStatusResponse_Included { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { header_id: <HeaderId as sdk__::typed::FromValid>::from_valid(v__.get("header_id")?)?, slot: (v__.get("slot")?).as_u64()?, tx_hash: <Hash as sdk__::typed::FromValid>::from_valid(v__.get("tx_hash")?)?, }) } }
impl sdk__::wipe::Wipe for SpendStatusResponse_Included { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.header_id); sdk__::wipe::Wipe::wipe(&mut self.slot); sdk__::wipe::Wipe::wipe(&mut self.tx_hash); } }
impl sdk__::typed::Typed for SpendStatusResponse_Included { fn schema() -> &'static sdk__::schema::Node { &S__SpendStatusResponse_Included } }
static S__SpendStatusResponse_Included: sdk__::schema::Node = sdk__::schema::Node::Map(&F__606);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SubmitSignedTransactionRequest {
    pub transaction: TransactionData,
}
impl sdk__::typed::Encode for SubmitSignedTransactionRequest { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 1usize); sdk__::cbor::write_text(s__, "transaction"); sdk__::typed::Encode::encode(&self.transaction, s__);  } }
impl sdk__::typed::FromValid for SubmitSignedTransactionRequest { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { transaction: <TransactionData as sdk__::typed::FromValid>::from_valid(v__.get("transaction")?)?, }) } }
impl sdk__::wipe::Wipe for SubmitSignedTransactionRequest { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.transaction); } }
impl sdk__::typed::Typed for SubmitSignedTransactionRequest { fn schema() -> &'static sdk__::schema::Node { &S__SubmitSignedTransactionRequest } }
pub static S__SubmitSignedTransactionRequest: sdk__::schema::Node = sdk__::schema::Node::Map(&F__607);
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SubmitSignedTransactionResponse {
    Submitted(SubmitSignedTransactionResponse_Submitted),
    Unavailable(SubmitSignedTransactionResponse_Unavailable),
}
impl sdk__::typed::Encode for SubmitSignedTransactionResponse { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { match self { Self::Submitted(x1__) => { sdk__::typed::Encode::encode(x1__, s__); } Self::Unavailable(x1__) => { sdk__::typed::Encode::encode(x1__, s__); } } } }
impl sdk__::typed::FromValid for SubmitSignedTransactionResponse { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { match sdk__::schema::select_arm(&S__SubmitSignedTransactionResponse, v__)? { 0 => ::core::option::Option::Some(Self::Submitted(<SubmitSignedTransactionResponse_Submitted as sdk__::typed::FromValid>::from_valid(v__)?)), 1 => ::core::option::Option::Some(Self::Unavailable(<SubmitSignedTransactionResponse_Unavailable as sdk__::typed::FromValid>::from_valid(v__)?)), _ => ::core::option::Option::None } } }
impl sdk__::wipe::Wipe for SubmitSignedTransactionResponse { fn wipe(&mut self) { match self { Self::Submitted(x1__) => { sdk__::wipe::Wipe::wipe(x1__); } Self::Unavailable(x1__) => { sdk__::wipe::Wipe::wipe(x1__); } }} }
impl sdk__::typed::Typed for SubmitSignedTransactionResponse { fn schema() -> &'static sdk__::schema::Node { &S__SubmitSignedTransactionResponse } }
pub static S__SubmitSignedTransactionResponse: sdk__::schema::Node = sdk__::schema::Node::Choice(&I__608, &P__612);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SubmitSignedTransactionResponse_Submitted {
    pub tx_hash: Hash,
}
impl sdk__::typed::Encode for SubmitSignedTransactionResponse_Submitted { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 2usize); sdk__::cbor::write_text(s__, "status"); sdk__::cbor::write_text(s__, "submitted"); sdk__::cbor::write_text(s__, "tx_hash"); sdk__::typed::Encode::encode(&self.tx_hash, s__);  } }
impl sdk__::typed::FromValid for SubmitSignedTransactionResponse_Submitted { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { tx_hash: <Hash as sdk__::typed::FromValid>::from_valid(v__.get("tx_hash")?)?, }) } }
impl sdk__::wipe::Wipe for SubmitSignedTransactionResponse_Submitted { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.tx_hash); } }
impl sdk__::typed::Typed for SubmitSignedTransactionResponse_Submitted { fn schema() -> &'static sdk__::schema::Node { &S__SubmitSignedTransactionResponse_Submitted } }
static S__SubmitSignedTransactionResponse_Submitted: sdk__::schema::Node = sdk__::schema::Node::Map(&F__614);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SubmitSignedTransactionResponse_Unavailable {
    pub code: Code,
    pub reason: Reason,
}
impl sdk__::typed::Encode for SubmitSignedTransactionResponse_Unavailable { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 3usize); sdk__::cbor::write_text(s__, "code"); sdk__::typed::Encode::encode(&self.code, s__); sdk__::cbor::write_text(s__, "reason"); sdk__::typed::Encode::encode(&self.reason, s__); sdk__::cbor::write_text(s__, "status"); sdk__::cbor::write_text(s__, "unavailable");  } }
impl sdk__::typed::FromValid for SubmitSignedTransactionResponse_Unavailable { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { code: <Code as sdk__::typed::FromValid>::from_valid(v__.get("code")?)?, reason: <Reason as sdk__::typed::FromValid>::from_valid(v__.get("reason")?)?, }) } }
impl sdk__::wipe::Wipe for SubmitSignedTransactionResponse_Unavailable { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.code); sdk__::wipe::Wipe::wipe(&mut self.reason); } }
impl sdk__::typed::Typed for SubmitSignedTransactionResponse_Unavailable { fn schema() -> &'static sdk__::schema::Node { &S__SubmitSignedTransactionResponse_Unavailable } }
static S__SubmitSignedTransactionResponse_Unavailable: sdk__::schema::Node = sdk__::schema::Node::Map(&F__616);
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TickUnit {
    Slots,
    Seconds,
}
impl sdk__::typed::Encode for TickUnit { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { match self { Self::Slots => { sdk__::cbor::write_text(s__, "slots"); } Self::Seconds => { sdk__::cbor::write_text(s__, "seconds"); } } } }
impl sdk__::typed::FromValid for TickUnit { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { match sdk__::schema::select_arm(&S__TickUnit, v__)? { 0 => ::core::option::Option::Some(Self::Slots), 1 => ::core::option::Option::Some(Self::Seconds), _ => ::core::option::Option::None } } }
impl sdk__::wipe::Wipe for TickUnit { fn wipe(&mut self) { match self { Self::Slots => {} Self::Seconds => {} }} }
impl sdk__::typed::Typed for TickUnit { fn schema() -> &'static sdk__::schema::Node { &S__TickUnit } }
pub static S__TickUnit: sdk__::schema::Node = sdk__::schema::Node::Choice(&I__619, &P__623);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TimeInfoRequest {
}
impl sdk__::typed::Encode for TimeInfoRequest { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 0usize);  } }
impl sdk__::typed::FromValid for TimeInfoRequest { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { }) } }
impl sdk__::wipe::Wipe for TimeInfoRequest { fn wipe(&mut self) { } }
impl sdk__::typed::Typed for TimeInfoRequest { fn schema() -> &'static sdk__::schema::Node { &S__TimeInfoRequest } }
pub static S__TimeInfoRequest: sdk__::schema::Node = sdk__::schema::Node::Map(&F__624);
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TimeInfoResponse {
    Unavailable(TimeInfoResponse_Unavailable),
    Ok(TimeInfoResponse_Ok),
}
impl sdk__::typed::Encode for TimeInfoResponse { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { match self { Self::Unavailable(x1__) => { sdk__::typed::Encode::encode(x1__, s__); } Self::Ok(x1__) => { sdk__::typed::Encode::encode(x1__, s__); } } } }
impl sdk__::typed::FromValid for TimeInfoResponse { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { match sdk__::schema::select_arm(&S__TimeInfoResponse, v__)? { 0 => ::core::option::Option::Some(Self::Unavailable(<TimeInfoResponse_Unavailable as sdk__::typed::FromValid>::from_valid(v__)?)), 1 => ::core::option::Option::Some(Self::Ok(<TimeInfoResponse_Ok as sdk__::typed::FromValid>::from_valid(v__)?)), _ => ::core::option::Option::None } } }
impl sdk__::wipe::Wipe for TimeInfoResponse { fn wipe(&mut self) { match self { Self::Unavailable(x1__) => { sdk__::wipe::Wipe::wipe(x1__); } Self::Ok(x1__) => { sdk__::wipe::Wipe::wipe(x1__); } }} }
impl sdk__::typed::Typed for TimeInfoResponse { fn schema() -> &'static sdk__::schema::Node { &S__TimeInfoResponse } }
pub static S__TimeInfoResponse: sdk__::schema::Node = sdk__::schema::Node::Choice(&I__625, &P__629);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TimeInfoResponse_Unavailable {
    pub code: Code,
    pub reason: Reason,
}
impl sdk__::typed::Encode for TimeInfoResponse_Unavailable { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 3usize); sdk__::cbor::write_text(s__, "code"); sdk__::typed::Encode::encode(&self.code, s__); sdk__::cbor::write_text(s__, "reason"); sdk__::typed::Encode::encode(&self.reason, s__); sdk__::cbor::write_text(s__, "status"); sdk__::cbor::write_text(s__, "unavailable");  } }
impl sdk__::typed::FromValid for TimeInfoResponse_Unavailable { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { code: <Code as sdk__::typed::FromValid>::from_valid(v__.get("code")?)?, reason: <Reason as sdk__::typed::FromValid>::from_valid(v__.get("reason")?)?, }) } }
impl sdk__::wipe::Wipe for TimeInfoResponse_Unavailable { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.code); sdk__::wipe::Wipe::wipe(&mut self.reason); } }
impl sdk__::typed::Typed for TimeInfoResponse_Unavailable { fn schema() -> &'static sdk__::schema::Node { &S__TimeInfoResponse_Unavailable } }
static S__TimeInfoResponse_Unavailable: sdk__::schema::Node = sdk__::schema::Node::Map(&F__631);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TimeInfoResponse_Ok {
    pub current_epoch: u32,
    pub current_slot: u64,
    pub eras: ::std::vec::Vec<EraTiming>,
    pub genesis_time: i64,
}
impl sdk__::typed::Encode for TimeInfoResponse_Ok { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 5usize); sdk__::cbor::write_text(s__, "eras"); { let l1__ = &self.eras; sdk__::cbor::write_array_head(s__, l1__.len()); for x1__ in l1__.iter() { sdk__::typed::Encode::encode(x1__, s__); } } sdk__::cbor::write_text(s__, "status"); sdk__::cbor::write_text(s__, "ok"); sdk__::cbor::write_text(s__, "current_slot"); sdk__::cbor::write_uint(s__, *(&self.current_slot)); sdk__::cbor::write_text(s__, "genesis_time"); sdk__::cbor::write_int(s__, *(&self.genesis_time)); sdk__::cbor::write_text(s__, "current_epoch"); sdk__::cbor::write_uint(s__, u64::from(*(&self.current_epoch)));  } }
impl sdk__::typed::FromValid for TimeInfoResponse_Ok { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { current_epoch: <u32>::try_from((v__.get("current_epoch")?).as_u64()?).ok()?, current_slot: (v__.get("current_slot")?).as_u64()?, eras: { let xs1__ = (v__.get("eras")?).as_array()?; let mut o1__: ::std::vec::Vec<EraTiming> = ::std::vec::Vec::with_capacity(xs1__.len()); for x1__ in xs1__ { o1__.push(<EraTiming as sdk__::typed::FromValid>::from_valid(x1__)?); } o1__ }, genesis_time: (v__.get("genesis_time")?).as_i64()?, }) } }
impl sdk__::wipe::Wipe for TimeInfoResponse_Ok { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.current_epoch); sdk__::wipe::Wipe::wipe(&mut self.current_slot); { let l1__ = &mut self.eras; for x1__ in l1__.iter_mut() { sdk__::wipe::Wipe::wipe(x1__); } sdk__::typed::wipe_storage(l1__); } sdk__::wipe::Wipe::wipe(&mut self.genesis_time); } }
impl sdk__::typed::Typed for TimeInfoResponse_Ok { fn schema() -> &'static sdk__::schema::Node { &S__TimeInfoResponse_Ok } }
static S__TimeInfoResponse_Ok: sdk__::schema::Node = sdk__::schema::Node::Map(&F__634);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TransactionData {
    pub fork_digest: [u8; 32],
    pub ops: ::std::vec::Vec<SignedOp>,
}
impl sdk__::typed::Encode for TransactionData { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 2usize); sdk__::cbor::write_text(s__, "ops"); { let l1__ = &self.ops; sdk__::cbor::write_array_head(s__, l1__.len()); for x1__ in l1__.iter() { sdk__::typed::Encode::encode(x1__, s__); } } sdk__::cbor::write_text(s__, "fork_digest"); sdk__::cbor::write_bytes(s__, &self.fork_digest);  } }
impl sdk__::typed::FromValid for TransactionData { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { fork_digest: <[u8; 32]>::try_from((v__.get("fork_digest")?).as_bytes()?).ok()?, ops: { let xs1__ = (v__.get("ops")?).as_array()?; let mut o1__: ::std::vec::Vec<SignedOp> = ::std::vec::Vec::with_capacity(xs1__.len()); for x1__ in xs1__ { o1__.push(<SignedOp as sdk__::typed::FromValid>::from_valid(x1__)?); } o1__ }, }) } }
impl sdk__::wipe::Wipe for TransactionData { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.fork_digest); { let l1__ = &mut self.ops; for x1__ in l1__.iter_mut() { sdk__::wipe::Wipe::wipe(x1__); } sdk__::typed::wipe_storage(l1__); } } }
impl sdk__::typed::Typed for TransactionData { fn schema() -> &'static sdk__::schema::Node { &S__TransactionData } }
pub static S__TransactionData: sdk__::schema::Node = sdk__::schema::Node::Map(&F__637);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TransactionRequest {
    pub hash: Hash,
}
impl sdk__::typed::Encode for TransactionRequest { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 1usize); sdk__::cbor::write_text(s__, "hash"); sdk__::typed::Encode::encode(&self.hash, s__);  } }
impl sdk__::typed::FromValid for TransactionRequest { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { hash: <Hash as sdk__::typed::FromValid>::from_valid(v__.get("hash")?)?, }) } }
impl sdk__::wipe::Wipe for TransactionRequest { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.hash); } }
impl sdk__::typed::Typed for TransactionRequest { fn schema() -> &'static sdk__::schema::Node { &S__TransactionRequest } }
pub static S__TransactionRequest: sdk__::schema::Node = sdk__::schema::Node::Map(&F__638);
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TransactionResponse {
    NotFound(TransactionResponse_NotFound),
    Ok(TransactionResponse_Ok),
    Unavailable(TransactionResponse_Unavailable),
}
impl sdk__::typed::Encode for TransactionResponse { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { match self { Self::NotFound(x1__) => { sdk__::typed::Encode::encode(x1__, s__); } Self::Ok(x1__) => { sdk__::typed::Encode::encode(x1__, s__); } Self::Unavailable(x1__) => { sdk__::typed::Encode::encode(x1__, s__); } } } }
impl sdk__::typed::FromValid for TransactionResponse { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { match sdk__::schema::select_arm(&S__TransactionResponse, v__)? { 0 => ::core::option::Option::Some(Self::NotFound(<TransactionResponse_NotFound as sdk__::typed::FromValid>::from_valid(v__)?)), 1 => ::core::option::Option::Some(Self::Ok(<TransactionResponse_Ok as sdk__::typed::FromValid>::from_valid(v__)?)), 2 => ::core::option::Option::Some(Self::Unavailable(<TransactionResponse_Unavailable as sdk__::typed::FromValid>::from_valid(v__)?)), _ => ::core::option::Option::None } } }
impl sdk__::wipe::Wipe for TransactionResponse { fn wipe(&mut self) { match self { Self::NotFound(x1__) => { sdk__::wipe::Wipe::wipe(x1__); } Self::Ok(x1__) => { sdk__::wipe::Wipe::wipe(x1__); } Self::Unavailable(x1__) => { sdk__::wipe::Wipe::wipe(x1__); } }} }
impl sdk__::typed::Typed for TransactionResponse { fn schema() -> &'static sdk__::schema::Node { &S__TransactionResponse } }
pub static S__TransactionResponse: sdk__::schema::Node = sdk__::schema::Node::Choice(&I__639, &P__646);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TransactionResponse_NotFound {
}
impl sdk__::typed::Encode for TransactionResponse_NotFound { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 1usize); sdk__::cbor::write_text(s__, "status"); sdk__::cbor::write_text(s__, "not-found");  } }
impl sdk__::typed::FromValid for TransactionResponse_NotFound { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { }) } }
impl sdk__::wipe::Wipe for TransactionResponse_NotFound { fn wipe(&mut self) { } }
impl sdk__::typed::Typed for TransactionResponse_NotFound { fn schema() -> &'static sdk__::schema::Node { &S__TransactionResponse_NotFound } }
static S__TransactionResponse_NotFound: sdk__::schema::Node = sdk__::schema::Node::Map(&F__648);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TransactionResponse_Ok {
    pub transaction: TransactionData,
}
impl sdk__::typed::Encode for TransactionResponse_Ok { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 2usize); sdk__::cbor::write_text(s__, "status"); sdk__::cbor::write_text(s__, "ok"); sdk__::cbor::write_text(s__, "transaction"); sdk__::typed::Encode::encode(&self.transaction, s__);  } }
impl sdk__::typed::FromValid for TransactionResponse_Ok { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { transaction: <TransactionData as sdk__::typed::FromValid>::from_valid(v__.get("transaction")?)?, }) } }
impl sdk__::wipe::Wipe for TransactionResponse_Ok { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.transaction); } }
impl sdk__::typed::Typed for TransactionResponse_Ok { fn schema() -> &'static sdk__::schema::Node { &S__TransactionResponse_Ok } }
static S__TransactionResponse_Ok: sdk__::schema::Node = sdk__::schema::Node::Map(&F__650);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TransactionResponse_Unavailable {
    pub code: Code,
    pub reason: Reason,
}
impl sdk__::typed::Encode for TransactionResponse_Unavailable { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 3usize); sdk__::cbor::write_text(s__, "code"); sdk__::typed::Encode::encode(&self.code, s__); sdk__::cbor::write_text(s__, "reason"); sdk__::typed::Encode::encode(&self.reason, s__); sdk__::cbor::write_text(s__, "status"); sdk__::cbor::write_text(s__, "unavailable");  } }
impl sdk__::typed::FromValid for TransactionResponse_Unavailable { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { code: <Code as sdk__::typed::FromValid>::from_valid(v__.get("code")?)?, reason: <Reason as sdk__::typed::FromValid>::from_valid(v__.get("reason")?)?, }) } }
impl sdk__::wipe::Wipe for TransactionResponse_Unavailable { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.code); sdk__::wipe::Wipe::wipe(&mut self.reason); } }
impl sdk__::typed::Typed for TransactionResponse_Unavailable { fn schema() -> &'static sdk__::schema::Node { &S__TransactionResponse_Unavailable } }
static S__TransactionResponse_Unavailable: sdk__::schema::Node = sdk__::schema::Node::Map(&F__652);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TransferFundsRequest {
    pub amount: u64,
    pub change_public_key: Key,
    pub funding_public_keys: ::std::vec::Vec<Key>,
    pub recipient_public_key: Key,
    pub request_id: RequestId,
    pub tip: ::core::option::Option<HeaderId>,
}
impl sdk__::typed::Encode for TransferFundsRequest { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 5usize + usize::from(self.tip.is_some())); if let ::core::option::Option::Some(x1__) = &self.tip { sdk__::cbor::write_text(s__, "tip"); sdk__::typed::Encode::encode(x1__, s__); } sdk__::cbor::write_text(s__, "amount"); sdk__::cbor::write_uint(s__, *(&self.amount)); sdk__::cbor::write_text(s__, "request_id"); sdk__::typed::Encode::encode(&self.request_id, s__); sdk__::cbor::write_text(s__, "change_public_key"); sdk__::typed::Encode::encode(&self.change_public_key, s__); sdk__::cbor::write_text(s__, "funding_public_keys"); { let l1__ = &self.funding_public_keys; sdk__::cbor::write_array_head(s__, l1__.len()); for x1__ in l1__.iter() { sdk__::typed::Encode::encode(x1__, s__); } } sdk__::cbor::write_text(s__, "recipient_public_key"); sdk__::typed::Encode::encode(&self.recipient_public_key, s__);  } }
impl sdk__::typed::FromValid for TransferFundsRequest { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { amount: (v__.get("amount")?).as_u64()?, change_public_key: <Key as sdk__::typed::FromValid>::from_valid(v__.get("change_public_key")?)?, funding_public_keys: { let xs1__ = (v__.get("funding_public_keys")?).as_array()?; let mut o1__: ::std::vec::Vec<Key> = ::std::vec::Vec::with_capacity(xs1__.len()); for x1__ in xs1__ { o1__.push(<Key as sdk__::typed::FromValid>::from_valid(x1__)?); } o1__ }, recipient_public_key: <Key as sdk__::typed::FromValid>::from_valid(v__.get("recipient_public_key")?)?, request_id: <RequestId as sdk__::typed::FromValid>::from_valid(v__.get("request_id")?)?, tip: match v__.get("tip") { ::core::option::Option::Some(x1__) => ::core::option::Option::Some(<HeaderId as sdk__::typed::FromValid>::from_valid(x1__)?), ::core::option::Option::None => ::core::option::Option::None }, }) } }
impl sdk__::wipe::Wipe for TransferFundsRequest { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.amount); sdk__::wipe::Wipe::wipe(&mut self.change_public_key); { let l1__ = &mut self.funding_public_keys; for x1__ in l1__.iter_mut() { sdk__::wipe::Wipe::wipe(x1__); } sdk__::typed::wipe_storage(l1__); } sdk__::wipe::Wipe::wipe(&mut self.recipient_public_key); sdk__::wipe::Wipe::wipe(&mut self.request_id); if let ::core::option::Option::Some(x1__) = &mut self.tip { sdk__::wipe::Wipe::wipe(x1__); } self.tip = ::core::option::Option::None; } }
impl sdk__::typed::Typed for TransferFundsRequest { fn schema() -> &'static sdk__::schema::Node { &S__TransferFundsRequest } }
pub static S__TransferFundsRequest: sdk__::schema::Node = sdk__::schema::Node::Map(&F__654);
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TransferFundsResponse {
    Submitted(TransferFundsResponse_Submitted),
    Unavailable(TransferFundsResponse_Unavailable),
}
impl sdk__::typed::Encode for TransferFundsResponse { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { match self { Self::Submitted(x1__) => { sdk__::typed::Encode::encode(x1__, s__); } Self::Unavailable(x1__) => { sdk__::typed::Encode::encode(x1__, s__); } } } }
impl sdk__::typed::FromValid for TransferFundsResponse { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { match sdk__::schema::select_arm(&S__TransferFundsResponse, v__)? { 0 => ::core::option::Option::Some(Self::Submitted(<TransferFundsResponse_Submitted as sdk__::typed::FromValid>::from_valid(v__)?)), 1 => ::core::option::Option::Some(Self::Unavailable(<TransferFundsResponse_Unavailable as sdk__::typed::FromValid>::from_valid(v__)?)), _ => ::core::option::Option::None } } }
impl sdk__::wipe::Wipe for TransferFundsResponse { fn wipe(&mut self) { match self { Self::Submitted(x1__) => { sdk__::wipe::Wipe::wipe(x1__); } Self::Unavailable(x1__) => { sdk__::wipe::Wipe::wipe(x1__); } }} }
impl sdk__::typed::Typed for TransferFundsResponse { fn schema() -> &'static sdk__::schema::Node { &S__TransferFundsResponse } }
pub static S__TransferFundsResponse: sdk__::schema::Node = sdk__::schema::Node::Choice(&I__655, &P__659);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TransferFundsResponse_Submitted {
    pub tx_hash: Hash,
}
impl sdk__::typed::Encode for TransferFundsResponse_Submitted { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 2usize); sdk__::cbor::write_text(s__, "status"); sdk__::cbor::write_text(s__, "submitted"); sdk__::cbor::write_text(s__, "tx_hash"); sdk__::typed::Encode::encode(&self.tx_hash, s__);  } }
impl sdk__::typed::FromValid for TransferFundsResponse_Submitted { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { tx_hash: <Hash as sdk__::typed::FromValid>::from_valid(v__.get("tx_hash")?)?, }) } }
impl sdk__::wipe::Wipe for TransferFundsResponse_Submitted { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.tx_hash); } }
impl sdk__::typed::Typed for TransferFundsResponse_Submitted { fn schema() -> &'static sdk__::schema::Node { &S__TransferFundsResponse_Submitted } }
static S__TransferFundsResponse_Submitted: sdk__::schema::Node = sdk__::schema::Node::Map(&F__661);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TransferFundsResponse_Unavailable {
    pub code: Code,
    pub reason: Reason,
}
impl sdk__::typed::Encode for TransferFundsResponse_Unavailable { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 3usize); sdk__::cbor::write_text(s__, "code"); sdk__::typed::Encode::encode(&self.code, s__); sdk__::cbor::write_text(s__, "reason"); sdk__::typed::Encode::encode(&self.reason, s__); sdk__::cbor::write_text(s__, "status"); sdk__::cbor::write_text(s__, "unavailable");  } }
impl sdk__::typed::FromValid for TransferFundsResponse_Unavailable { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { code: <Code as sdk__::typed::FromValid>::from_valid(v__.get("code")?)?, reason: <Reason as sdk__::typed::FromValid>::from_valid(v__.get("reason")?)?, }) } }
impl sdk__::wipe::Wipe for TransferFundsResponse_Unavailable { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.code); sdk__::wipe::Wipe::wipe(&mut self.reason); } }
impl sdk__::typed::Typed for TransferFundsResponse_Unavailable { fn schema() -> &'static sdk__::schema::Node { &S__TransferFundsResponse_Unavailable } }
static S__TransferFundsResponse_Unavailable: sdk__::schema::Node = sdk__::schema::Node::Map(&F__663);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TransferOp {
    pub inputs: ::std::vec::Vec<NoteId>,
    pub outputs: ::std::vec::Vec<Note>,
}
impl sdk__::typed::Encode for TransferOp { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 3usize); sdk__::cbor::write_text(s__, "kind"); sdk__::cbor::write_text(s__, "transfer"); sdk__::cbor::write_text(s__, "inputs"); { let l1__ = &self.inputs; sdk__::cbor::write_array_head(s__, l1__.len()); for x1__ in l1__.iter() { sdk__::typed::Encode::encode(x1__, s__); } } sdk__::cbor::write_text(s__, "outputs"); { let l1__ = &self.outputs; sdk__::cbor::write_array_head(s__, l1__.len()); for x1__ in l1__.iter() { sdk__::typed::Encode::encode(x1__, s__); } }  } }
impl sdk__::typed::FromValid for TransferOp { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { inputs: { let xs1__ = (v__.get("inputs")?).as_array()?; let mut o1__: ::std::vec::Vec<NoteId> = ::std::vec::Vec::with_capacity(xs1__.len()); for x1__ in xs1__ { o1__.push(<NoteId as sdk__::typed::FromValid>::from_valid(x1__)?); } o1__ }, outputs: { let xs1__ = (v__.get("outputs")?).as_array()?; let mut o1__: ::std::vec::Vec<Note> = ::std::vec::Vec::with_capacity(xs1__.len()); for x1__ in xs1__ { o1__.push(<Note as sdk__::typed::FromValid>::from_valid(x1__)?); } o1__ }, }) } }
impl sdk__::wipe::Wipe for TransferOp { fn wipe(&mut self) { { let l1__ = &mut self.inputs; for x1__ in l1__.iter_mut() { sdk__::wipe::Wipe::wipe(x1__); } sdk__::typed::wipe_storage(l1__); } { let l1__ = &mut self.outputs; for x1__ in l1__.iter_mut() { sdk__::wipe::Wipe::wipe(x1__); } sdk__::typed::wipe_storage(l1__); } } }
impl sdk__::typed::Typed for TransferOp { fn schema() -> &'static sdk__::schema::Node { &S__TransferOp } }
pub static S__TransferOp: sdk__::schema::Node = sdk__::schema::Node::Map(&F__667);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Uncle {
    pub header: Header,
    pub signature: Signature,
}
impl sdk__::typed::Encode for Uncle { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 2usize); sdk__::cbor::write_text(s__, "header"); sdk__::typed::Encode::encode(&self.header, s__); sdk__::cbor::write_text(s__, "signature"); sdk__::typed::Encode::encode(&self.signature, s__);  } }
impl sdk__::typed::FromValid for Uncle { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { header: <Header as sdk__::typed::FromValid>::from_valid(v__.get("header")?)?, signature: <Signature as sdk__::typed::FromValid>::from_valid(v__.get("signature")?)?, }) } }
impl sdk__::wipe::Wipe for Uncle { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.header); sdk__::wipe::Wipe::wipe(&mut self.signature); } }
impl sdk__::typed::Typed for Uncle { fn schema() -> &'static sdk__::schema::Node { &S__Uncle } }
pub static S__Uncle: sdk__::schema::Node = sdk__::schema::Node::Map(&F__668);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Utxo {
    pub note: Note,
    pub op_id: Hash,
    pub output_index: u64,
}
impl sdk__::typed::Encode for Utxo { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 3usize); sdk__::cbor::write_text(s__, "note"); sdk__::typed::Encode::encode(&self.note, s__); sdk__::cbor::write_text(s__, "op_id"); sdk__::typed::Encode::encode(&self.op_id, s__); sdk__::cbor::write_text(s__, "output_index"); sdk__::cbor::write_uint(s__, *(&self.output_index));  } }
impl sdk__::typed::FromValid for Utxo { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { note: <Note as sdk__::typed::FromValid>::from_valid(v__.get("note")?)?, op_id: <Hash as sdk__::typed::FromValid>::from_valid(v__.get("op_id")?)?, output_index: (v__.get("output_index")?).as_u64()?, }) } }
impl sdk__::wipe::Wipe for Utxo { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.note); sdk__::wipe::Wipe::wipe(&mut self.op_id); sdk__::wipe::Wipe::wipe(&mut self.output_index); } }
impl sdk__::typed::Typed for Utxo { fn schema() -> &'static sdk__::schema::Node { &S__Utxo } }
pub static S__Utxo: sdk__::schema::Node = sdk__::schema::Node::Map(&F__669);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WalletFundTxRequest {
    pub change_public_key: Key,
    pub funding_public_keys: ::std::vec::Vec<Key>,
    pub max_tx_fee: u64,
    pub ops: ::std::vec::Vec<Op>,
    pub priority_fee_percent: ::core::option::Option<u64>,
    pub tip: ::core::option::Option<HeaderId>,
}
impl sdk__::typed::Encode for WalletFundTxRequest { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 4usize + usize::from(self.priority_fee_percent.is_some()) + usize::from(self.tip.is_some())); sdk__::cbor::write_text(s__, "ops"); { let l1__ = &self.ops; sdk__::cbor::write_array_head(s__, l1__.len()); for x1__ in l1__.iter() { sdk__::typed::Encode::encode(x1__, s__); } } if let ::core::option::Option::Some(x1__) = &self.tip { sdk__::cbor::write_text(s__, "tip"); sdk__::typed::Encode::encode(x1__, s__); } sdk__::cbor::write_text(s__, "max_tx_fee"); sdk__::cbor::write_uint(s__, *(&self.max_tx_fee)); sdk__::cbor::write_text(s__, "change_public_key"); sdk__::typed::Encode::encode(&self.change_public_key, s__); sdk__::cbor::write_text(s__, "funding_public_keys"); { let l1__ = &self.funding_public_keys; sdk__::cbor::write_array_head(s__, l1__.len()); for x1__ in l1__.iter() { sdk__::typed::Encode::encode(x1__, s__); } } if let ::core::option::Option::Some(x1__) = &self.priority_fee_percent { sdk__::cbor::write_text(s__, "priority_fee_percent"); sdk__::cbor::write_uint(s__, *(x1__)); }  } }
impl sdk__::typed::FromValid for WalletFundTxRequest { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { change_public_key: <Key as sdk__::typed::FromValid>::from_valid(v__.get("change_public_key")?)?, funding_public_keys: { let xs1__ = (v__.get("funding_public_keys")?).as_array()?; let mut o1__: ::std::vec::Vec<Key> = ::std::vec::Vec::with_capacity(xs1__.len()); for x1__ in xs1__ { o1__.push(<Key as sdk__::typed::FromValid>::from_valid(x1__)?); } o1__ }, max_tx_fee: (v__.get("max_tx_fee")?).as_u64()?, ops: { let xs1__ = (v__.get("ops")?).as_array()?; let mut o1__: ::std::vec::Vec<Op> = ::std::vec::Vec::with_capacity(xs1__.len()); for x1__ in xs1__ { o1__.push(<Op as sdk__::typed::FromValid>::from_valid(x1__)?); } o1__ }, priority_fee_percent: match v__.get("priority_fee_percent") { ::core::option::Option::Some(x1__) => ::core::option::Option::Some((x1__).as_u64()?), ::core::option::Option::None => ::core::option::Option::None }, tip: match v__.get("tip") { ::core::option::Option::Some(x1__) => ::core::option::Option::Some(<HeaderId as sdk__::typed::FromValid>::from_valid(x1__)?), ::core::option::Option::None => ::core::option::Option::None }, }) } }
impl sdk__::wipe::Wipe for WalletFundTxRequest { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.change_public_key); { let l1__ = &mut self.funding_public_keys; for x1__ in l1__.iter_mut() { sdk__::wipe::Wipe::wipe(x1__); } sdk__::typed::wipe_storage(l1__); } sdk__::wipe::Wipe::wipe(&mut self.max_tx_fee); { let l1__ = &mut self.ops; for x1__ in l1__.iter_mut() { sdk__::wipe::Wipe::wipe(x1__); } sdk__::typed::wipe_storage(l1__); } if let ::core::option::Option::Some(x1__) = &mut self.priority_fee_percent { sdk__::wipe::Wipe::wipe(x1__); } self.priority_fee_percent = ::core::option::Option::None; if let ::core::option::Option::Some(x1__) = &mut self.tip { sdk__::wipe::Wipe::wipe(x1__); } self.tip = ::core::option::Option::None; } }
impl sdk__::typed::Typed for WalletFundTxRequest { fn schema() -> &'static sdk__::schema::Node { &S__WalletFundTxRequest } }
pub static S__WalletFundTxRequest: sdk__::schema::Node = sdk__::schema::Node::Map(&F__672);
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum WalletFundTxResponse {
    Unavailable(WalletFundTxResponse_Unavailable),
    Ok(WalletFundTxResponse_Ok),
}
impl sdk__::typed::Encode for WalletFundTxResponse { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { match self { Self::Unavailable(x1__) => { sdk__::typed::Encode::encode(x1__, s__); } Self::Ok(x1__) => { sdk__::typed::Encode::encode(x1__, s__); } } } }
impl sdk__::typed::FromValid for WalletFundTxResponse { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { match sdk__::schema::select_arm(&S__WalletFundTxResponse, v__)? { 0 => ::core::option::Option::Some(Self::Unavailable(<WalletFundTxResponse_Unavailable as sdk__::typed::FromValid>::from_valid(v__)?)), 1 => ::core::option::Option::Some(Self::Ok(<WalletFundTxResponse_Ok as sdk__::typed::FromValid>::from_valid(v__)?)), _ => ::core::option::Option::None } } }
impl sdk__::wipe::Wipe for WalletFundTxResponse { fn wipe(&mut self) { match self { Self::Unavailable(x1__) => { sdk__::wipe::Wipe::wipe(x1__); } Self::Ok(x1__) => { sdk__::wipe::Wipe::wipe(x1__); } }} }
impl sdk__::typed::Typed for WalletFundTxResponse { fn schema() -> &'static sdk__::schema::Node { &S__WalletFundTxResponse } }
pub static S__WalletFundTxResponse: sdk__::schema::Node = sdk__::schema::Node::Choice(&I__673, &P__677);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WalletFundTxResponse_Unavailable {
    pub code: Code,
    pub reason: Reason,
}
impl sdk__::typed::Encode for WalletFundTxResponse_Unavailable { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 3usize); sdk__::cbor::write_text(s__, "code"); sdk__::typed::Encode::encode(&self.code, s__); sdk__::cbor::write_text(s__, "reason"); sdk__::typed::Encode::encode(&self.reason, s__); sdk__::cbor::write_text(s__, "status"); sdk__::cbor::write_text(s__, "unavailable");  } }
impl sdk__::typed::FromValid for WalletFundTxResponse_Unavailable { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { code: <Code as sdk__::typed::FromValid>::from_valid(v__.get("code")?)?, reason: <Reason as sdk__::typed::FromValid>::from_valid(v__.get("reason")?)?, }) } }
impl sdk__::wipe::Wipe for WalletFundTxResponse_Unavailable { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.code); sdk__::wipe::Wipe::wipe(&mut self.reason); } }
impl sdk__::typed::Typed for WalletFundTxResponse_Unavailable { fn schema() -> &'static sdk__::schema::Node { &S__WalletFundTxResponse_Unavailable } }
static S__WalletFundTxResponse_Unavailable: sdk__::schema::Node = sdk__::schema::Node::Map(&F__679);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WalletFundTxResponse_Ok {
    pub fork_digest: [u8; 32],
    pub ops: ::std::vec::Vec<Op>,
    pub tip: HeaderId,
    pub transfer_proof: ::core::option::Option<OpProof>,
}
impl sdk__::typed::Encode for WalletFundTxResponse_Ok { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 4usize + usize::from(self.transfer_proof.is_some())); sdk__::cbor::write_text(s__, "ops"); { let l1__ = &self.ops; sdk__::cbor::write_array_head(s__, l1__.len()); for x1__ in l1__.iter() { sdk__::typed::Encode::encode(x1__, s__); } } sdk__::cbor::write_text(s__, "tip"); sdk__::typed::Encode::encode(&self.tip, s__); sdk__::cbor::write_text(s__, "status"); sdk__::cbor::write_text(s__, "ok"); sdk__::cbor::write_text(s__, "fork_digest"); sdk__::cbor::write_bytes(s__, &self.fork_digest); if let ::core::option::Option::Some(x1__) = &self.transfer_proof { sdk__::cbor::write_text(s__, "transfer_proof"); sdk__::typed::Encode::encode(x1__, s__); }  } }
impl sdk__::typed::FromValid for WalletFundTxResponse_Ok { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { fork_digest: <[u8; 32]>::try_from((v__.get("fork_digest")?).as_bytes()?).ok()?, ops: { let xs1__ = (v__.get("ops")?).as_array()?; let mut o1__: ::std::vec::Vec<Op> = ::std::vec::Vec::with_capacity(xs1__.len()); for x1__ in xs1__ { o1__.push(<Op as sdk__::typed::FromValid>::from_valid(x1__)?); } o1__ }, tip: <HeaderId as sdk__::typed::FromValid>::from_valid(v__.get("tip")?)?, transfer_proof: match v__.get("transfer_proof") { ::core::option::Option::Some(x1__) => ::core::option::Option::Some(<OpProof as sdk__::typed::FromValid>::from_valid(x1__)?), ::core::option::Option::None => ::core::option::Option::None }, }) } }
impl sdk__::wipe::Wipe for WalletFundTxResponse_Ok { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.fork_digest); { let l1__ = &mut self.ops; for x1__ in l1__.iter_mut() { sdk__::wipe::Wipe::wipe(x1__); } sdk__::typed::wipe_storage(l1__); } sdk__::wipe::Wipe::wipe(&mut self.tip); if let ::core::option::Option::Some(x1__) = &mut self.transfer_proof { sdk__::wipe::Wipe::wipe(x1__); } self.transfer_proof = ::core::option::Option::None; } }
impl sdk__::typed::Typed for WalletFundTxResponse_Ok { fn schema() -> &'static sdk__::schema::Node { &S__WalletFundTxResponse_Ok } }
static S__WalletFundTxResponse_Ok: sdk__::schema::Node = sdk__::schema::Node::Map(&F__683);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WalletNote {
    pub id: NoteId,
    pub value: u64,
}
impl sdk__::typed::Encode for WalletNote { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 2usize); sdk__::cbor::write_text(s__, "id"); sdk__::typed::Encode::encode(&self.id, s__); sdk__::cbor::write_text(s__, "value"); sdk__::cbor::write_uint(s__, *(&self.value));  } }
impl sdk__::typed::FromValid for WalletNote { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { id: <NoteId as sdk__::typed::FromValid>::from_valid(v__.get("id")?)?, value: (v__.get("value")?).as_u64()?, }) } }
impl sdk__::wipe::Wipe for WalletNote { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.id); sdk__::wipe::Wipe::wipe(&mut self.value); } }
impl sdk__::typed::Typed for WalletNote { fn schema() -> &'static sdk__::schema::Node { &S__WalletNote } }
pub static S__WalletNote: sdk__::schema::Node = sdk__::schema::Node::Map(&F__684);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WalletNotesRequest {
    pub address: Key,
    pub tip: ::core::option::Option<HeaderId>,
}
impl sdk__::typed::Encode for WalletNotesRequest { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 1usize + usize::from(self.tip.is_some())); if let ::core::option::Option::Some(x1__) = &self.tip { sdk__::cbor::write_text(s__, "tip"); sdk__::typed::Encode::encode(x1__, s__); } sdk__::cbor::write_text(s__, "address"); sdk__::typed::Encode::encode(&self.address, s__);  } }
impl sdk__::typed::FromValid for WalletNotesRequest { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { address: <Key as sdk__::typed::FromValid>::from_valid(v__.get("address")?)?, tip: match v__.get("tip") { ::core::option::Option::Some(x1__) => ::core::option::Option::Some(<HeaderId as sdk__::typed::FromValid>::from_valid(x1__)?), ::core::option::Option::None => ::core::option::Option::None }, }) } }
impl sdk__::wipe::Wipe for WalletNotesRequest { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.address); if let ::core::option::Option::Some(x1__) = &mut self.tip { sdk__::wipe::Wipe::wipe(x1__); } self.tip = ::core::option::Option::None; } }
impl sdk__::typed::Typed for WalletNotesRequest { fn schema() -> &'static sdk__::schema::Node { &S__WalletNotesRequest } }
pub static S__WalletNotesRequest: sdk__::schema::Node = sdk__::schema::Node::Map(&F__685);
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum WalletNotesResponse {
    NotFound(WalletNotesResponse_NotFound),
    Unavailable(WalletNotesResponse_Unavailable),
    Ok(WalletNotesResponse_Ok),
}
impl sdk__::typed::Encode for WalletNotesResponse { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { match self { Self::NotFound(x1__) => { sdk__::typed::Encode::encode(x1__, s__); } Self::Unavailable(x1__) => { sdk__::typed::Encode::encode(x1__, s__); } Self::Ok(x1__) => { sdk__::typed::Encode::encode(x1__, s__); } } } }
impl sdk__::typed::FromValid for WalletNotesResponse { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { match sdk__::schema::select_arm(&S__WalletNotesResponse, v__)? { 0 => ::core::option::Option::Some(Self::NotFound(<WalletNotesResponse_NotFound as sdk__::typed::FromValid>::from_valid(v__)?)), 1 => ::core::option::Option::Some(Self::Unavailable(<WalletNotesResponse_Unavailable as sdk__::typed::FromValid>::from_valid(v__)?)), 2 => ::core::option::Option::Some(Self::Ok(<WalletNotesResponse_Ok as sdk__::typed::FromValid>::from_valid(v__)?)), _ => ::core::option::Option::None } } }
impl sdk__::wipe::Wipe for WalletNotesResponse { fn wipe(&mut self) { match self { Self::NotFound(x1__) => { sdk__::wipe::Wipe::wipe(x1__); } Self::Unavailable(x1__) => { sdk__::wipe::Wipe::wipe(x1__); } Self::Ok(x1__) => { sdk__::wipe::Wipe::wipe(x1__); } }} }
impl sdk__::typed::Typed for WalletNotesResponse { fn schema() -> &'static sdk__::schema::Node { &S__WalletNotesResponse } }
pub static S__WalletNotesResponse: sdk__::schema::Node = sdk__::schema::Node::Choice(&I__686, &P__693);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WalletNotesResponse_NotFound {
}
impl sdk__::typed::Encode for WalletNotesResponse_NotFound { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 1usize); sdk__::cbor::write_text(s__, "status"); sdk__::cbor::write_text(s__, "not-found");  } }
impl sdk__::typed::FromValid for WalletNotesResponse_NotFound { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { }) } }
impl sdk__::wipe::Wipe for WalletNotesResponse_NotFound { fn wipe(&mut self) { } }
impl sdk__::typed::Typed for WalletNotesResponse_NotFound { fn schema() -> &'static sdk__::schema::Node { &S__WalletNotesResponse_NotFound } }
static S__WalletNotesResponse_NotFound: sdk__::schema::Node = sdk__::schema::Node::Map(&F__695);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WalletNotesResponse_Unavailable {
    pub code: Code,
    pub reason: Reason,
}
impl sdk__::typed::Encode for WalletNotesResponse_Unavailable { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 3usize); sdk__::cbor::write_text(s__, "code"); sdk__::typed::Encode::encode(&self.code, s__); sdk__::cbor::write_text(s__, "reason"); sdk__::typed::Encode::encode(&self.reason, s__); sdk__::cbor::write_text(s__, "status"); sdk__::cbor::write_text(s__, "unavailable");  } }
impl sdk__::typed::FromValid for WalletNotesResponse_Unavailable { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { code: <Code as sdk__::typed::FromValid>::from_valid(v__.get("code")?)?, reason: <Reason as sdk__::typed::FromValid>::from_valid(v__.get("reason")?)?, }) } }
impl sdk__::wipe::Wipe for WalletNotesResponse_Unavailable { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.code); sdk__::wipe::Wipe::wipe(&mut self.reason); } }
impl sdk__::typed::Typed for WalletNotesResponse_Unavailable { fn schema() -> &'static sdk__::schema::Node { &S__WalletNotesResponse_Unavailable } }
static S__WalletNotesResponse_Unavailable: sdk__::schema::Node = sdk__::schema::Node::Map(&F__697);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WalletNotesResponse_Ok {
    pub notes: ::std::vec::Vec<WalletNote>,
    pub tip: HeaderId,
}
impl sdk__::typed::Encode for WalletNotesResponse_Ok { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 3usize); sdk__::cbor::write_text(s__, "tip"); sdk__::typed::Encode::encode(&self.tip, s__); sdk__::cbor::write_text(s__, "notes"); { let l1__ = &self.notes; sdk__::cbor::write_array_head(s__, l1__.len()); for x1__ in l1__.iter() { sdk__::typed::Encode::encode(x1__, s__); } } sdk__::cbor::write_text(s__, "status"); sdk__::cbor::write_text(s__, "ok");  } }
impl sdk__::typed::FromValid for WalletNotesResponse_Ok { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { notes: { let xs1__ = (v__.get("notes")?).as_array()?; let mut o1__: ::std::vec::Vec<WalletNote> = ::std::vec::Vec::with_capacity(xs1__.len()); for x1__ in xs1__ { o1__.push(<WalletNote as sdk__::typed::FromValid>::from_valid(x1__)?); } o1__ }, tip: <HeaderId as sdk__::typed::FromValid>::from_valid(v__.get("tip")?)?, }) } }
impl sdk__::wipe::Wipe for WalletNotesResponse_Ok { fn wipe(&mut self) { { let l1__ = &mut self.notes; for x1__ in l1__.iter_mut() { sdk__::wipe::Wipe::wipe(x1__); } sdk__::typed::wipe_storage(l1__); } sdk__::wipe::Wipe::wipe(&mut self.tip); } }
impl sdk__::typed::Typed for WalletNotesResponse_Ok { fn schema() -> &'static sdk__::schema::Node { &S__WalletNotesResponse_Ok } }
static S__WalletNotesResponse_Ok: sdk__::schema::Node = sdk__::schema::Node::Map(&F__700);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ZkAndEd25519Proof {
    pub ed25519_signature: Signature,
    pub zk_signature: Groth16Proof,
}
impl sdk__::typed::Encode for ZkAndEd25519Proof { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 3usize); sdk__::cbor::write_text(s__, "kind"); sdk__::cbor::write_text(s__, "zk-and-ed25519"); sdk__::cbor::write_text(s__, "zk_signature"); sdk__::typed::Encode::encode(&self.zk_signature, s__); sdk__::cbor::write_text(s__, "ed25519_signature"); sdk__::typed::Encode::encode(&self.ed25519_signature, s__);  } }
impl sdk__::typed::FromValid for ZkAndEd25519Proof { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { ed25519_signature: <Signature as sdk__::typed::FromValid>::from_valid(v__.get("ed25519_signature")?)?, zk_signature: <Groth16Proof as sdk__::typed::FromValid>::from_valid(v__.get("zk_signature")?)?, }) } }
impl sdk__::wipe::Wipe for ZkAndEd25519Proof { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.ed25519_signature); sdk__::wipe::Wipe::wipe(&mut self.zk_signature); } }
impl sdk__::typed::Typed for ZkAndEd25519Proof { fn schema() -> &'static sdk__::schema::Node { &S__ZkAndEd25519Proof } }
pub static S__ZkAndEd25519Proof: sdk__::schema::Node = sdk__::schema::Node::Map(&F__702);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ZkProof {
    pub signature: Groth16Proof,
}
impl sdk__::typed::Encode for ZkProof { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 2usize); sdk__::cbor::write_text(s__, "kind"); sdk__::cbor::write_text(s__, "zk"); sdk__::cbor::write_text(s__, "signature"); sdk__::typed::Encode::encode(&self.signature, s__);  } }
impl sdk__::typed::FromValid for ZkProof { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { signature: <Groth16Proof as sdk__::typed::FromValid>::from_valid(v__.get("signature")?)?, }) } }
impl sdk__::wipe::Wipe for ZkProof { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.signature); } }
impl sdk__::typed::Typed for ZkProof { fn schema() -> &'static sdk__::schema::Node { &S__ZkProof } }
pub static S__ZkProof: sdk__::schema::Node = sdk__::schema::Node::Map(&F__704);
static F__1: [sdk__::schema::Field; 2] = [sdk__::schema::Field { name: "key_type", optional: false, node: &S__KeyType }, sdk__::schema::Field { name: "title", optional: false, node: &S__KeyTitle }];
static I__2: [&sdk__::schema::Node; 2] = [&S__AddPlacedKeyResponse_Unavailable, &S__AddPlacedKeyResponse_NextStartOk];
static P__3: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(0);
static P__4: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(1);
static B__5: [sdk__::schema::Branch; 4] = [sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Absent, next: ::core::option::Option::Some(&P__3) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Literal(sdk__::schema::Literal::Text("next-start")), next: ::core::option::Option::Some(&P__4) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Other, next: ::core::option::Option::None }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::NotApplicable, next: ::core::option::Option::None }];
static P__6: sdk__::schema::Plan = sdk__::schema::Plan::Test(sdk__::schema::Test::FieldLiteral, "applies", &B__5);
static N__7: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("unavailable"));
static F__8: [sdk__::schema::Field; 3] = [sdk__::schema::Field { name: "code", optional: false, node: &S__Code }, sdk__::schema::Field { name: "reason", optional: false, node: &S__Reason }, sdk__::schema::Field { name: "status", optional: false, node: &N__7 }];
static N__9: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("next-start"));
static N__10: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("ok"));
static F__11: [sdk__::schema::Field; 4] = [sdk__::schema::Field { name: "applies", optional: false, node: &N__9 }, sdk__::schema::Field { name: "public_key", optional: false, node: &S__Key }, sdk__::schema::Field { name: "status", optional: false, node: &N__10 }, sdk__::schema::Field { name: "title", optional: false, node: &S__KeyTitle }];
static F__12: [sdk__::schema::Field; 2] = [sdk__::schema::Field { name: "address", optional: false, node: &S__Key }, sdk__::schema::Field { name: "tip", optional: true, node: &S__HeaderId }];
static I__13: [&sdk__::schema::Node; 3] = [&S__BalanceResponse_NotFound, &S__BalanceResponse_Unavailable, &S__BalanceResponse_Ok];
static P__14: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(0);
static P__15: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(1);
static B__16: [sdk__::schema::Branch; 3] = [sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Absent, next: ::core::option::Option::Some(&P__14) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Other, next: ::core::option::Option::Some(&P__15) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::NotApplicable, next: ::core::option::Option::None }];
static P__17: sdk__::schema::Plan = sdk__::schema::Plan::Test(sdk__::schema::Test::FieldLiteral, "code", &B__16);
static P__18: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(2);
static B__19: [sdk__::schema::Branch; 3] = [sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Absent, next: ::core::option::Option::Some(&P__17) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Other, next: ::core::option::Option::Some(&P__18) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::NotApplicable, next: ::core::option::Option::None }];
static P__20: sdk__::schema::Plan = sdk__::schema::Plan::Test(sdk__::schema::Test::FieldLiteral, "balance", &B__19);
static N__21: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("not-found"));
static F__22: [sdk__::schema::Field; 1] = [sdk__::schema::Field { name: "status", optional: false, node: &N__21 }];
static N__23: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("unavailable"));
static F__24: [sdk__::schema::Field; 3] = [sdk__::schema::Field { name: "code", optional: false, node: &S__Code }, sdk__::schema::Field { name: "reason", optional: false, node: &S__Reason }, sdk__::schema::Field { name: "status", optional: false, node: &N__23 }];
static N__25: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("ok"));
static F__26: [sdk__::schema::Field; 3] = [sdk__::schema::Field { name: "balance", optional: false, node: &sdk__::schema::UINT64 }, sdk__::schema::Field { name: "status", optional: false, node: &N__25 }, sdk__::schema::Field { name: "tip", optional: false, node: &S__HeaderId }];
static F__27: [sdk__::schema::Field; 5] = [sdk__::schema::Field { name: "activity_epoch", optional: true, node: &sdk__::schema::UINT32 }, sdk__::schema::Field { name: "last_active_epoch", optional: false, node: &sdk__::schema::UINT32 }, sdk__::schema::Field { name: "last_fee", optional: true, node: &sdk__::schema::UINT64 }, sdk__::schema::Field { name: "proof", optional: false, node: &S__ProofState }, sdk__::schema::Field { name: "proof_reason", optional: true, node: &S__ProofReason }];
static F__28: [sdk__::schema::Field; 5] = [sdk__::schema::Field { name: "epoch", optional: false, node: &sdk__::schema::UINT32 }, sdk__::schema::Field { name: "key_nullifier", optional: false, node: &S__Hash }, sdk__::schema::Field { name: "quota_proof", optional: false, node: &S__Groth16Proof }, sdk__::schema::Field { name: "selection_randomness", optional: false, node: &S__Hash }, sdk__::schema::Field { name: "signing_key", optional: false, node: &S__Key }];
static F__29: [sdk__::schema::Field; 3] = [sdk__::schema::Field { name: "epoch_peers_healthy", optional: false, node: &sdk__::schema::UINT64 }, sdk__::schema::Field { name: "epoch_peers_total", optional: false, node: &sdk__::schema::UINT64 }, sdk__::schema::Field { name: "tokens_collected_in_current_epoch", optional: false, node: &sdk__::schema::UINT64 }];
static N__30: sdk__::schema::Node = sdk__::schema::Node::List(&S__BlendPeer);
static N__31: sdk__::schema::Node = sdk__::schema::Node::List(&S__PeerId);
static F__32: [sdk__::schema::Field; 2] = [sdk__::schema::Field { name: "current_epoch_peers", optional: false, node: &N__30 }, sdk__::schema::Field { name: "old_epoch_peers", optional: true, node: &N__31 }];
static N__33: sdk__::schema::Node = sdk__::schema::Node::Text(sdk__::schema::Size { min: 0, max: 512 });
static N__34: sdk__::schema::Node = sdk__::schema::Node::List(&N__33);
static F__35: [sdk__::schema::Field; 8] = [sdk__::schema::Field { name: "created_epoch", optional: false, node: &sdk__::schema::UINT32 }, sdk__::schema::Field { name: "first_epoch_in_snapshot", optional: false, node: &sdk__::schema::UINT32 }, sdk__::schema::Field { name: "id", optional: false, node: &S__Hash }, sdk__::schema::Field { name: "locators", optional: false, node: &N__34 }, sdk__::schema::Field { name: "locked_note_id", optional: false, node: &S__NoteId }, sdk__::schema::Field { name: "provider_id", optional: false, node: &S__Key }, sdk__::schema::Field { name: "withdraw_at", optional: true, node: &sdk__::schema::UINT32 }, sdk__::schema::Field { name: "zk_id", optional: false, node: &S__Key }];
static F__36: [sdk__::schema::Field; 0] = [];
static I__37: [&sdk__::schema::Node; 2] = [&S__BlendInfoResponse_Unavailable, &S__BlendInfoResponse_Ok];
static P__38: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(1);
static P__39: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(0);
static B__40: [sdk__::schema::Branch; 3] = [sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Absent, next: ::core::option::Option::Some(&P__38) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Other, next: ::core::option::Option::Some(&P__39) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::NotApplicable, next: ::core::option::Option::None }];
static P__41: sdk__::schema::Plan = sdk__::schema::Plan::Test(sdk__::schema::Test::FieldLiteral, "code", &B__40);
static N__42: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("unavailable"));
static F__43: [sdk__::schema::Field; 3] = [sdk__::schema::Field { name: "code", optional: false, node: &S__Code }, sdk__::schema::Field { name: "reason", optional: false, node: &S__Reason }, sdk__::schema::Field { name: "status", optional: false, node: &N__42 }];
static N__44: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("ok"));
static F__45: [sdk__::schema::Field; 3] = [sdk__::schema::Field { name: "core", optional: true, node: &S__BlendCoreInfo }, sdk__::schema::Field { name: "node_id", optional: false, node: &S__PeerId }, sdk__::schema::Field { name: "status", optional: false, node: &N__44 }];
static N__46: sdk__::schema::Node = sdk__::schema::Node::Text(sdk__::schema::Size { min: 1, max: 512 });
static F__47: [sdk__::schema::Field; 3] = [sdk__::schema::Field { name: "locator", optional: false, node: &N__46 }, sdk__::schema::Field { name: "request_id", optional: false, node: &S__RequestId }, sdk__::schema::Field { name: "service_note_id", optional: true, node: &S__NoteId }];
static I__48: [&sdk__::schema::Node; 2] = [&S__BlendJoinAsCoreNodeResponse_Declared, &S__BlendJoinAsCoreNodeResponse_Unavailable];
static P__49: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(0);
static P__50: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(1);
static B__51: [sdk__::schema::Branch; 3] = [sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Absent, next: ::core::option::Option::Some(&P__49) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Other, next: ::core::option::Option::Some(&P__50) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::NotApplicable, next: ::core::option::Option::None }];
static P__52: sdk__::schema::Plan = sdk__::schema::Plan::Test(sdk__::schema::Test::FieldLiteral, "code", &B__51);
static N__53: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("declared"));
static F__54: [sdk__::schema::Field; 2] = [sdk__::schema::Field { name: "declaration_id", optional: false, node: &S__Hash }, sdk__::schema::Field { name: "status", optional: false, node: &N__53 }];
static N__55: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("unavailable"));
static F__56: [sdk__::schema::Field; 3] = [sdk__::schema::Field { name: "code", optional: false, node: &S__Code }, sdk__::schema::Field { name: "reason", optional: false, node: &S__Reason }, sdk__::schema::Field { name: "status", optional: false, node: &N__55 }];
static N__57: sdk__::schema::Node = sdk__::schema::Node::Text(sdk__::schema::Size { min: 1, max: 512 });
static N__58: sdk__::schema::Node = sdk__::schema::Node::List(&N__57);
static F__59: [sdk__::schema::Field; 5] = [sdk__::schema::Field { name: "declaration_id", optional: false, node: &S__Hash }, sdk__::schema::Field { name: "locators", optional: false, node: &N__58 }, sdk__::schema::Field { name: "provider_id", optional: false, node: &S__Key }, sdk__::schema::Field { name: "service_type", optional: false, node: &S__ServiceType }, sdk__::schema::Field { name: "zk_id", optional: false, node: &S__Key }];
static F__60: [sdk__::schema::Field; 2] = [sdk__::schema::Field { name: "healthy", optional: false, node: &sdk__::schema::BOOL }, sdk__::schema::Field { name: "peer_id", optional: false, node: &S__PeerId }];
static F__61: [sdk__::schema::Field; 0] = [];
static I__62: [&sdk__::schema::Node; 2] = [&S__BlendRequirementsResponse_Unavailable, &S__BlendRequirementsResponse_Ok];
static P__63: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(1);
static P__64: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(0);
static B__65: [sdk__::schema::Branch; 3] = [sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Absent, next: ::core::option::Option::Some(&P__63) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Other, next: ::core::option::Option::Some(&P__64) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::NotApplicable, next: ::core::option::Option::None }];
static P__66: sdk__::schema::Plan = sdk__::schema::Plan::Test(sdk__::schema::Test::FieldLiteral, "code", &B__65);
static N__67: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("unavailable"));
static F__68: [sdk__::schema::Field; 3] = [sdk__::schema::Field { name: "code", optional: false, node: &S__Code }, sdk__::schema::Field { name: "reason", optional: false, node: &S__Reason }, sdk__::schema::Field { name: "status", optional: false, node: &N__67 }];
static N__69: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("ok"));
static F__70: [sdk__::schema::Field; 6] = [sdk__::schema::Field { name: "declaration_activation_delay_epochs", optional: false, node: &sdk__::schema::UINT32 }, sdk__::schema::Field { name: "inactivity_timeout_epochs", optional: false, node: &sdk__::schema::UINT32 }, sdk__::schema::Field { name: "minimum_network_size_for_rewards", optional: false, node: &sdk__::schema::UINT64 }, sdk__::schema::Field { name: "minimum_stake", optional: false, node: &sdk__::schema::UINT64 }, sdk__::schema::Field { name: "status", optional: false, node: &N__69 }, sdk__::schema::Field { name: "withdrawal_unlock_delay_epochs", optional: false, node: &sdk__::schema::UINT32 }];
static F__71: [sdk__::schema::Field; 8] = [sdk__::schema::Field { name: "activity_epoch", optional: false, node: &sdk__::schema::UINT32 }, sdk__::schema::Field { name: "did_submit_proof", optional: false, node: &sdk__::schema::BOOL }, sdk__::schema::Field { name: "estimated_reward", optional: false, node: &sdk__::schema::UINT64 }, sdk__::schema::Field { name: "in_activity_epoch", optional: false, node: &sdk__::schema::BOOL }, sdk__::schema::Field { name: "is_premium", optional: false, node: &sdk__::schema::BOOL }, sdk__::schema::Field { name: "network_proofs", optional: false, node: &sdk__::schema::UINT64 }, sdk__::schema::Field { name: "network_size", optional: false, node: &sdk__::schema::UINT64 }, sdk__::schema::Field { name: "pool", optional: false, node: &sdk__::schema::UINT64 }];
static F__72: [sdk__::schema::Field; 0] = [];
static I__73: [&sdk__::schema::Node; 2] = [&S__BlendRewardsResponse_Unavailable, &S__BlendRewardsResponse_Ok];
static P__74: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(1);
static P__75: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(0);
static B__76: [sdk__::schema::Branch; 3] = [sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Absent, next: ::core::option::Option::Some(&P__74) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Other, next: ::core::option::Option::Some(&P__75) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::NotApplicable, next: ::core::option::Option::None }];
static P__77: sdk__::schema::Plan = sdk__::schema::Plan::Test(sdk__::schema::Test::FieldLiteral, "code", &B__76);
static N__78: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("unavailable"));
static F__79: [sdk__::schema::Field; 3] = [sdk__::schema::Field { name: "code", optional: false, node: &S__Code }, sdk__::schema::Field { name: "reason", optional: false, node: &S__Reason }, sdk__::schema::Field { name: "status", optional: false, node: &N__78 }];
static N__80: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("ok"));
static F__81: [sdk__::schema::Field; 3] = [sdk__::schema::Field { name: "estimate", optional: true, node: &S__BlendRewardEstimate }, sdk__::schema::Field { name: "status", optional: false, node: &N__80 }, sdk__::schema::Field { name: "zk_id", optional: false, node: &S__Key }];
static F__82: [sdk__::schema::Field; 0] = [];
static I__83: [&sdk__::schema::Node; 2] = [&S__BlendStatusResponse_Unavailable, &S__BlendStatusResponse_Ok];
static P__84: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(1);
static P__85: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(0);
static B__86: [sdk__::schema::Branch; 3] = [sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Absent, next: ::core::option::Option::Some(&P__84) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Other, next: ::core::option::Option::Some(&P__85) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::NotApplicable, next: ::core::option::Option::None }];
static P__87: sdk__::schema::Plan = sdk__::schema::Plan::Test(sdk__::schema::Test::FieldLiteral, "code", &B__86);
static N__88: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("unavailable"));
static F__89: [sdk__::schema::Field; 3] = [sdk__::schema::Field { name: "code", optional: false, node: &S__Code }, sdk__::schema::Field { name: "reason", optional: false, node: &S__Reason }, sdk__::schema::Field { name: "status", optional: false, node: &N__88 }];
static N__90: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("ok"));
static F__91: [sdk__::schema::Field; 6] = [sdk__::schema::Field { name: "activity", optional: true, node: &S__BlendActivity }, sdk__::schema::Field { name: "core", optional: true, node: &S__BlendCore }, sdk__::schema::Field { name: "current_epoch", optional: false, node: &sdk__::schema::UINT32 }, sdk__::schema::Field { name: "declaration", optional: true, node: &S__BlendDeclaration }, sdk__::schema::Field { name: "declaration_state", optional: false, node: &S__DeclarationState }, sdk__::schema::Field { name: "status", optional: false, node: &N__90 }];
static F__92: [sdk__::schema::Field; 1] = [sdk__::schema::Field { name: "request_id", optional: false, node: &S__RequestId }];
static I__93: [&sdk__::schema::Node; 2] = [&S__BlendWithdrawResponse_Unavailable, &S__BlendWithdrawResponse_Withdrawn];
static P__94: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(1);
static P__95: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(0);
static B__96: [sdk__::schema::Branch; 3] = [sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Absent, next: ::core::option::Option::Some(&P__94) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Other, next: ::core::option::Option::Some(&P__95) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::NotApplicable, next: ::core::option::Option::None }];
static P__97: sdk__::schema::Plan = sdk__::schema::Plan::Test(sdk__::schema::Test::FieldLiteral, "code", &B__96);
static N__98: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("unavailable"));
static F__99: [sdk__::schema::Field; 3] = [sdk__::schema::Field { name: "code", optional: false, node: &S__Code }, sdk__::schema::Field { name: "reason", optional: false, node: &S__Reason }, sdk__::schema::Field { name: "status", optional: false, node: &N__98 }];
static N__100: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("withdrawn"));
static F__101: [sdk__::schema::Field; 3] = [sdk__::schema::Field { name: "status", optional: false, node: &N__100 }, sdk__::schema::Field { name: "tx_hash", optional: false, node: &S__Hash }, sdk__::schema::Field { name: "unlocks_at_epoch", optional: false, node: &sdk__::schema::UINT32 }];
static N__102: sdk__::schema::Node = sdk__::schema::Node::List(&S__TransactionData);
static N__103: sdk__::schema::Node = sdk__::schema::Node::List(&S__Uncle);
static F__104: [sdk__::schema::Field; 4] = [sdk__::schema::Field { name: "header", optional: false, node: &S__Header }, sdk__::schema::Field { name: "signature", optional: false, node: &S__Signature }, sdk__::schema::Field { name: "transactions", optional: false, node: &N__102 }, sdk__::schema::Field { name: "uncles", optional: false, node: &N__103 }];
static I__105: [&sdk__::schema::Node; 5] = [&S__Deposit, &S__SdpNoteUnlocked, &S__PowRewardClaimed, &S__LeaderRewardClaimed, &S__SdpRewardDistributed];
static P__106: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(2);
static P__107: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(3);
static P__108: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(4);
static B__109: [sdk__::schema::Branch; 6] = [sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Absent, next: ::core::option::Option::None }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Literal(sdk__::schema::Literal::Text("pow-reward-claimed")), next: ::core::option::Option::Some(&P__106) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Literal(sdk__::schema::Literal::Text("leader-reward-claimed")), next: ::core::option::Option::Some(&P__107) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Literal(sdk__::schema::Literal::Text("sdp-reward-distributed")), next: ::core::option::Option::Some(&P__108) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Other, next: ::core::option::Option::None }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::NotApplicable, next: ::core::option::Option::None }];
static P__110: sdk__::schema::Plan = sdk__::schema::Plan::Test(sdk__::schema::Test::FieldLiteral, "kind", &B__109);
static P__111: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(1);
static B__112: [sdk__::schema::Branch; 3] = [sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Absent, next: ::core::option::Option::Some(&P__110) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Other, next: ::core::option::Option::Some(&P__111) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::NotApplicable, next: ::core::option::Option::None }];
static P__113: sdk__::schema::Plan = sdk__::schema::Plan::Test(sdk__::schema::Test::FieldLiteral, "declaration_id", &B__112);
static P__114: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(0);
static B__115: [sdk__::schema::Branch; 3] = [sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Absent, next: ::core::option::Option::Some(&P__113) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Other, next: ::core::option::Option::Some(&P__114) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::NotApplicable, next: ::core::option::Option::None }];
static P__116: sdk__::schema::Plan = sdk__::schema::Plan::Test(sdk__::schema::Test::FieldLiteral, "amount", &B__115);
static F__117: [sdk__::schema::Field; 1] = [sdk__::schema::Field { name: "header_id", optional: false, node: &S__HeaderId }];
static I__118: [&sdk__::schema::Node; 3] = [&S__BlockEventsResponse_NotFound, &S__BlockEventsResponse_Ok, &S__BlockEventsResponse_Unavailable];
static P__119: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(0);
static P__120: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(1);
static B__121: [sdk__::schema::Branch; 3] = [sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Absent, next: ::core::option::Option::Some(&P__119) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Other, next: ::core::option::Option::Some(&P__120) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::NotApplicable, next: ::core::option::Option::None }];
static P__122: sdk__::schema::Plan = sdk__::schema::Plan::Test(sdk__::schema::Test::FieldLiteral, "events", &B__121);
static P__123: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(2);
static B__124: [sdk__::schema::Branch; 3] = [sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Absent, next: ::core::option::Option::Some(&P__122) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Other, next: ::core::option::Option::Some(&P__123) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::NotApplicable, next: ::core::option::Option::None }];
static P__125: sdk__::schema::Plan = sdk__::schema::Plan::Test(sdk__::schema::Test::FieldLiteral, "code", &B__124);
static N__126: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("not-found"));
static F__127: [sdk__::schema::Field; 1] = [sdk__::schema::Field { name: "status", optional: false, node: &N__126 }];
static N__128: sdk__::schema::Node = sdk__::schema::Node::List(&S__BlockEventItem);
static N__129: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("ok"));
static F__130: [sdk__::schema::Field; 2] = [sdk__::schema::Field { name: "events", optional: false, node: &N__128 }, sdk__::schema::Field { name: "status", optional: false, node: &N__129 }];
static N__131: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("unavailable"));
static F__132: [sdk__::schema::Field; 3] = [sdk__::schema::Field { name: "code", optional: false, node: &S__Code }, sdk__::schema::Field { name: "reason", optional: false, node: &S__Reason }, sdk__::schema::Field { name: "status", optional: false, node: &N__131 }];
static F__133: [sdk__::schema::Field; 1] = [sdk__::schema::Field { name: "header_id", optional: false, node: &S__HeaderId }];
static I__134: [&sdk__::schema::Node; 3] = [&S__BlockResponse_NotFound, &S__BlockResponse_Ok, &S__BlockResponse_Unavailable];
static P__135: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(0);
static P__136: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(2);
static B__137: [sdk__::schema::Branch; 3] = [sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Absent, next: ::core::option::Option::Some(&P__135) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Other, next: ::core::option::Option::Some(&P__136) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::NotApplicable, next: ::core::option::Option::None }];
static P__138: sdk__::schema::Plan = sdk__::schema::Plan::Test(sdk__::schema::Test::FieldLiteral, "code", &B__137);
static P__139: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(1);
static B__140: [sdk__::schema::Branch; 3] = [sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Absent, next: ::core::option::Option::Some(&P__138) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Other, next: ::core::option::Option::Some(&P__139) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::NotApplicable, next: ::core::option::Option::None }];
static P__141: sdk__::schema::Plan = sdk__::schema::Plan::Test(sdk__::schema::Test::FieldLiteral, "block", &B__140);
static N__142: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("not-found"));
static F__143: [sdk__::schema::Field; 1] = [sdk__::schema::Field { name: "status", optional: false, node: &N__142 }];
static N__144: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("ok"));
static F__145: [sdk__::schema::Field; 2] = [sdk__::schema::Field { name: "block", optional: false, node: &S__BlockData }, sdk__::schema::Field { name: "status", optional: false, node: &N__144 }];
static N__146: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("unavailable"));
static F__147: [sdk__::schema::Field; 3] = [sdk__::schema::Field { name: "code", optional: false, node: &S__Code }, sdk__::schema::Field { name: "reason", optional: false, node: &S__Reason }, sdk__::schema::Field { name: "status", optional: false, node: &N__146 }];
static I__148: [&sdk__::schema::Node; 2] = [&S__BlocksEntry_Unmapped, &S__BlocksEntry_Block];
static P__149: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(0);
static P__150: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(1);
static B__151: [sdk__::schema::Branch; 3] = [sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Absent, next: ::core::option::Option::Some(&P__149) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Other, next: ::core::option::Option::Some(&P__150) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::NotApplicable, next: ::core::option::Option::None }];
static P__152: sdk__::schema::Plan = sdk__::schema::Plan::Test(sdk__::schema::Test::FieldLiteral, "block", &B__151);
static N__153: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("unmapped"));
static F__154: [sdk__::schema::Field; 2] = [sdk__::schema::Field { name: "kind", optional: false, node: &N__153 }, sdk__::schema::Field { name: "slot", optional: false, node: &sdk__::schema::UINT64 }];
static N__155: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("block"));
static F__156: [sdk__::schema::Field; 2] = [sdk__::schema::Field { name: "block", optional: false, node: &S__BlockData }, sdk__::schema::Field { name: "kind", optional: false, node: &N__155 }];
static F__157: [sdk__::schema::Field; 2] = [sdk__::schema::Field { name: "from_slot", optional: false, node: &sdk__::schema::UINT64 }, sdk__::schema::Field { name: "to_slot", optional: false, node: &sdk__::schema::UINT64 }];
static I__158: [&sdk__::schema::Node; 2] = [&S__BlocksResponse_Unavailable, &S__BlocksResponse_Ok];
static P__159: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(0);
static P__160: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(1);
static B__161: [sdk__::schema::Branch; 3] = [sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Absent, next: ::core::option::Option::Some(&P__159) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Other, next: ::core::option::Option::Some(&P__160) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::NotApplicable, next: ::core::option::Option::None }];
static P__162: sdk__::schema::Plan = sdk__::schema::Plan::Test(sdk__::schema::Test::FieldLiteral, "blocks", &B__161);
static N__163: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("unavailable"));
static F__164: [sdk__::schema::Field; 3] = [sdk__::schema::Field { name: "code", optional: false, node: &S__Code }, sdk__::schema::Field { name: "reason", optional: false, node: &S__Reason }, sdk__::schema::Field { name: "status", optional: false, node: &N__163 }];
static N__165: sdk__::schema::Node = sdk__::schema::Node::List(&S__BlocksEntry);
static N__166: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("ok"));
static F__167: [sdk__::schema::Field; 4] = [sdk__::schema::Field { name: "blocks", optional: false, node: &N__165 }, sdk__::schema::Field { name: "lib_slot", optional: false, node: &sdk__::schema::UINT64 }, sdk__::schema::Field { name: "next_slot", optional: true, node: &sdk__::schema::UINT64 }, sdk__::schema::Field { name: "status", optional: false, node: &N__166 }];
static F__168: [sdk__::schema::Field; 8] = [sdk__::schema::Field { name: "header_id", optional: false, node: &S__HeaderId }, sdk__::schema::Field { name: "lib", optional: false, node: &S__HeaderId }, sdk__::schema::Field { name: "lib_slot", optional: false, node: &sdk__::schema::UINT64 }, sdk__::schema::Field { name: "parent_id", optional: false, node: &S__HeaderId }, sdk__::schema::Field { name: "slot", optional: false, node: &sdk__::schema::UINT64 }, sdk__::schema::Field { name: "tip", optional: false, node: &S__HeaderId }, sdk__::schema::Field { name: "tip_slot", optional: false, node: &sdk__::schema::UINT64 }, sdk__::schema::Field { name: "transactions", optional: false, node: &sdk__::schema::UINT32 }];
static N__169: sdk__::schema::Node = sdk__::schema::Node::List(&S__Key);
static N__170: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("channel-config"));
static F__171: [sdk__::schema::Field; 8] = [sdk__::schema::Field { name: "channel_id", optional: false, node: &S__Hash }, sdk__::schema::Field { name: "configuration_threshold", optional: false, node: &sdk__::schema::UINT16 }, sdk__::schema::Field { name: "keys", optional: false, node: &N__169 }, sdk__::schema::Field { name: "kind", optional: false, node: &N__170 }, sdk__::schema::Field { name: "parent", optional: false, node: &S__Hash }, sdk__::schema::Field { name: "posting_timeframe", optional: false, node: &sdk__::schema::UINT32 }, sdk__::schema::Field { name: "posting_timeout", optional: false, node: &sdk__::schema::UINT32 }, sdk__::schema::Field { name: "transfer_threshold", optional: false, node: &sdk__::schema::UINT16 }];
static N__172: sdk__::schema::Node = sdk__::schema::Node::List(&S__NoteId);
static N__173: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("channel-deposit"));
static F__174: [sdk__::schema::Field; 4] = [sdk__::schema::Field { name: "channel_id", optional: false, node: &S__Hash }, sdk__::schema::Field { name: "inputs", optional: false, node: &N__172 }, sdk__::schema::Field { name: "kind", optional: false, node: &N__173 }, sdk__::schema::Field { name: "metadata", optional: false, node: &sdk__::schema::BSTR }];
static N__175: sdk__::schema::Node = sdk__::schema::Node::Bytes(sdk__::schema::Size { min: 0, max: 1024 });
static F__176: [sdk__::schema::Field; 6] = [sdk__::schema::Field { name: "amount", optional: false, node: &sdk__::schema::UINT64 }, sdk__::schema::Field { name: "channel_id", optional: false, node: &S__Hash }, sdk__::schema::Field { name: "funding_public_key", optional: false, node: &S__Key }, sdk__::schema::Field { name: "metadata", optional: false, node: &N__175 }, sdk__::schema::Field { name: "request_id", optional: false, node: &S__RequestId }, sdk__::schema::Field { name: "tip", optional: true, node: &S__HeaderId }];
static I__177: [&sdk__::schema::Node; 2] = [&S__ChannelDepositResponse_Submitted, &S__ChannelDepositResponse_Unavailable];
static P__178: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(0);
static P__179: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(1);
static B__180: [sdk__::schema::Branch; 3] = [sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Absent, next: ::core::option::Option::Some(&P__178) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Other, next: ::core::option::Option::Some(&P__179) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::NotApplicable, next: ::core::option::Option::None }];
static P__181: sdk__::schema::Plan = sdk__::schema::Plan::Test(sdk__::schema::Test::FieldLiteral, "code", &B__180);
static N__182: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("submitted"));
static F__183: [sdk__::schema::Field; 2] = [sdk__::schema::Field { name: "status", optional: false, node: &N__182 }, sdk__::schema::Field { name: "tx_hash", optional: false, node: &S__Hash }];
static N__184: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("unavailable"));
static F__185: [sdk__::schema::Field; 3] = [sdk__::schema::Field { name: "code", optional: false, node: &S__Code }, sdk__::schema::Field { name: "reason", optional: false, node: &S__Reason }, sdk__::schema::Field { name: "status", optional: false, node: &N__184 }];
static N__186: sdk__::schema::Node = sdk__::schema::Node::List(&S__Key);
static N__187: sdk__::schema::Node = sdk__::schema::Node::List(&S__NoteId);
static N__188: sdk__::schema::Node = sdk__::schema::Node::Bytes(sdk__::schema::Size { min: 0, max: 1024 });
static F__189: [sdk__::schema::Field; 8] = [sdk__::schema::Field { name: "change_public_key", optional: false, node: &S__Key }, sdk__::schema::Field { name: "channel_id", optional: false, node: &S__Hash }, sdk__::schema::Field { name: "funding_public_keys", optional: false, node: &N__186 }, sdk__::schema::Field { name: "input_note_ids", optional: false, node: &N__187 }, sdk__::schema::Field { name: "max_tx_fee", optional: false, node: &sdk__::schema::UINT64 }, sdk__::schema::Field { name: "metadata", optional: false, node: &N__188 }, sdk__::schema::Field { name: "request_id", optional: false, node: &S__RequestId }, sdk__::schema::Field { name: "tip", optional: true, node: &S__HeaderId }];
static I__190: [&sdk__::schema::Node; 2] = [&S__ChannelDepositWithNotesResponse_Submitted, &S__ChannelDepositWithNotesResponse_Unavailable];
static P__191: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(0);
static P__192: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(1);
static B__193: [sdk__::schema::Branch; 3] = [sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Absent, next: ::core::option::Option::Some(&P__191) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Other, next: ::core::option::Option::Some(&P__192) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::NotApplicable, next: ::core::option::Option::None }];
static P__194: sdk__::schema::Plan = sdk__::schema::Plan::Test(sdk__::schema::Test::FieldLiteral, "code", &B__193);
static N__195: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("submitted"));
static F__196: [sdk__::schema::Field; 2] = [sdk__::schema::Field { name: "status", optional: false, node: &N__195 }, sdk__::schema::Field { name: "tx_hash", optional: false, node: &S__Hash }];
static N__197: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("unavailable"));
static F__198: [sdk__::schema::Field; 3] = [sdk__::schema::Field { name: "code", optional: false, node: &S__Code }, sdk__::schema::Field { name: "reason", optional: false, node: &S__Reason }, sdk__::schema::Field { name: "status", optional: false, node: &N__197 }];
static N__199: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("channel-inscribe"));
static F__200: [sdk__::schema::Field; 5] = [sdk__::schema::Field { name: "channel_id", optional: false, node: &S__Hash }, sdk__::schema::Field { name: "inscription", optional: false, node: &sdk__::schema::BSTR }, sdk__::schema::Field { name: "kind", optional: false, node: &N__199 }, sdk__::schema::Field { name: "parent", optional: false, node: &S__Hash }, sdk__::schema::Field { name: "signer", optional: false, node: &S__Key }];
static N__201: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("channel-multi-sig"));
static N__202: sdk__::schema::Node = sdk__::schema::Node::List(&S__ChannelSignature);
static F__203: [sdk__::schema::Field; 2] = [sdk__::schema::Field { name: "kind", optional: false, node: &N__201 }, sdk__::schema::Field { name: "signatures", optional: false, node: &N__202 }];
static F__204: [sdk__::schema::Field; 2] = [sdk__::schema::Field { name: "key_index", optional: false, node: &sdk__::schema::UINT16 }, sdk__::schema::Field { name: "signature", optional: false, node: &S__Signature }];
static F__205: [sdk__::schema::Field; 1] = [sdk__::schema::Field { name: "channel_id", optional: false, node: &S__Hash }];
static I__206: [&sdk__::schema::Node; 3] = [&S__ChannelStateResponse_NotFound, &S__ChannelStateResponse_Unavailable, &S__ChannelStateResponse_Ok];
static P__207: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(0);
static P__208: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(1);
static B__209: [sdk__::schema::Branch; 3] = [sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Absent, next: ::core::option::Option::Some(&P__207) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Other, next: ::core::option::Option::Some(&P__208) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::NotApplicable, next: ::core::option::Option::None }];
static P__210: sdk__::schema::Plan = sdk__::schema::Plan::Test(sdk__::schema::Test::FieldLiteral, "code", &B__209);
static P__211: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(2);
static B__212: [sdk__::schema::Branch; 3] = [sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Absent, next: ::core::option::Option::Some(&P__210) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Other, next: ::core::option::Option::Some(&P__211) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::NotApplicable, next: ::core::option::Option::None }];
static P__213: sdk__::schema::Plan = sdk__::schema::Plan::Test(sdk__::schema::Test::FieldLiteral, "accredited_keys", &B__212);
static N__214: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("not-found"));
static F__215: [sdk__::schema::Field; 1] = [sdk__::schema::Field { name: "status", optional: false, node: &N__214 }];
static N__216: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("unavailable"));
static F__217: [sdk__::schema::Field; 3] = [sdk__::schema::Field { name: "code", optional: false, node: &S__Code }, sdk__::schema::Field { name: "reason", optional: false, node: &S__Reason }, sdk__::schema::Field { name: "status", optional: false, node: &N__216 }];
static N__218: sdk__::schema::Node = sdk__::schema::Node::List(&S__Key);
static N__219: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("ok"));
static F__220: [sdk__::schema::Field; 11] = [sdk__::schema::Field { name: "accredited_keys", optional: false, node: &N__218 }, sdk__::schema::Field { name: "config_tip_hash", optional: false, node: &S__Hash }, sdk__::schema::Field { name: "configuration_threshold", optional: false, node: &sdk__::schema::UINT16 }, sdk__::schema::Field { name: "posting_timeframe", optional: false, node: &sdk__::schema::UINT32 }, sdk__::schema::Field { name: "posting_timeout", optional: false, node: &sdk__::schema::UINT32 }, sdk__::schema::Field { name: "status", optional: false, node: &N__219 }, sdk__::schema::Field { name: "tip_message", optional: false, node: &S__Hash }, sdk__::schema::Field { name: "tip_sequencer", optional: false, node: &sdk__::schema::UINT16 }, sdk__::schema::Field { name: "tip_sequencer_starting_slot", optional: false, node: &sdk__::schema::UINT64 }, sdk__::schema::Field { name: "tip_slot", optional: false, node: &sdk__::schema::UINT64 }, sdk__::schema::Field { name: "transfer_threshold", optional: false, node: &sdk__::schema::UINT16 }];
static N__221: sdk__::schema::Node = sdk__::schema::Node::List(&S__NoteId);
static N__222: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("channel-transfer"));
static N__223: sdk__::schema::Node = sdk__::schema::Node::List(&S__Note);
static F__224: [sdk__::schema::Field; 4] = [sdk__::schema::Field { name: "channel_id", optional: false, node: &S__Hash }, sdk__::schema::Field { name: "inputs", optional: false, node: &N__221 }, sdk__::schema::Field { name: "kind", optional: false, node: &N__222 }, sdk__::schema::Field { name: "outputs", optional: false, node: &N__223 }];
static N__225: sdk__::schema::Node = sdk__::schema::Node::List(&S__NoteId);
static N__226: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("channel-withdraw"));
static F__227: [sdk__::schema::Field; 3] = [sdk__::schema::Field { name: "channel_id", optional: false, node: &S__Hash }, sdk__::schema::Field { name: "inputs", optional: false, node: &N__225 }, sdk__::schema::Field { name: "kind", optional: false, node: &N__226 }];
static F__228: [sdk__::schema::Field; 2] = [sdk__::schema::Field { name: "commitment", optional: false, node: &S__Hash }, sdk__::schema::Field { name: "nullifier", optional: false, node: &S__Hash }];
static F__229: [sdk__::schema::Field; 1] = [sdk__::schema::Field { name: "tip", optional: true, node: &S__HeaderId }];
static I__230: [&sdk__::schema::Node; 2] = [&S__ClaimableVouchersResponse_Unavailable, &S__ClaimableVouchersResponse_Ok];
static P__231: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(1);
static P__232: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(0);
static B__233: [sdk__::schema::Branch; 3] = [sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Absent, next: ::core::option::Option::Some(&P__231) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Other, next: ::core::option::Option::Some(&P__232) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::NotApplicable, next: ::core::option::Option::None }];
static P__234: sdk__::schema::Plan = sdk__::schema::Plan::Test(sdk__::schema::Test::FieldLiteral, "code", &B__233);
static N__235: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("unavailable"));
static F__236: [sdk__::schema::Field; 3] = [sdk__::schema::Field { name: "code", optional: false, node: &S__Code }, sdk__::schema::Field { name: "reason", optional: false, node: &S__Reason }, sdk__::schema::Field { name: "status", optional: false, node: &N__235 }];
static N__237: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("ok"));
static N__238: sdk__::schema::Node = sdk__::schema::Node::List(&S__ClaimableVoucher);
static F__239: [sdk__::schema::Field; 5] = [sdk__::schema::Field { name: "reward_amount", optional: false, node: &sdk__::schema::UINT64 }, sdk__::schema::Field { name: "status", optional: false, node: &N__237 }, sdk__::schema::Field { name: "tip", optional: false, node: &S__HeaderId }, sdk__::schema::Field { name: "total_claimable", optional: false, node: &sdk__::schema::UINT64 }, sdk__::schema::Field { name: "vouchers", optional: false, node: &N__238 }];
static F__240: [sdk__::schema::Field; 0] = [];
static I__241: [&sdk__::schema::Node; 2] = [&S__CryptarchiaInfoResponse_Unavailable, &S__CryptarchiaInfoResponse_Ok];
static P__242: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(1);
static P__243: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(0);
static B__244: [sdk__::schema::Branch; 3] = [sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Absent, next: ::core::option::Option::Some(&P__242) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Other, next: ::core::option::Option::Some(&P__243) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::NotApplicable, next: ::core::option::Option::None }];
static P__245: sdk__::schema::Plan = sdk__::schema::Plan::Test(sdk__::schema::Test::FieldLiteral, "code", &B__244);
static N__246: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("unavailable"));
static F__247: [sdk__::schema::Field; 3] = [sdk__::schema::Field { name: "code", optional: false, node: &S__Code }, sdk__::schema::Field { name: "reason", optional: false, node: &S__Reason }, sdk__::schema::Field { name: "status", optional: false, node: &N__246 }];
static N__248: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("ok"));
static F__249: [sdk__::schema::Field; 6] = [sdk__::schema::Field { name: "height", optional: false, node: &sdk__::schema::UINT64 }, sdk__::schema::Field { name: "lib", optional: false, node: &S__HeaderId }, sdk__::schema::Field { name: "mode", optional: false, node: &S__CryptarchiaInfoResponse_Ok_Mode }, sdk__::schema::Field { name: "slot", optional: false, node: &sdk__::schema::UINT64 }, sdk__::schema::Field { name: "status", optional: false, node: &N__248 }, sdk__::schema::Field { name: "tip", optional: false, node: &S__HeaderId }];
static N__250: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("other"));
static N__251: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("online"));
static N__252: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("bootstrapping"));
static I__253: [&sdk__::schema::Node; 3] = [&N__250, &N__251, &N__252];
static P__254: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(0);
static P__255: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(1);
static P__256: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(2);
static B__257: [sdk__::schema::Branch; 5] = [sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Literal(sdk__::schema::Literal::Text("other")), next: ::core::option::Option::Some(&P__254) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Literal(sdk__::schema::Literal::Text("online")), next: ::core::option::Option::Some(&P__255) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Literal(sdk__::schema::Literal::Text("bootstrapping")), next: ::core::option::Option::Some(&P__256) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Other, next: ::core::option::Option::None }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::NotApplicable, next: ::core::option::Option::None }];
static P__258: sdk__::schema::Plan = sdk__::schema::Plan::Test(sdk__::schema::Test::ScalarLiteral, "", &B__257);
static N__259: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("active"));
static N__260: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("pending"));
static N__261: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("inactive"));
static N__262: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("withdrawn"));
static N__263: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("activating"));
static N__264: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("not-declared"));
static I__265: [&sdk__::schema::Node; 6] = [&N__259, &N__260, &N__261, &N__262, &N__263, &N__264];
static P__266: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(0);
static P__267: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(1);
static P__268: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(2);
static P__269: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(3);
static P__270: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(4);
static P__271: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(5);
static B__272: [sdk__::schema::Branch; 8] = [sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Literal(sdk__::schema::Literal::Text("active")), next: ::core::option::Option::Some(&P__266) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Literal(sdk__::schema::Literal::Text("pending")), next: ::core::option::Option::Some(&P__267) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Literal(sdk__::schema::Literal::Text("inactive")), next: ::core::option::Option::Some(&P__268) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Literal(sdk__::schema::Literal::Text("withdrawn")), next: ::core::option::Option::Some(&P__269) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Literal(sdk__::schema::Literal::Text("activating")), next: ::core::option::Option::Some(&P__270) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Literal(sdk__::schema::Literal::Text("not-declared")), next: ::core::option::Option::Some(&P__271) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Other, next: ::core::option::Option::None }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::NotApplicable, next: ::core::option::Option::None }];
static P__273: sdk__::schema::Plan = sdk__::schema::Plan::Test(sdk__::schema::Test::ScalarLiteral, "", &B__272);
static F__274: [sdk__::schema::Field; 0] = [];
static I__275: [&sdk__::schema::Node; 2] = [&S__DeploymentInfoResponse_Unavailable, &S__DeploymentInfoResponse_Ok];
static P__276: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(0);
static P__277: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(1);
static B__278: [sdk__::schema::Branch; 3] = [sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Absent, next: ::core::option::Option::Some(&P__276) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Other, next: ::core::option::Option::Some(&P__277) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::NotApplicable, next: ::core::option::Option::None }];
static P__279: sdk__::schema::Plan = sdk__::schema::Plan::Test(sdk__::schema::Test::FieldLiteral, "chain_id", &B__278);
static N__280: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("unavailable"));
static F__281: [sdk__::schema::Field; 3] = [sdk__::schema::Field { name: "code", optional: false, node: &S__Code }, sdk__::schema::Field { name: "reason", optional: false, node: &S__Reason }, sdk__::schema::Field { name: "status", optional: false, node: &N__280 }];
static N__282: sdk__::schema::Node = sdk__::schema::Node::Text(sdk__::schema::Size { min: 1, max: 256 });
static N__283: sdk__::schema::Node = sdk__::schema::Node::Text(sdk__::schema::Size { min: 1, max: 64 });
static N__284: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("ok"));
static F__285: [sdk__::schema::Field; 5] = [sdk__::schema::Field { name: "chain_id", optional: false, node: &N__282 }, sdk__::schema::Field { name: "genesis_time", optional: false, node: &sdk__::schema::UINT32 }, sdk__::schema::Field { name: "node_version", optional: false, node: &N__283 }, sdk__::schema::Field { name: "protocol_names", optional: false, node: &S__ProtocolNames }, sdk__::schema::Field { name: "status", optional: false, node: &N__284 }];
static N__286: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("deposit"));
static N__287: sdk__::schema::Node = sdk__::schema::Node::List(&S__DepositNote);
static F__288: [sdk__::schema::Field; 7] = [sdk__::schema::Field { name: "amount", optional: false, node: &sdk__::schema::UINT64 }, sdk__::schema::Field { name: "channel_id", optional: false, node: &S__Hash }, sdk__::schema::Field { name: "kind", optional: false, node: &N__286 }, sdk__::schema::Field { name: "metadata", optional: false, node: &sdk__::schema::BSTR }, sdk__::schema::Field { name: "notes", optional: false, node: &N__287 }, sdk__::schema::Field { name: "op_id", optional: false, node: &S__Hash }, sdk__::schema::Field { name: "tx_hash", optional: false, node: &S__Hash }];
static F__289: [sdk__::schema::Field; 3] = [sdk__::schema::Field { name: "note_id", optional: false, node: &S__NoteId }, sdk__::schema::Field { name: "public_key", optional: false, node: &S__Key }, sdk__::schema::Field { name: "value", optional: false, node: &sdk__::schema::UINT64 }];
static N__290: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("ed25519"));
static F__291: [sdk__::schema::Field; 2] = [sdk__::schema::Field { name: "kind", optional: false, node: &N__290 }, sdk__::schema::Field { name: "signature", optional: false, node: &S__Signature }];
static F__292: [sdk__::schema::Field; 3] = [sdk__::schema::Field { name: "first_epoch", optional: false, node: &sdk__::schema::UINT32 }, sdk__::schema::Field { name: "slot_duration_ms", optional: false, node: &sdk__::schema::UINT64 }, sdk__::schema::Field { name: "slots_per_epoch", optional: false, node: &sdk__::schema::UINT64 }];
static F__293: [sdk__::schema::Field; 0] = [];
static I__294: [&sdk__::schema::Node; 2] = [&S__ForkDigestResponse_Ok, &S__ForkDigestResponse_Unavailable];
static P__295: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(0);
static P__296: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(1);
static B__297: [sdk__::schema::Branch; 3] = [sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Absent, next: ::core::option::Option::Some(&P__295) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Other, next: ::core::option::Option::Some(&P__296) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::NotApplicable, next: ::core::option::Option::None }];
static P__298: sdk__::schema::Plan = sdk__::schema::Plan::Test(sdk__::schema::Test::FieldLiteral, "code", &B__297);
static N__299: sdk__::schema::Node = sdk__::schema::Node::Bytes(sdk__::schema::Size { min: 32, max: 32 });
static N__300: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("ok"));
static F__301: [sdk__::schema::Field; 2] = [sdk__::schema::Field { name: "fork_digest", optional: false, node: &N__299 }, sdk__::schema::Field { name: "status", optional: false, node: &N__300 }];
static N__302: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("unavailable"));
static F__303: [sdk__::schema::Field; 3] = [sdk__::schema::Field { name: "code", optional: false, node: &S__Code }, sdk__::schema::Field { name: "reason", optional: false, node: &S__Reason }, sdk__::schema::Field { name: "status", optional: false, node: &N__302 }];
static F__304: [sdk__::schema::Field; 2] = [sdk__::schema::Field { name: "key_type", optional: false, node: &S__KeyType }, sdk__::schema::Field { name: "title", optional: false, node: &S__KeyTitle }];
static I__305: [&sdk__::schema::Node; 2] = [&S__GenerateKeyResponse_Unavailable, &S__GenerateKeyResponse_NextStartOk];
static P__306: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(0);
static P__307: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(1);
static B__308: [sdk__::schema::Branch; 4] = [sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Absent, next: ::core::option::Option::Some(&P__306) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Literal(sdk__::schema::Literal::Text("next-start")), next: ::core::option::Option::Some(&P__307) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Other, next: ::core::option::Option::None }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::NotApplicable, next: ::core::option::Option::None }];
static P__309: sdk__::schema::Plan = sdk__::schema::Plan::Test(sdk__::schema::Test::FieldLiteral, "applies", &B__308);
static N__310: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("unavailable"));
static F__311: [sdk__::schema::Field; 3] = [sdk__::schema::Field { name: "code", optional: false, node: &S__Code }, sdk__::schema::Field { name: "reason", optional: false, node: &S__Reason }, sdk__::schema::Field { name: "status", optional: false, node: &N__310 }];
static N__312: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("next-start"));
static N__313: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("ok"));
static F__314: [sdk__::schema::Field; 4] = [sdk__::schema::Field { name: "applies", optional: false, node: &N__312 }, sdk__::schema::Field { name: "public_key", optional: false, node: &S__Key }, sdk__::schema::Field { name: "status", optional: false, node: &N__313 }, sdk__::schema::Field { name: "title", optional: false, node: &S__KeyTitle }];
static N__315: sdk__::schema::Node = sdk__::schema::Node::Bytes(sdk__::schema::Size { min: 32, max: 32 });
static N__316: sdk__::schema::Node = sdk__::schema::Node::Bytes(sdk__::schema::Size { min: 64, max: 64 });
static N__317: sdk__::schema::Node = sdk__::schema::Node::Bytes(sdk__::schema::Size { min: 32, max: 32 });
static F__318: [sdk__::schema::Field; 3] = [sdk__::schema::Field { name: "pi_a", optional: false, node: &N__315 }, sdk__::schema::Field { name: "pi_b", optional: false, node: &N__316 }, sdk__::schema::Field { name: "pi_c", optional: false, node: &N__317 }];
static F__319: [sdk__::schema::Field; 4] = [sdk__::schema::Field { name: "body_root", optional: false, node: &S__Hash }, sdk__::schema::Field { name: "leader_proof", optional: false, node: &S__LeaderProof }, sdk__::schema::Field { name: "parent", optional: false, node: &S__HeaderId }, sdk__::schema::Field { name: "slot", optional: false, node: &sdk__::schema::UINT64 }];
static N__320: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("zk"));
static N__321: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("ed25519"));
static I__322: [&sdk__::schema::Node; 2] = [&N__320, &N__321];
static P__323: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(0);
static P__324: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(1);
static B__325: [sdk__::schema::Branch; 4] = [sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Literal(sdk__::schema::Literal::Text("zk")), next: ::core::option::Option::Some(&P__323) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Literal(sdk__::schema::Literal::Text("ed25519")), next: ::core::option::Option::Some(&P__324) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Other, next: ::core::option::Option::None }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::NotApplicable, next: ::core::option::Option::None }];
static P__326: sdk__::schema::Plan = sdk__::schema::Plan::Test(sdk__::schema::Test::ScalarLiteral, "", &B__325);
static F__327: [sdk__::schema::Field; 0] = [];
static I__328: [&sdk__::schema::Node; 2] = [&S__KnownAddressesResponse_Ok, &S__KnownAddressesResponse_Unavailable];
static P__329: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(1);
static P__330: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(0);
static B__331: [sdk__::schema::Branch; 3] = [sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Absent, next: ::core::option::Option::Some(&P__329) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Other, next: ::core::option::Option::Some(&P__330) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::NotApplicable, next: ::core::option::Option::None }];
static P__332: sdk__::schema::Plan = sdk__::schema::Plan::Test(sdk__::schema::Test::FieldLiteral, "addresses", &B__331);
static N__333: sdk__::schema::Node = sdk__::schema::Node::List(&S__Key);
static N__334: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("ok"));
static F__335: [sdk__::schema::Field; 2] = [sdk__::schema::Field { name: "addresses", optional: false, node: &N__333 }, sdk__::schema::Field { name: "status", optional: false, node: &N__334 }];
static N__336: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("unavailable"));
static F__337: [sdk__::schema::Field; 3] = [sdk__::schema::Field { name: "code", optional: false, node: &S__Code }, sdk__::schema::Field { name: "reason", optional: false, node: &S__Reason }, sdk__::schema::Field { name: "status", optional: false, node: &N__336 }];
static F__338: [sdk__::schema::Field; 3] = [sdk__::schema::Field { name: "id", optional: false, node: &S__NoteId }, sdk__::schema::Field { name: "public_key", optional: false, node: &S__Key }, sdk__::schema::Field { name: "value", optional: false, node: &sdk__::schema::UINT64 }];
static F__339: [sdk__::schema::Field; 1] = [sdk__::schema::Field { name: "tip", optional: true, node: &S__HeaderId }];
static I__340: [&sdk__::schema::Node; 2] = [&S__LeaderAgedNotesResponse_Unavailable, &S__LeaderAgedNotesResponse_Ok];
static P__341: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(1);
static P__342: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(0);
static B__343: [sdk__::schema::Branch; 3] = [sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Absent, next: ::core::option::Option::Some(&P__341) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Other, next: ::core::option::Option::Some(&P__342) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::NotApplicable, next: ::core::option::Option::None }];
static P__344: sdk__::schema::Plan = sdk__::schema::Plan::Test(sdk__::schema::Test::FieldLiteral, "code", &B__343);
static N__345: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("unavailable"));
static F__346: [sdk__::schema::Field; 3] = [sdk__::schema::Field { name: "code", optional: false, node: &S__Code }, sdk__::schema::Field { name: "reason", optional: false, node: &S__Reason }, sdk__::schema::Field { name: "status", optional: false, node: &N__345 }];
static N__347: sdk__::schema::Node = sdk__::schema::Node::List(&S__LeaderAgedNote);
static N__348: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("ok"));
static F__349: [sdk__::schema::Field; 4] = [sdk__::schema::Field { name: "notes", optional: false, node: &N__347 }, sdk__::schema::Field { name: "status", optional: false, node: &N__348 }, sdk__::schema::Field { name: "tip", optional: false, node: &S__HeaderId }, sdk__::schema::Field { name: "total_value", optional: false, node: &sdk__::schema::UINT64 }];
static N__350: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("leader-claim"));
static F__351: [sdk__::schema::Field; 4] = [sdk__::schema::Field { name: "kind", optional: false, node: &N__350 }, sdk__::schema::Field { name: "public_key", optional: false, node: &S__Key }, sdk__::schema::Field { name: "rewards_root", optional: false, node: &S__Hash }, sdk__::schema::Field { name: "voucher_nullifier", optional: false, node: &S__Hash }];
static N__352: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("leader-claim"));
static N__353: sdk__::schema::Node = sdk__::schema::Node::Bytes(sdk__::schema::Size { min: 128, max: 128 });
static F__354: [sdk__::schema::Field; 2] = [sdk__::schema::Field { name: "kind", optional: false, node: &N__352 }, sdk__::schema::Field { name: "proof", optional: false, node: &N__353 }];
static F__355: [sdk__::schema::Field; 1] = [sdk__::schema::Field { name: "request_id", optional: false, node: &S__RequestId }];
static I__356: [&sdk__::schema::Node; 2] = [&S__LeaderClaimResponse_Submitted, &S__LeaderClaimResponse_Unavailable];
static P__357: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(0);
static P__358: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(1);
static B__359: [sdk__::schema::Branch; 3] = [sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Absent, next: ::core::option::Option::Some(&P__357) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Other, next: ::core::option::Option::Some(&P__358) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::NotApplicable, next: ::core::option::Option::None }];
static P__360: sdk__::schema::Plan = sdk__::schema::Plan::Test(sdk__::schema::Test::FieldLiteral, "code", &B__359);
static N__361: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("submitted"));
static F__362: [sdk__::schema::Field; 2] = [sdk__::schema::Field { name: "status", optional: false, node: &N__361 }, sdk__::schema::Field { name: "tx_hash", optional: false, node: &S__Hash }];
static N__363: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("unavailable"));
static F__364: [sdk__::schema::Field; 3] = [sdk__::schema::Field { name: "code", optional: false, node: &S__Code }, sdk__::schema::Field { name: "reason", optional: false, node: &S__Reason }, sdk__::schema::Field { name: "status", optional: false, node: &N__363 }];
static N__365: sdk__::schema::Node = sdk__::schema::Node::Bytes(sdk__::schema::Size { min: 128, max: 128 });
static F__366: [sdk__::schema::Field; 4] = [sdk__::schema::Field { name: "entropy_contribution", optional: false, node: &S__Hash }, sdk__::schema::Field { name: "leader_key", optional: false, node: &S__Key }, sdk__::schema::Field { name: "proof", optional: false, node: &N__365 }, sdk__::schema::Field { name: "voucher_cm", optional: false, node: &S__Hash }];
static N__367: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("leader-reward-claimed"));
static F__368: [sdk__::schema::Field; 5] = [sdk__::schema::Field { name: "kind", optional: false, node: &N__367 }, sdk__::schema::Field { name: "op_id", optional: false, node: &S__Hash }, sdk__::schema::Field { name: "tx_hash", optional: false, node: &S__Hash }, sdk__::schema::Field { name: "utxo", optional: false, node: &S__Utxo }, sdk__::schema::Field { name: "voucher_nullifier", optional: false, node: &S__Hash }];
static F__369: [sdk__::schema::Field; 2] = [sdk__::schema::Field { name: "header_id", optional: false, node: &S__HeaderId }, sdk__::schema::Field { name: "height", optional: false, node: &sdk__::schema::UINT64 }];
static F__370: [sdk__::schema::Field; 0] = [];
static I__371: [&sdk__::schema::Node; 2] = [&S__NetworkInfoResponse_Unavailable, &S__NetworkInfoResponse_Ok];
static P__372: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(1);
static P__373: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(0);
static B__374: [sdk__::schema::Branch; 3] = [sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Absent, next: ::core::option::Option::Some(&P__372) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Other, next: ::core::option::Option::Some(&P__373) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::NotApplicable, next: ::core::option::Option::None }];
static P__375: sdk__::schema::Plan = sdk__::schema::Plan::Test(sdk__::schema::Test::FieldLiteral, "code", &B__374);
static N__376: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("unavailable"));
static F__377: [sdk__::schema::Field; 3] = [sdk__::schema::Field { name: "code", optional: false, node: &S__Code }, sdk__::schema::Field { name: "reason", optional: false, node: &S__Reason }, sdk__::schema::Field { name: "status", optional: false, node: &N__376 }];
static N__378: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("ok"));
static F__379: [sdk__::schema::Field; 5] = [sdk__::schema::Field { name: "connections", optional: false, node: &sdk__::schema::UINT32 }, sdk__::schema::Field { name: "discovered_peers", optional: false, node: &sdk__::schema::UINT32 }, sdk__::schema::Field { name: "peers", optional: false, node: &sdk__::schema::UINT32 }, sdk__::schema::Field { name: "pending_connections", optional: false, node: &sdk__::schema::UINT32 }, sdk__::schema::Field { name: "status", optional: false, node: &N__378 }];
static N__380: sdk__::schema::Node = sdk__::schema::Node::List(&S__Hash);
static F__381: [sdk__::schema::Field; 4] = [sdk__::schema::Field { name: "header_id", optional: false, node: &S__HeaderId }, sdk__::schema::Field { name: "parent_id", optional: false, node: &S__HeaderId }, sdk__::schema::Field { name: "slot", optional: false, node: &sdk__::schema::UINT64 }, sdk__::schema::Field { name: "transactions", optional: false, node: &N__380 }];
static N__382: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("none"));
static F__383: [sdk__::schema::Field; 1] = [sdk__::schema::Field { name: "kind", optional: false, node: &N__382 }];
static F__384: [sdk__::schema::Field; 0] = [];
static I__385: [&sdk__::schema::Node; 2] = [&S__NodeInfoResponse_Unavailable, &S__NodeInfoResponse_Ok];
static P__386: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(0);
static P__387: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(1);
static B__388: [sdk__::schema::Branch; 3] = [sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Absent, next: ::core::option::Option::Some(&P__386) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Other, next: ::core::option::Option::Some(&P__387) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::NotApplicable, next: ::core::option::Option::None }];
static P__389: sdk__::schema::Plan = sdk__::schema::Plan::Test(sdk__::schema::Test::FieldLiteral, "chain_id", &B__388);
static N__390: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("unavailable"));
static F__391: [sdk__::schema::Field; 3] = [sdk__::schema::Field { name: "code", optional: false, node: &S__Code }, sdk__::schema::Field { name: "reason", optional: false, node: &S__Reason }, sdk__::schema::Field { name: "status", optional: false, node: &N__390 }];
static N__392: sdk__::schema::Node = sdk__::schema::Node::Text(sdk__::schema::Size { min: 1, max: 256 });
static N__393: sdk__::schema::Node = sdk__::schema::Node::Text(sdk__::schema::Size { min: 0, max: 64 });
static N__394: sdk__::schema::Node = sdk__::schema::Node::Text(sdk__::schema::Size { min: 1, max: 128 });
static N__395: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("ok"));
static N__396: sdk__::schema::Node = sdk__::schema::Node::Text(sdk__::schema::Size { min: 1, max: 64 });
static F__397: [sdk__::schema::Field; 5] = [sdk__::schema::Field { name: "chain_id", optional: false, node: &N__392 }, sdk__::schema::Field { name: "commit", optional: false, node: &N__393 }, sdk__::schema::Field { name: "peer_id", optional: false, node: &N__394 }, sdk__::schema::Field { name: "status", optional: false, node: &N__395 }, sdk__::schema::Field { name: "version", optional: false, node: &N__396 }];
static F__398: [sdk__::schema::Field; 2] = [sdk__::schema::Field { name: "public_key", optional: false, node: &S__Key }, sdk__::schema::Field { name: "value", optional: false, node: &sdk__::schema::UINT64 }];
static I__399: [&sdk__::schema::Node; 11] = [&S__TransferOp, &S__PowClaimOp, &S__SdpActiveOp, &S__SdpDeclareOp, &S__LeaderClaimOp, &S__SdpWithdrawOp, &S__ChannelConfigOp, &S__ChannelDepositOp, &S__ChannelInscribeOp, &S__ChannelTransferOp, &S__ChannelWithdrawOp];
static P__400: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(3);
static P__401: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(4);
static B__402: [sdk__::schema::Branch; 5] = [sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Absent, next: ::core::option::Option::None }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Literal(sdk__::schema::Literal::Text("sdp-declare")), next: ::core::option::Option::Some(&P__400) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Literal(sdk__::schema::Literal::Text("leader-claim")), next: ::core::option::Option::Some(&P__401) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Other, next: ::core::option::Option::None }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::NotApplicable, next: ::core::option::Option::None }];
static P__403: sdk__::schema::Plan = sdk__::schema::Plan::Test(sdk__::schema::Test::FieldLiteral, "kind", &B__402);
static P__404: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(0);
static B__405: [sdk__::schema::Branch; 3] = [sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Absent, next: ::core::option::Option::Some(&P__403) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Other, next: ::core::option::Option::Some(&P__404) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::NotApplicable, next: ::core::option::Option::None }];
static P__406: sdk__::schema::Plan = sdk__::schema::Plan::Test(sdk__::schema::Test::FieldLiteral, "inputs", &B__405);
static P__407: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(5);
static B__408: [sdk__::schema::Branch; 3] = [sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Absent, next: ::core::option::Option::Some(&P__406) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Other, next: ::core::option::Option::Some(&P__407) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::NotApplicable, next: ::core::option::Option::None }];
static P__409: sdk__::schema::Plan = sdk__::schema::Plan::Test(sdk__::schema::Test::FieldLiteral, "declaration_id", &B__408);
static P__410: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(8);
static P__411: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(7);
static P__412: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(9);
static P__413: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(10);
static B__414: [sdk__::schema::Branch; 6] = [sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Absent, next: ::core::option::Option::None }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Literal(sdk__::schema::Literal::Text("channel-deposit")), next: ::core::option::Option::Some(&P__411) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Literal(sdk__::schema::Literal::Text("channel-transfer")), next: ::core::option::Option::Some(&P__412) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Literal(sdk__::schema::Literal::Text("channel-withdraw")), next: ::core::option::Option::Some(&P__413) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Other, next: ::core::option::Option::None }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::NotApplicable, next: ::core::option::Option::None }];
static P__415: sdk__::schema::Plan = sdk__::schema::Plan::Test(sdk__::schema::Test::FieldLiteral, "kind", &B__414);
static B__416: [sdk__::schema::Branch; 3] = [sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Absent, next: ::core::option::Option::Some(&P__410) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Other, next: ::core::option::Option::Some(&P__415) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::NotApplicable, next: ::core::option::Option::None }];
static P__417: sdk__::schema::Plan = sdk__::schema::Plan::Test(sdk__::schema::Test::FieldLiteral, "inputs", &B__416);
static P__418: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(6);
static B__419: [sdk__::schema::Branch; 3] = [sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Absent, next: ::core::option::Option::Some(&P__417) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Other, next: ::core::option::Option::Some(&P__418) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::NotApplicable, next: ::core::option::Option::None }];
static P__420: sdk__::schema::Plan = sdk__::schema::Plan::Test(sdk__::schema::Test::FieldLiteral, "configuration_threshold", &B__419);
static B__421: [sdk__::schema::Branch; 3] = [sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Absent, next: ::core::option::Option::Some(&P__409) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Other, next: ::core::option::Option::Some(&P__420) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::NotApplicable, next: ::core::option::Option::None }];
static P__422: sdk__::schema::Plan = sdk__::schema::Plan::Test(sdk__::schema::Test::FieldLiteral, "channel_id", &B__421);
static P__423: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(1);
static B__424: [sdk__::schema::Branch; 3] = [sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Absent, next: ::core::option::Option::Some(&P__422) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Other, next: ::core::option::Option::Some(&P__423) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::NotApplicable, next: ::core::option::Option::None }];
static P__425: sdk__::schema::Plan = sdk__::schema::Plan::Test(sdk__::schema::Test::FieldLiteral, "block_hash", &B__424);
static P__426: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(2);
static B__427: [sdk__::schema::Branch; 3] = [sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Absent, next: ::core::option::Option::Some(&P__425) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Other, next: ::core::option::Option::Some(&P__426) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::NotApplicable, next: ::core::option::Option::None }];
static P__428: sdk__::schema::Plan = sdk__::schema::Plan::Test(sdk__::schema::Test::FieldLiteral, "activity", &B__427);
static I__429: [&sdk__::schema::Node; 6] = [&S__NoProof, &S__ZkProof, &S__Ed25519Proof, &S__LeaderClaimProof, &S__ZkAndEd25519Proof, &S__ChannelMultiSigProof];
static P__430: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(1);
static P__431: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(0);
static P__432: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(2);
static P__433: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(3);
static P__434: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(5);
static B__435: [sdk__::schema::Branch; 8] = [sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Absent, next: ::core::option::Option::None }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Literal(sdk__::schema::Literal::Text("zk")), next: ::core::option::Option::Some(&P__430) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Literal(sdk__::schema::Literal::Text("none")), next: ::core::option::Option::Some(&P__431) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Literal(sdk__::schema::Literal::Text("ed25519")), next: ::core::option::Option::Some(&P__432) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Literal(sdk__::schema::Literal::Text("leader-claim")), next: ::core::option::Option::Some(&P__433) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Literal(sdk__::schema::Literal::Text("channel-multi-sig")), next: ::core::option::Option::Some(&P__434) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Other, next: ::core::option::Option::None }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::NotApplicable, next: ::core::option::Option::None }];
static P__436: sdk__::schema::Plan = sdk__::schema::Plan::Test(sdk__::schema::Test::FieldLiteral, "kind", &B__435);
static P__437: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(4);
static B__438: [sdk__::schema::Branch; 3] = [sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Absent, next: ::core::option::Option::Some(&P__436) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Other, next: ::core::option::Option::Some(&P__437) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::NotApplicable, next: ::core::option::Option::None }];
static P__439: sdk__::schema::Plan = sdk__::schema::Plan::Test(sdk__::schema::Test::FieldLiteral, "ed25519_signature", &B__438);
static F__440: [sdk__::schema::Field; 0] = [];
static I__441: [&sdk__::schema::Node; 2] = [&S__OpenMetricsResponse_Ok, &S__OpenMetricsResponse_Unavailable];
static P__442: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(0);
static P__443: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(1);
static B__444: [sdk__::schema::Branch; 3] = [sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Absent, next: ::core::option::Option::Some(&P__442) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Other, next: ::core::option::Option::Some(&P__443) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::NotApplicable, next: ::core::option::Option::None }];
static P__445: sdk__::schema::Plan = sdk__::schema::Plan::Test(sdk__::schema::Test::FieldLiteral, "code", &B__444);
static N__446: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("ok"));
static F__447: [sdk__::schema::Field; 2] = [sdk__::schema::Field { name: "status", optional: false, node: &N__446 }, sdk__::schema::Field { name: "text", optional: false, node: &sdk__::schema::TSTR }];
static N__448: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("unavailable"));
static F__449: [sdk__::schema::Field; 3] = [sdk__::schema::Field { name: "code", optional: false, node: &S__Code }, sdk__::schema::Field { name: "reason", optional: false, node: &S__Reason }, sdk__::schema::Field { name: "status", optional: false, node: &N__448 }];
static F__450: [sdk__::schema::Field; 0] = [];
static I__451: [&sdk__::schema::Node; 2] = [&S__ParticipationDataResponse_Unavailable, &S__ParticipationDataResponse_Ok];
static P__452: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(1);
static P__453: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(0);
static B__454: [sdk__::schema::Branch; 3] = [sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Absent, next: ::core::option::Option::Some(&P__452) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Other, next: ::core::option::Option::Some(&P__453) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::NotApplicable, next: ::core::option::Option::None }];
static P__455: sdk__::schema::Plan = sdk__::schema::Plan::Test(sdk__::schema::Test::FieldLiteral, "code", &B__454);
static N__456: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("unavailable"));
static F__457: [sdk__::schema::Field; 3] = [sdk__::schema::Field { name: "code", optional: false, node: &S__Code }, sdk__::schema::Field { name: "reason", optional: false, node: &S__Reason }, sdk__::schema::Field { name: "status", optional: false, node: &N__456 }];
static N__458: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("ok"));
static F__459: [sdk__::schema::Field; 5] = [sdk__::schema::Field { name: "blend", optional: true, node: &S__BlendParticipation }, sdk__::schema::Field { name: "leader_funding_key", optional: false, node: &S__Key }, sdk__::schema::Field { name: "sdp_funding_key", optional: false, node: &S__Key }, sdk__::schema::Field { name: "stake_key", optional: false, node: &S__Key }, sdk__::schema::Field { name: "status", optional: false, node: &N__458 }];
static N__460: sdk__::schema::Node = sdk__::schema::Node::List(&S__PowClaimTarget);
static F__461: [sdk__::schema::Field; 4] = [sdk__::schema::Field { name: "armed", optional: false, node: &sdk__::schema::BOOL }, sdk__::schema::Field { name: "targets", optional: false, node: &N__460 }, sdk__::schema::Field { name: "tick", optional: false, node: &sdk__::schema::UINT64 }, sdk__::schema::Field { name: "tick_unit", optional: false, node: &S__TickUnit }];
static N__462: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("pow-claim"));
static F__463: [sdk__::schema::Field; 4] = [sdk__::schema::Field { name: "block_hash", optional: false, node: &S__Hash }, sdk__::schema::Field { name: "epoch_nonce", optional: false, node: &S__Hash }, sdk__::schema::Field { name: "kind", optional: false, node: &N__462 }, sdk__::schema::Field { name: "public_key", optional: false, node: &S__Key }];
static F__464: [sdk__::schema::Field; 2] = [sdk__::schema::Field { name: "claim_address", optional: true, node: &S__Key }, sdk__::schema::Field { name: "request_id", optional: false, node: &S__RequestId }];
static I__465: [&sdk__::schema::Node; 2] = [&S__PowClaimResponse_Submitted, &S__PowClaimResponse_Unavailable];
static P__466: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(0);
static P__467: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(1);
static B__468: [sdk__::schema::Branch; 3] = [sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Absent, next: ::core::option::Option::Some(&P__466) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Other, next: ::core::option::Option::Some(&P__467) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::NotApplicable, next: ::core::option::Option::None }];
static P__469: sdk__::schema::Plan = sdk__::schema::Plan::Test(sdk__::schema::Test::FieldLiteral, "code", &B__468);
static N__470: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("submitted"));
static F__471: [sdk__::schema::Field; 2] = [sdk__::schema::Field { name: "status", optional: false, node: &N__470 }, sdk__::schema::Field { name: "tx_hash", optional: false, node: &S__Hash }];
static N__472: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("unavailable"));
static F__473: [sdk__::schema::Field; 3] = [sdk__::schema::Field { name: "code", optional: false, node: &S__Code }, sdk__::schema::Field { name: "reason", optional: false, node: &S__Reason }, sdk__::schema::Field { name: "status", optional: false, node: &N__472 }];
static F__474: [sdk__::schema::Field; 3] = [sdk__::schema::Field { name: "balance", optional: true, node: &sdk__::schema::UINT64 }, sdk__::schema::Field { name: "public_key", optional: false, node: &S__Key }, sdk__::schema::Field { name: "threshold", optional: false, node: &sdk__::schema::UINT64 }];
static F__475: [sdk__::schema::Field; 0] = [];
static I__476: [&sdk__::schema::Node; 2] = [&S__PowClaimableRewardsResponse_Unavailable, &S__PowClaimableRewardsResponse_Ok];
static P__477: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(0);
static P__478: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(1);
static B__479: [sdk__::schema::Branch; 3] = [sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Absent, next: ::core::option::Option::Some(&P__477) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Other, next: ::core::option::Option::Some(&P__478) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::NotApplicable, next: ::core::option::Option::None }];
static P__480: sdk__::schema::Plan = sdk__::schema::Plan::Test(sdk__::schema::Test::FieldLiteral, "claimable_tickets", &B__479);
static N__481: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("unavailable"));
static F__482: [sdk__::schema::Field; 3] = [sdk__::schema::Field { name: "code", optional: false, node: &S__Code }, sdk__::schema::Field { name: "reason", optional: false, node: &S__Reason }, sdk__::schema::Field { name: "status", optional: false, node: &N__481 }];
static N__483: sdk__::schema::Node = sdk__::schema::Node::List(&sdk__::schema::UINT64);
static N__484: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("ok"));
static F__485: [sdk__::schema::Field; 3] = [sdk__::schema::Field { name: "claimable_tickets", optional: false, node: &sdk__::schema::UINT64 }, sdk__::schema::Field { name: "slots_until_expiry", optional: false, node: &N__483 }, sdk__::schema::Field { name: "status", optional: false, node: &N__484 }];
static N__486: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("pow-reward-claimed"));
static F__487: [sdk__::schema::Field; 5] = [sdk__::schema::Field { name: "kind", optional: false, node: &N__486 }, sdk__::schema::Field { name: "op_id", optional: false, node: &S__Hash }, sdk__::schema::Field { name: "pow_nullifier", optional: false, node: &S__Hash }, sdk__::schema::Field { name: "tx_hash", optional: false, node: &S__Hash }, sdk__::schema::Field { name: "utxo", optional: false, node: &S__Utxo }];
static F__488: [sdk__::schema::Field; 0] = [];
static I__489: [&sdk__::schema::Node; 2] = [&S__PowStartMiningResponse_Ok, &S__PowStartMiningResponse_Unavailable];
static P__490: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(0);
static P__491: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(1);
static B__492: [sdk__::schema::Branch; 3] = [sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Absent, next: ::core::option::Option::Some(&P__490) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Other, next: ::core::option::Option::Some(&P__491) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::NotApplicable, next: ::core::option::Option::None }];
static P__493: sdk__::schema::Plan = sdk__::schema::Plan::Test(sdk__::schema::Test::FieldLiteral, "code", &B__492);
static N__494: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("ok"));
static F__495: [sdk__::schema::Field; 1] = [sdk__::schema::Field { name: "status", optional: false, node: &N__494 }];
static N__496: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("unavailable"));
static F__497: [sdk__::schema::Field; 3] = [sdk__::schema::Field { name: "code", optional: false, node: &S__Code }, sdk__::schema::Field { name: "reason", optional: false, node: &S__Reason }, sdk__::schema::Field { name: "status", optional: false, node: &N__496 }];
static F__498: [sdk__::schema::Field; 0] = [];
static I__499: [&sdk__::schema::Node; 2] = [&S__PowStatusResponse_Unavailable, &S__PowStatusResponse_Ok];
static P__500: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(0);
static P__501: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(1);
static B__502: [sdk__::schema::Branch; 3] = [sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Absent, next: ::core::option::Option::Some(&P__500) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Other, next: ::core::option::Option::Some(&P__501) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::NotApplicable, next: ::core::option::Option::None }];
static P__503: sdk__::schema::Plan = sdk__::schema::Plan::Test(sdk__::schema::Test::FieldLiteral, "auto_claim", &B__502);
static N__504: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("unavailable"));
static F__505: [sdk__::schema::Field; 3] = [sdk__::schema::Field { name: "code", optional: false, node: &S__Code }, sdk__::schema::Field { name: "reason", optional: false, node: &S__Reason }, sdk__::schema::Field { name: "status", optional: false, node: &N__504 }];
static N__506: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("ok"));
static F__507: [sdk__::schema::Field; 4] = [sdk__::schema::Field { name: "auto_claim", optional: false, node: &S__PowAutoClaim }, sdk__::schema::Field { name: "mining", optional: false, node: &sdk__::schema::BOOL }, sdk__::schema::Field { name: "rewards_enabled", optional: false, node: &sdk__::schema::BOOL }, sdk__::schema::Field { name: "status", optional: false, node: &N__506 }];
static F__508: [sdk__::schema::Field; 0] = [];
static I__509: [&sdk__::schema::Node; 2] = [&S__PowStopMiningResponse_Ok, &S__PowStopMiningResponse_Unavailable];
static P__510: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(0);
static P__511: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(1);
static B__512: [sdk__::schema::Branch; 3] = [sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Absent, next: ::core::option::Option::Some(&P__510) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Other, next: ::core::option::Option::Some(&P__511) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::NotApplicable, next: ::core::option::Option::None }];
static P__513: sdk__::schema::Plan = sdk__::schema::Plan::Test(sdk__::schema::Test::FieldLiteral, "code", &B__512);
static N__514: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("ok"));
static F__515: [sdk__::schema::Field; 1] = [sdk__::schema::Field { name: "status", optional: false, node: &N__514 }];
static N__516: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("unavailable"));
static F__517: [sdk__::schema::Field; 3] = [sdk__::schema::Field { name: "code", optional: false, node: &S__Code }, sdk__::schema::Field { name: "reason", optional: false, node: &S__Reason }, sdk__::schema::Field { name: "status", optional: false, node: &N__516 }];
static N__518: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("no-proof"));
static N__519: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("first-epoch"));
static N__520: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("funding-failed"));
static N__521: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("mempool-rejected"));
static N__522: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("declaration-not-found"));
static N__523: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("network-below-minimum"));
static N__524: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("not-in-activity-epoch"));
static N__525: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("transaction-build-failed"));
static I__526: [&sdk__::schema::Node; 8] = [&N__518, &N__519, &N__520, &N__521, &N__522, &N__523, &N__524, &N__525];
static P__527: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(0);
static P__528: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(1);
static P__529: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(2);
static P__530: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(3);
static P__531: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(4);
static P__532: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(5);
static P__533: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(6);
static P__534: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(7);
static B__535: [sdk__::schema::Branch; 10] = [sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Literal(sdk__::schema::Literal::Text("no-proof")), next: ::core::option::Option::Some(&P__527) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Literal(sdk__::schema::Literal::Text("first-epoch")), next: ::core::option::Option::Some(&P__528) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Literal(sdk__::schema::Literal::Text("funding-failed")), next: ::core::option::Option::Some(&P__529) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Literal(sdk__::schema::Literal::Text("mempool-rejected")), next: ::core::option::Option::Some(&P__530) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Literal(sdk__::schema::Literal::Text("declaration-not-found")), next: ::core::option::Option::Some(&P__531) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Literal(sdk__::schema::Literal::Text("network-below-minimum")), next: ::core::option::Option::Some(&P__532) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Literal(sdk__::schema::Literal::Text("not-in-activity-epoch")), next: ::core::option::Option::Some(&P__533) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Literal(sdk__::schema::Literal::Text("transaction-build-failed")), next: ::core::option::Option::Some(&P__534) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Other, next: ::core::option::Option::None }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::NotApplicable, next: ::core::option::Option::None }];
static P__536: sdk__::schema::Plan = sdk__::schema::Plan::Test(sdk__::schema::Test::ScalarLiteral, "", &B__535);
static N__537: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("failed"));
static N__538: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("pending"));
static N__539: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("accepted"));
static N__540: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("not-required"));
static I__541: [&sdk__::schema::Node; 4] = [&N__537, &N__538, &N__539, &N__540];
static P__542: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(0);
static P__543: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(1);
static P__544: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(2);
static P__545: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(3);
static B__546: [sdk__::schema::Branch; 6] = [sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Literal(sdk__::schema::Literal::Text("failed")), next: ::core::option::Option::Some(&P__542) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Literal(sdk__::schema::Literal::Text("pending")), next: ::core::option::Option::Some(&P__543) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Literal(sdk__::schema::Literal::Text("accepted")), next: ::core::option::Option::Some(&P__544) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Literal(sdk__::schema::Literal::Text("not-required")), next: ::core::option::Option::Some(&P__545) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Other, next: ::core::option::Option::None }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::NotApplicable, next: ::core::option::Option::None }];
static P__547: sdk__::schema::Plan = sdk__::schema::Plan::Test(sdk__::schema::Test::ScalarLiteral, "", &B__546);
static N__548: sdk__::schema::Node = sdk__::schema::Node::Text(sdk__::schema::Size { min: 1, max: 256 });
static N__549: sdk__::schema::Node = sdk__::schema::Node::Text(sdk__::schema::Size { min: 1, max: 256 });
static N__550: sdk__::schema::Node = sdk__::schema::Node::Text(sdk__::schema::Size { min: 1, max: 256 });
static N__551: sdk__::schema::Node = sdk__::schema::Node::Text(sdk__::schema::Size { min: 1, max: 256 });
static N__552: sdk__::schema::Node = sdk__::schema::Node::Text(sdk__::schema::Size { min: 1, max: 256 });
static N__553: sdk__::schema::Node = sdk__::schema::Node::Text(sdk__::schema::Size { min: 1, max: 256 });
static F__554: [sdk__::schema::Field; 6] = [sdk__::schema::Field { name: "blend", optional: false, node: &N__548 }, sdk__::schema::Field { name: "chain_sync", optional: false, node: &N__549 }, sdk__::schema::Field { name: "cryptarchia", optional: false, node: &N__550 }, sdk__::schema::Field { name: "identify", optional: false, node: &N__551 }, sdk__::schema::Field { name: "kademlia", optional: false, node: &N__552 }, sdk__::schema::Field { name: "mempool", optional: false, node: &N__553 }];
static N__555: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("sdp-active"));
static F__556: [sdk__::schema::Field; 4] = [sdk__::schema::Field { name: "activity", optional: false, node: &S__BlendActivityProof }, sdk__::schema::Field { name: "declaration_id", optional: false, node: &S__Hash }, sdk__::schema::Field { name: "kind", optional: false, node: &N__555 }, sdk__::schema::Field { name: "nonce", optional: false, node: &sdk__::schema::UINT64 }];
static N__557: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("sdp-declare"));
static N__558: sdk__::schema::Node = sdk__::schema::Node::Text(sdk__::schema::Size { min: 1, max: 512 });
static N__559: sdk__::schema::Node = sdk__::schema::Node::List(&N__558);
static F__560: [sdk__::schema::Field; 6] = [sdk__::schema::Field { name: "kind", optional: false, node: &N__557 }, sdk__::schema::Field { name: "locators", optional: false, node: &N__559 }, sdk__::schema::Field { name: "provider_id", optional: false, node: &S__Key }, sdk__::schema::Field { name: "service_note_id", optional: false, node: &S__NoteId }, sdk__::schema::Field { name: "service_type", optional: false, node: &S__ServiceType }, sdk__::schema::Field { name: "zk_id", optional: false, node: &S__Key }];
static N__561: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("sdp-note-unlocked"));
static F__562: [sdk__::schema::Field; 4] = [sdk__::schema::Field { name: "declaration_id", optional: false, node: &S__Hash }, sdk__::schema::Field { name: "kind", optional: false, node: &N__561 }, sdk__::schema::Field { name: "note_id", optional: false, node: &S__NoteId }, sdk__::schema::Field { name: "service_type", optional: false, node: &S__ServiceType }];
static N__563: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("sdp-reward-distributed"));
static F__564: [sdk__::schema::Field; 3] = [sdk__::schema::Field { name: "kind", optional: false, node: &N__563 }, sdk__::schema::Field { name: "service_type", optional: false, node: &S__ServiceType }, sdk__::schema::Field { name: "utxo", optional: false, node: &S__Utxo }];
static N__565: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("sdp-withdraw"));
static F__566: [sdk__::schema::Field; 3] = [sdk__::schema::Field { name: "declaration_id", optional: false, node: &S__Hash }, sdk__::schema::Field { name: "kind", optional: false, node: &N__565 }, sdk__::schema::Field { name: "nonce", optional: false, node: &sdk__::schema::UINT64 }];
static F__567: [sdk__::schema::Field; 2] = [sdk__::schema::Field { name: "op", optional: false, node: &S__Op }, sdk__::schema::Field { name: "proof", optional: false, node: &S__OpProof }];
static F__568: [sdk__::schema::Field; 1] = [sdk__::schema::Field { name: "request_id", optional: false, node: &S__RequestId }];
static I__569: [&sdk__::schema::Node; 9] = [&S__SpendStatusResponse_Running, &S__SpendStatusResponse_Unknown, &S__SpendStatusResponse_Interrupted, &S__SpendStatusResponse_Failed, &S__SpendStatusResponse_Submitted, &S__SpendStatusResponse_Declared, &S__SpendStatusResponse_Unavailable, &S__SpendStatusResponse_Withdrawn, &S__SpendStatusResponse_Included];
static P__570: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(0);
static P__571: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(1);
static P__572: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(4);
static P__573: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(7);
static P__574: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(2);
static B__575: [sdk__::schema::Branch; 8] = [sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Absent, next: ::core::option::Option::None }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Literal(sdk__::schema::Literal::Text("running")), next: ::core::option::Option::Some(&P__570) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Literal(sdk__::schema::Literal::Text("unknown")), next: ::core::option::Option::Some(&P__571) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Literal(sdk__::schema::Literal::Text("submitted")), next: ::core::option::Option::Some(&P__572) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Literal(sdk__::schema::Literal::Text("withdrawn")), next: ::core::option::Option::Some(&P__573) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Literal(sdk__::schema::Literal::Text("interrupted")), next: ::core::option::Option::Some(&P__574) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Other, next: ::core::option::Option::None }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::NotApplicable, next: ::core::option::Option::None }];
static P__576: sdk__::schema::Plan = sdk__::schema::Plan::Test(sdk__::schema::Test::FieldLiteral, "status", &B__575);
static P__577: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(8);
static B__578: [sdk__::schema::Branch; 3] = [sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Absent, next: ::core::option::Option::Some(&P__576) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Other, next: ::core::option::Option::Some(&P__577) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::NotApplicable, next: ::core::option::Option::None }];
static P__579: sdk__::schema::Plan = sdk__::schema::Plan::Test(sdk__::schema::Test::FieldLiteral, "header_id", &B__578);
static P__580: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(5);
static B__581: [sdk__::schema::Branch; 3] = [sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Absent, next: ::core::option::Option::Some(&P__579) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Other, next: ::core::option::Option::Some(&P__580) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::NotApplicable, next: ::core::option::Option::None }];
static P__582: sdk__::schema::Plan = sdk__::schema::Plan::Test(sdk__::schema::Test::FieldLiteral, "declaration_id", &B__581);
static P__583: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(3);
static P__584: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(6);
static B__585: [sdk__::schema::Branch; 3] = [sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Absent, next: ::core::option::Option::Some(&P__583) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Other, next: ::core::option::Option::Some(&P__584) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::NotApplicable, next: ::core::option::Option::None }];
static P__586: sdk__::schema::Plan = sdk__::schema::Plan::Test(sdk__::schema::Test::FieldLiteral, "reason", &B__585);
static B__587: [sdk__::schema::Branch; 3] = [sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Absent, next: ::core::option::Option::Some(&P__582) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Other, next: ::core::option::Option::Some(&P__586) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::NotApplicable, next: ::core::option::Option::None }];
static P__588: sdk__::schema::Plan = sdk__::schema::Plan::Test(sdk__::schema::Test::FieldLiteral, "code", &B__587);
static N__589: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("running"));
static F__590: [sdk__::schema::Field; 1] = [sdk__::schema::Field { name: "status", optional: false, node: &N__589 }];
static N__591: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("unknown"));
static F__592: [sdk__::schema::Field; 1] = [sdk__::schema::Field { name: "status", optional: false, node: &N__591 }];
static N__593: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("interrupted"));
static F__594: [sdk__::schema::Field; 1] = [sdk__::schema::Field { name: "status", optional: false, node: &N__593 }];
static N__595: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("failed"));
static F__596: [sdk__::schema::Field; 2] = [sdk__::schema::Field { name: "code", optional: false, node: &S__Code }, sdk__::schema::Field { name: "status", optional: false, node: &N__595 }];
static N__597: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("submitted"));
static F__598: [sdk__::schema::Field; 2] = [sdk__::schema::Field { name: "status", optional: false, node: &N__597 }, sdk__::schema::Field { name: "tx_hash", optional: false, node: &S__Hash }];
static N__599: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("declared"));
static F__600: [sdk__::schema::Field; 2] = [sdk__::schema::Field { name: "declaration_id", optional: false, node: &S__Hash }, sdk__::schema::Field { name: "status", optional: false, node: &N__599 }];
static N__601: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("unavailable"));
static F__602: [sdk__::schema::Field; 3] = [sdk__::schema::Field { name: "code", optional: false, node: &S__Code }, sdk__::schema::Field { name: "reason", optional: false, node: &S__Reason }, sdk__::schema::Field { name: "status", optional: false, node: &N__601 }];
static N__603: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("withdrawn"));
static F__604: [sdk__::schema::Field; 3] = [sdk__::schema::Field { name: "status", optional: false, node: &N__603 }, sdk__::schema::Field { name: "tx_hash", optional: false, node: &S__Hash }, sdk__::schema::Field { name: "unlocks_at_epoch", optional: false, node: &sdk__::schema::UINT32 }];
static N__605: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("included"));
static F__606: [sdk__::schema::Field; 4] = [sdk__::schema::Field { name: "header_id", optional: false, node: &S__HeaderId }, sdk__::schema::Field { name: "slot", optional: false, node: &sdk__::schema::UINT64 }, sdk__::schema::Field { name: "status", optional: false, node: &N__605 }, sdk__::schema::Field { name: "tx_hash", optional: false, node: &S__Hash }];
static F__607: [sdk__::schema::Field; 1] = [sdk__::schema::Field { name: "transaction", optional: false, node: &S__TransactionData }];
static I__608: [&sdk__::schema::Node; 2] = [&S__SubmitSignedTransactionResponse_Submitted, &S__SubmitSignedTransactionResponse_Unavailable];
static P__609: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(0);
static P__610: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(1);
static B__611: [sdk__::schema::Branch; 3] = [sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Absent, next: ::core::option::Option::Some(&P__609) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Other, next: ::core::option::Option::Some(&P__610) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::NotApplicable, next: ::core::option::Option::None }];
static P__612: sdk__::schema::Plan = sdk__::schema::Plan::Test(sdk__::schema::Test::FieldLiteral, "code", &B__611);
static N__613: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("submitted"));
static F__614: [sdk__::schema::Field; 2] = [sdk__::schema::Field { name: "status", optional: false, node: &N__613 }, sdk__::schema::Field { name: "tx_hash", optional: false, node: &S__Hash }];
static N__615: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("unavailable"));
static F__616: [sdk__::schema::Field; 3] = [sdk__::schema::Field { name: "code", optional: false, node: &S__Code }, sdk__::schema::Field { name: "reason", optional: false, node: &S__Reason }, sdk__::schema::Field { name: "status", optional: false, node: &N__615 }];
static N__617: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("slots"));
static N__618: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("seconds"));
static I__619: [&sdk__::schema::Node; 2] = [&N__617, &N__618];
static P__620: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(0);
static P__621: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(1);
static B__622: [sdk__::schema::Branch; 4] = [sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Literal(sdk__::schema::Literal::Text("slots")), next: ::core::option::Option::Some(&P__620) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Literal(sdk__::schema::Literal::Text("seconds")), next: ::core::option::Option::Some(&P__621) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Other, next: ::core::option::Option::None }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::NotApplicable, next: ::core::option::Option::None }];
static P__623: sdk__::schema::Plan = sdk__::schema::Plan::Test(sdk__::schema::Test::ScalarLiteral, "", &B__622);
static F__624: [sdk__::schema::Field; 0] = [];
static I__625: [&sdk__::schema::Node; 2] = [&S__TimeInfoResponse_Unavailable, &S__TimeInfoResponse_Ok];
static P__626: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(1);
static P__627: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(0);
static B__628: [sdk__::schema::Branch; 3] = [sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Absent, next: ::core::option::Option::Some(&P__626) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Other, next: ::core::option::Option::Some(&P__627) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::NotApplicable, next: ::core::option::Option::None }];
static P__629: sdk__::schema::Plan = sdk__::schema::Plan::Test(sdk__::schema::Test::FieldLiteral, "code", &B__628);
static N__630: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("unavailable"));
static F__631: [sdk__::schema::Field; 3] = [sdk__::schema::Field { name: "code", optional: false, node: &S__Code }, sdk__::schema::Field { name: "reason", optional: false, node: &S__Reason }, sdk__::schema::Field { name: "status", optional: false, node: &N__630 }];
static N__632: sdk__::schema::Node = sdk__::schema::Node::List(&S__EraTiming);
static N__633: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("ok"));
static F__634: [sdk__::schema::Field; 5] = [sdk__::schema::Field { name: "current_epoch", optional: false, node: &sdk__::schema::UINT32 }, sdk__::schema::Field { name: "current_slot", optional: false, node: &sdk__::schema::UINT64 }, sdk__::schema::Field { name: "eras", optional: false, node: &N__632 }, sdk__::schema::Field { name: "genesis_time", optional: false, node: &sdk__::schema::INT64 }, sdk__::schema::Field { name: "status", optional: false, node: &N__633 }];
static N__635: sdk__::schema::Node = sdk__::schema::Node::Bytes(sdk__::schema::Size { min: 32, max: 32 });
static N__636: sdk__::schema::Node = sdk__::schema::Node::List(&S__SignedOp);
static F__637: [sdk__::schema::Field; 2] = [sdk__::schema::Field { name: "fork_digest", optional: false, node: &N__635 }, sdk__::schema::Field { name: "ops", optional: false, node: &N__636 }];
static F__638: [sdk__::schema::Field; 1] = [sdk__::schema::Field { name: "hash", optional: false, node: &S__Hash }];
static I__639: [&sdk__::schema::Node; 3] = [&S__TransactionResponse_NotFound, &S__TransactionResponse_Ok, &S__TransactionResponse_Unavailable];
static P__640: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(1);
static P__641: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(0);
static B__642: [sdk__::schema::Branch; 5] = [sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Absent, next: ::core::option::Option::None }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Literal(sdk__::schema::Literal::Text("ok")), next: ::core::option::Option::Some(&P__640) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Literal(sdk__::schema::Literal::Text("not-found")), next: ::core::option::Option::Some(&P__641) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Other, next: ::core::option::Option::None }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::NotApplicable, next: ::core::option::Option::None }];
static P__643: sdk__::schema::Plan = sdk__::schema::Plan::Test(sdk__::schema::Test::FieldLiteral, "status", &B__642);
static P__644: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(2);
static B__645: [sdk__::schema::Branch; 3] = [sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Absent, next: ::core::option::Option::Some(&P__643) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Other, next: ::core::option::Option::Some(&P__644) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::NotApplicable, next: ::core::option::Option::None }];
static P__646: sdk__::schema::Plan = sdk__::schema::Plan::Test(sdk__::schema::Test::FieldLiteral, "code", &B__645);
static N__647: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("not-found"));
static F__648: [sdk__::schema::Field; 1] = [sdk__::schema::Field { name: "status", optional: false, node: &N__647 }];
static N__649: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("ok"));
static F__650: [sdk__::schema::Field; 2] = [sdk__::schema::Field { name: "status", optional: false, node: &N__649 }, sdk__::schema::Field { name: "transaction", optional: false, node: &S__TransactionData }];
static N__651: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("unavailable"));
static F__652: [sdk__::schema::Field; 3] = [sdk__::schema::Field { name: "code", optional: false, node: &S__Code }, sdk__::schema::Field { name: "reason", optional: false, node: &S__Reason }, sdk__::schema::Field { name: "status", optional: false, node: &N__651 }];
static N__653: sdk__::schema::Node = sdk__::schema::Node::List(&S__Key);
static F__654: [sdk__::schema::Field; 6] = [sdk__::schema::Field { name: "amount", optional: false, node: &sdk__::schema::UINT64 }, sdk__::schema::Field { name: "change_public_key", optional: false, node: &S__Key }, sdk__::schema::Field { name: "funding_public_keys", optional: false, node: &N__653 }, sdk__::schema::Field { name: "recipient_public_key", optional: false, node: &S__Key }, sdk__::schema::Field { name: "request_id", optional: false, node: &S__RequestId }, sdk__::schema::Field { name: "tip", optional: true, node: &S__HeaderId }];
static I__655: [&sdk__::schema::Node; 2] = [&S__TransferFundsResponse_Submitted, &S__TransferFundsResponse_Unavailable];
static P__656: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(0);
static P__657: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(1);
static B__658: [sdk__::schema::Branch; 3] = [sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Absent, next: ::core::option::Option::Some(&P__656) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Other, next: ::core::option::Option::Some(&P__657) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::NotApplicable, next: ::core::option::Option::None }];
static P__659: sdk__::schema::Plan = sdk__::schema::Plan::Test(sdk__::schema::Test::FieldLiteral, "code", &B__658);
static N__660: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("submitted"));
static F__661: [sdk__::schema::Field; 2] = [sdk__::schema::Field { name: "status", optional: false, node: &N__660 }, sdk__::schema::Field { name: "tx_hash", optional: false, node: &S__Hash }];
static N__662: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("unavailable"));
static F__663: [sdk__::schema::Field; 3] = [sdk__::schema::Field { name: "code", optional: false, node: &S__Code }, sdk__::schema::Field { name: "reason", optional: false, node: &S__Reason }, sdk__::schema::Field { name: "status", optional: false, node: &N__662 }];
static N__664: sdk__::schema::Node = sdk__::schema::Node::List(&S__NoteId);
static N__665: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("transfer"));
static N__666: sdk__::schema::Node = sdk__::schema::Node::List(&S__Note);
static F__667: [sdk__::schema::Field; 3] = [sdk__::schema::Field { name: "inputs", optional: false, node: &N__664 }, sdk__::schema::Field { name: "kind", optional: false, node: &N__665 }, sdk__::schema::Field { name: "outputs", optional: false, node: &N__666 }];
static F__668: [sdk__::schema::Field; 2] = [sdk__::schema::Field { name: "header", optional: false, node: &S__Header }, sdk__::schema::Field { name: "signature", optional: false, node: &S__Signature }];
static F__669: [sdk__::schema::Field; 3] = [sdk__::schema::Field { name: "note", optional: false, node: &S__Note }, sdk__::schema::Field { name: "op_id", optional: false, node: &S__Hash }, sdk__::schema::Field { name: "output_index", optional: false, node: &sdk__::schema::UINT64 }];
static N__670: sdk__::schema::Node = sdk__::schema::Node::List(&S__Key);
static N__671: sdk__::schema::Node = sdk__::schema::Node::List(&S__Op);
static F__672: [sdk__::schema::Field; 6] = [sdk__::schema::Field { name: "change_public_key", optional: false, node: &S__Key }, sdk__::schema::Field { name: "funding_public_keys", optional: false, node: &N__670 }, sdk__::schema::Field { name: "max_tx_fee", optional: false, node: &sdk__::schema::UINT64 }, sdk__::schema::Field { name: "ops", optional: false, node: &N__671 }, sdk__::schema::Field { name: "priority_fee_percent", optional: true, node: &sdk__::schema::UINT64 }, sdk__::schema::Field { name: "tip", optional: true, node: &S__HeaderId }];
static I__673: [&sdk__::schema::Node; 2] = [&S__WalletFundTxResponse_Unavailable, &S__WalletFundTxResponse_Ok];
static P__674: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(1);
static P__675: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(0);
static B__676: [sdk__::schema::Branch; 3] = [sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Absent, next: ::core::option::Option::Some(&P__674) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Other, next: ::core::option::Option::Some(&P__675) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::NotApplicable, next: ::core::option::Option::None }];
static P__677: sdk__::schema::Plan = sdk__::schema::Plan::Test(sdk__::schema::Test::FieldLiteral, "code", &B__676);
static N__678: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("unavailable"));
static F__679: [sdk__::schema::Field; 3] = [sdk__::schema::Field { name: "code", optional: false, node: &S__Code }, sdk__::schema::Field { name: "reason", optional: false, node: &S__Reason }, sdk__::schema::Field { name: "status", optional: false, node: &N__678 }];
static N__680: sdk__::schema::Node = sdk__::schema::Node::Bytes(sdk__::schema::Size { min: 32, max: 32 });
static N__681: sdk__::schema::Node = sdk__::schema::Node::List(&S__Op);
static N__682: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("ok"));
static F__683: [sdk__::schema::Field; 5] = [sdk__::schema::Field { name: "fork_digest", optional: false, node: &N__680 }, sdk__::schema::Field { name: "ops", optional: false, node: &N__681 }, sdk__::schema::Field { name: "status", optional: false, node: &N__682 }, sdk__::schema::Field { name: "tip", optional: false, node: &S__HeaderId }, sdk__::schema::Field { name: "transfer_proof", optional: true, node: &S__OpProof }];
static F__684: [sdk__::schema::Field; 2] = [sdk__::schema::Field { name: "id", optional: false, node: &S__NoteId }, sdk__::schema::Field { name: "value", optional: false, node: &sdk__::schema::UINT64 }];
static F__685: [sdk__::schema::Field; 2] = [sdk__::schema::Field { name: "address", optional: false, node: &S__Key }, sdk__::schema::Field { name: "tip", optional: true, node: &S__HeaderId }];
static I__686: [&sdk__::schema::Node; 3] = [&S__WalletNotesResponse_NotFound, &S__WalletNotesResponse_Unavailable, &S__WalletNotesResponse_Ok];
static P__687: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(0);
static P__688: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(2);
static B__689: [sdk__::schema::Branch; 3] = [sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Absent, next: ::core::option::Option::Some(&P__687) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Other, next: ::core::option::Option::Some(&P__688) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::NotApplicable, next: ::core::option::Option::None }];
static P__690: sdk__::schema::Plan = sdk__::schema::Plan::Test(sdk__::schema::Test::FieldLiteral, "notes", &B__689);
static P__691: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(1);
static B__692: [sdk__::schema::Branch; 3] = [sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Absent, next: ::core::option::Option::Some(&P__690) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Other, next: ::core::option::Option::Some(&P__691) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::NotApplicable, next: ::core::option::Option::None }];
static P__693: sdk__::schema::Plan = sdk__::schema::Plan::Test(sdk__::schema::Test::FieldLiteral, "code", &B__692);
static N__694: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("not-found"));
static F__695: [sdk__::schema::Field; 1] = [sdk__::schema::Field { name: "status", optional: false, node: &N__694 }];
static N__696: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("unavailable"));
static F__697: [sdk__::schema::Field; 3] = [sdk__::schema::Field { name: "code", optional: false, node: &S__Code }, sdk__::schema::Field { name: "reason", optional: false, node: &S__Reason }, sdk__::schema::Field { name: "status", optional: false, node: &N__696 }];
static N__698: sdk__::schema::Node = sdk__::schema::Node::List(&S__WalletNote);
static N__699: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("ok"));
static F__700: [sdk__::schema::Field; 3] = [sdk__::schema::Field { name: "notes", optional: false, node: &N__698 }, sdk__::schema::Field { name: "status", optional: false, node: &N__699 }, sdk__::schema::Field { name: "tip", optional: false, node: &S__HeaderId }];
static N__701: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("zk-and-ed25519"));
static F__702: [sdk__::schema::Field; 3] = [sdk__::schema::Field { name: "ed25519_signature", optional: false, node: &S__Signature }, sdk__::schema::Field { name: "kind", optional: false, node: &N__701 }, sdk__::schema::Field { name: "zk_signature", optional: false, node: &S__Groth16Proof }];
static N__703: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("zk"));
static F__704: [sdk__::schema::Field; 2] = [sdk__::schema::Field { name: "kind", optional: false, node: &N__703 }, sdk__::schema::Field { name: "signature", optional: false, node: &S__Groth16Proof }];
}
#[rustfmt::skip]
pub mod blockchain_public_read {
use ::logos_sdk as sdk__;
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BlockEffects {
    pub block: ::std::vec::Vec<OperationEffects>,
    pub header_id: Hash,
    pub parent_id: Hash,
    pub slot: u64,
    pub transactions: ::std::vec::Vec<TransactionEffects>,
}
impl sdk__::typed::Encode for BlockEffects { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 5usize); sdk__::cbor::write_text(s__, "slot"); sdk__::cbor::write_uint(s__, *(&self.slot)); sdk__::cbor::write_text(s__, "block"); { let l1__ = &self.block; sdk__::cbor::write_array_head(s__, l1__.len()); for x1__ in l1__.iter() { sdk__::typed::Encode::encode(x1__, s__); } } sdk__::cbor::write_text(s__, "header_id"); sdk__::typed::Encode::encode(&self.header_id, s__); sdk__::cbor::write_text(s__, "parent_id"); sdk__::typed::Encode::encode(&self.parent_id, s__); sdk__::cbor::write_text(s__, "transactions"); { let l1__ = &self.transactions; sdk__::cbor::write_array_head(s__, l1__.len()); for x1__ in l1__.iter() { sdk__::typed::Encode::encode(x1__, s__); } }  } }
impl sdk__::typed::FromValid for BlockEffects { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { block: { let xs1__ = (v__.get("block")?).as_array()?; let mut o1__: ::std::vec::Vec<OperationEffects> = ::std::vec::Vec::with_capacity(xs1__.len()); for x1__ in xs1__ { o1__.push(<OperationEffects as sdk__::typed::FromValid>::from_valid(x1__)?); } o1__ }, header_id: <Hash as sdk__::typed::FromValid>::from_valid(v__.get("header_id")?)?, parent_id: <Hash as sdk__::typed::FromValid>::from_valid(v__.get("parent_id")?)?, slot: (v__.get("slot")?).as_u64()?, transactions: { let xs1__ = (v__.get("transactions")?).as_array()?; let mut o1__: ::std::vec::Vec<TransactionEffects> = ::std::vec::Vec::with_capacity(xs1__.len()); for x1__ in xs1__ { o1__.push(<TransactionEffects as sdk__::typed::FromValid>::from_valid(x1__)?); } o1__ }, }) } }
impl sdk__::wipe::Wipe for BlockEffects { fn wipe(&mut self) { { let l1__ = &mut self.block; for x1__ in l1__.iter_mut() { sdk__::wipe::Wipe::wipe(x1__); } sdk__::typed::wipe_storage(l1__); } sdk__::wipe::Wipe::wipe(&mut self.header_id); sdk__::wipe::Wipe::wipe(&mut self.parent_id); sdk__::wipe::Wipe::wipe(&mut self.slot); { let l1__ = &mut self.transactions; for x1__ in l1__.iter_mut() { sdk__::wipe::Wipe::wipe(x1__); } sdk__::typed::wipe_storage(l1__); } } }
impl sdk__::typed::Typed for BlockEffects { fn schema() -> &'static sdk__::schema::Node { &S__BlockEffects } }
pub static S__BlockEffects: sdk__::schema::Node = sdk__::schema::Node::Map(&F__3);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ChainEffectsRequest {
    pub from_slot: u64,
    pub tip: ::core::option::Option<Hash>,
}
impl sdk__::typed::Encode for ChainEffectsRequest { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 1usize + usize::from(self.tip.is_some())); if let ::core::option::Option::Some(x1__) = &self.tip { sdk__::cbor::write_text(s__, "tip"); sdk__::typed::Encode::encode(x1__, s__); } sdk__::cbor::write_text(s__, "from_slot"); sdk__::cbor::write_uint(s__, *(&self.from_slot));  } }
impl sdk__::typed::FromValid for ChainEffectsRequest { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { from_slot: (v__.get("from_slot")?).as_u64()?, tip: match v__.get("tip") { ::core::option::Option::Some(x1__) => ::core::option::Option::Some(<Hash as sdk__::typed::FromValid>::from_valid(x1__)?), ::core::option::Option::None => ::core::option::Option::None }, }) } }
impl sdk__::wipe::Wipe for ChainEffectsRequest { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.from_slot); if let ::core::option::Option::Some(x1__) = &mut self.tip { sdk__::wipe::Wipe::wipe(x1__); } self.tip = ::core::option::Option::None; } }
impl sdk__::typed::Typed for ChainEffectsRequest { fn schema() -> &'static sdk__::schema::Node { &S__ChainEffectsRequest } }
pub static S__ChainEffectsRequest: sdk__::schema::Node = sdk__::schema::Node::Map(&F__4);
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ChainEffectsResponse {
    NotFound(ChainEffectsResponse_NotFound),
    Unavailable(ChainEffectsResponse_Unavailable),
    Ok(ChainEffectsResponse_Ok),
}
impl sdk__::typed::Encode for ChainEffectsResponse { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { match self { Self::NotFound(x1__) => { sdk__::typed::Encode::encode(x1__, s__); } Self::Unavailable(x1__) => { sdk__::typed::Encode::encode(x1__, s__); } Self::Ok(x1__) => { sdk__::typed::Encode::encode(x1__, s__); } } } }
impl sdk__::typed::FromValid for ChainEffectsResponse { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { match sdk__::schema::select_arm(&S__ChainEffectsResponse, v__)? { 0 => ::core::option::Option::Some(Self::NotFound(<ChainEffectsResponse_NotFound as sdk__::typed::FromValid>::from_valid(v__)?)), 1 => ::core::option::Option::Some(Self::Unavailable(<ChainEffectsResponse_Unavailable as sdk__::typed::FromValid>::from_valid(v__)?)), 2 => ::core::option::Option::Some(Self::Ok(<ChainEffectsResponse_Ok as sdk__::typed::FromValid>::from_valid(v__)?)), _ => ::core::option::Option::None } } }
impl sdk__::wipe::Wipe for ChainEffectsResponse { fn wipe(&mut self) { match self { Self::NotFound(x1__) => { sdk__::wipe::Wipe::wipe(x1__); } Self::Unavailable(x1__) => { sdk__::wipe::Wipe::wipe(x1__); } Self::Ok(x1__) => { sdk__::wipe::Wipe::wipe(x1__); } }} }
impl sdk__::typed::Typed for ChainEffectsResponse { fn schema() -> &'static sdk__::schema::Node { &S__ChainEffectsResponse } }
pub static S__ChainEffectsResponse: sdk__::schema::Node = sdk__::schema::Node::Choice(&I__5, &P__12);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ChainEffectsResponse_NotFound {
}
impl sdk__::typed::Encode for ChainEffectsResponse_NotFound { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 1usize); sdk__::cbor::write_text(s__, "status"); sdk__::cbor::write_text(s__, "not-found");  } }
impl sdk__::typed::FromValid for ChainEffectsResponse_NotFound { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { }) } }
impl sdk__::wipe::Wipe for ChainEffectsResponse_NotFound { fn wipe(&mut self) { } }
impl sdk__::typed::Typed for ChainEffectsResponse_NotFound { fn schema() -> &'static sdk__::schema::Node { &S__ChainEffectsResponse_NotFound } }
static S__ChainEffectsResponse_NotFound: sdk__::schema::Node = sdk__::schema::Node::Map(&F__14);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ChainEffectsResponse_Unavailable {
    pub code: Code,
    pub reason: Reason,
}
impl sdk__::typed::Encode for ChainEffectsResponse_Unavailable { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 3usize); sdk__::cbor::write_text(s__, "code"); sdk__::typed::Encode::encode(&self.code, s__); sdk__::cbor::write_text(s__, "reason"); sdk__::typed::Encode::encode(&self.reason, s__); sdk__::cbor::write_text(s__, "status"); sdk__::cbor::write_text(s__, "unavailable");  } }
impl sdk__::typed::FromValid for ChainEffectsResponse_Unavailable { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { code: <Code as sdk__::typed::FromValid>::from_valid(v__.get("code")?)?, reason: <Reason as sdk__::typed::FromValid>::from_valid(v__.get("reason")?)?, }) } }
impl sdk__::wipe::Wipe for ChainEffectsResponse_Unavailable { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.code); sdk__::wipe::Wipe::wipe(&mut self.reason); } }
impl sdk__::typed::Typed for ChainEffectsResponse_Unavailable { fn schema() -> &'static sdk__::schema::Node { &S__ChainEffectsResponse_Unavailable } }
static S__ChainEffectsResponse_Unavailable: sdk__::schema::Node = sdk__::schema::Node::Map(&F__16);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ChainEffectsResponse_Ok {
    pub blocks: ::std::vec::Vec<BlockEffects>,
    pub lib: Hash,
    pub lib_slot: u64,
    pub next_slot: ::core::option::Option<u64>,
    pub tip: Hash,
}
impl sdk__::typed::Encode for ChainEffectsResponse_Ok { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 5usize + usize::from(self.next_slot.is_some())); sdk__::cbor::write_text(s__, "lib"); sdk__::typed::Encode::encode(&self.lib, s__); sdk__::cbor::write_text(s__, "tip"); sdk__::typed::Encode::encode(&self.tip, s__); sdk__::cbor::write_text(s__, "blocks"); { let l1__ = &self.blocks; sdk__::cbor::write_array_head(s__, l1__.len()); for x1__ in l1__.iter() { sdk__::typed::Encode::encode(x1__, s__); } } sdk__::cbor::write_text(s__, "status"); sdk__::cbor::write_text(s__, "ok"); sdk__::cbor::write_text(s__, "lib_slot"); sdk__::cbor::write_uint(s__, *(&self.lib_slot)); if let ::core::option::Option::Some(x1__) = &self.next_slot { sdk__::cbor::write_text(s__, "next_slot"); sdk__::cbor::write_uint(s__, *(x1__)); }  } }
impl sdk__::typed::FromValid for ChainEffectsResponse_Ok { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { blocks: { let xs1__ = (v__.get("blocks")?).as_array()?; let mut o1__: ::std::vec::Vec<BlockEffects> = ::std::vec::Vec::with_capacity(xs1__.len()); for x1__ in xs1__ { o1__.push(<BlockEffects as sdk__::typed::FromValid>::from_valid(x1__)?); } o1__ }, lib: <Hash as sdk__::typed::FromValid>::from_valid(v__.get("lib")?)?, lib_slot: (v__.get("lib_slot")?).as_u64()?, next_slot: match v__.get("next_slot") { ::core::option::Option::Some(x1__) => ::core::option::Option::Some((x1__).as_u64()?), ::core::option::Option::None => ::core::option::Option::None }, tip: <Hash as sdk__::typed::FromValid>::from_valid(v__.get("tip")?)?, }) } }
impl sdk__::wipe::Wipe for ChainEffectsResponse_Ok { fn wipe(&mut self) { { let l1__ = &mut self.blocks; for x1__ in l1__.iter_mut() { sdk__::wipe::Wipe::wipe(x1__); } sdk__::typed::wipe_storage(l1__); } sdk__::wipe::Wipe::wipe(&mut self.lib); sdk__::wipe::Wipe::wipe(&mut self.lib_slot); if let ::core::option::Option::Some(x1__) = &mut self.next_slot { sdk__::wipe::Wipe::wipe(x1__); } self.next_slot = ::core::option::Option::None; sdk__::wipe::Wipe::wipe(&mut self.tip); } }
impl sdk__::typed::Typed for ChainEffectsResponse_Ok { fn schema() -> &'static sdk__::schema::Node { &S__ChainEffectsResponse_Ok } }
static S__ChainEffectsResponse_Ok: sdk__::schema::Node = sdk__::schema::Node::Map(&F__19);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ChainMovedEvent {
    pub lib: Hash,
    pub lib_slot: u64,
    pub tip: Hash,
    pub tip_slot: u64,
}
impl sdk__::typed::Encode for ChainMovedEvent { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 4usize); sdk__::cbor::write_text(s__, "lib"); sdk__::typed::Encode::encode(&self.lib, s__); sdk__::cbor::write_text(s__, "tip"); sdk__::typed::Encode::encode(&self.tip, s__); sdk__::cbor::write_text(s__, "lib_slot"); sdk__::cbor::write_uint(s__, *(&self.lib_slot)); sdk__::cbor::write_text(s__, "tip_slot"); sdk__::cbor::write_uint(s__, *(&self.tip_slot));  } }
impl sdk__::typed::FromValid for ChainMovedEvent { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { lib: <Hash as sdk__::typed::FromValid>::from_valid(v__.get("lib")?)?, lib_slot: (v__.get("lib_slot")?).as_u64()?, tip: <Hash as sdk__::typed::FromValid>::from_valid(v__.get("tip")?)?, tip_slot: (v__.get("tip_slot")?).as_u64()?, }) } }
impl sdk__::wipe::Wipe for ChainMovedEvent { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.lib); sdk__::wipe::Wipe::wipe(&mut self.lib_slot); sdk__::wipe::Wipe::wipe(&mut self.tip); sdk__::wipe::Wipe::wipe(&mut self.tip_slot); } }
impl sdk__::typed::Typed for ChainMovedEvent { fn schema() -> &'static sdk__::schema::Node { &S__ChainMovedEvent } }
impl sdk__::provider::Event for ChainMovedEvent { const EVENT_ID: &'static ::core::ffi::CStr = c"blockchain_public_read.chain_moved_event"; }
pub static S__ChainMovedEvent: sdk__::schema::Node = sdk__::schema::Node::Map(&F__20);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ChannelViewRequest {
    pub channel_id: Hash,
}
impl sdk__::typed::Encode for ChannelViewRequest { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 1usize); sdk__::cbor::write_text(s__, "channel_id"); sdk__::typed::Encode::encode(&self.channel_id, s__);  } }
impl sdk__::typed::FromValid for ChannelViewRequest { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { channel_id: <Hash as sdk__::typed::FromValid>::from_valid(v__.get("channel_id")?)?, }) } }
impl sdk__::wipe::Wipe for ChannelViewRequest { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.channel_id); } }
impl sdk__::typed::Typed for ChannelViewRequest { fn schema() -> &'static sdk__::schema::Node { &S__ChannelViewRequest } }
pub static S__ChannelViewRequest: sdk__::schema::Node = sdk__::schema::Node::Map(&F__21);
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ChannelViewResponse {
    NotFound(ChannelViewResponse_NotFound),
    Unavailable(ChannelViewResponse_Unavailable),
    Ok(ChannelViewResponse_Ok),
}
impl sdk__::typed::Encode for ChannelViewResponse { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { match self { Self::NotFound(x1__) => { sdk__::typed::Encode::encode(x1__, s__); } Self::Unavailable(x1__) => { sdk__::typed::Encode::encode(x1__, s__); } Self::Ok(x1__) => { sdk__::typed::Encode::encode(x1__, s__); } } } }
impl sdk__::typed::FromValid for ChannelViewResponse { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { match sdk__::schema::select_arm(&S__ChannelViewResponse, v__)? { 0 => ::core::option::Option::Some(Self::NotFound(<ChannelViewResponse_NotFound as sdk__::typed::FromValid>::from_valid(v__)?)), 1 => ::core::option::Option::Some(Self::Unavailable(<ChannelViewResponse_Unavailable as sdk__::typed::FromValid>::from_valid(v__)?)), 2 => ::core::option::Option::Some(Self::Ok(<ChannelViewResponse_Ok as sdk__::typed::FromValid>::from_valid(v__)?)), _ => ::core::option::Option::None } } }
impl sdk__::wipe::Wipe for ChannelViewResponse { fn wipe(&mut self) { match self { Self::NotFound(x1__) => { sdk__::wipe::Wipe::wipe(x1__); } Self::Unavailable(x1__) => { sdk__::wipe::Wipe::wipe(x1__); } Self::Ok(x1__) => { sdk__::wipe::Wipe::wipe(x1__); } }} }
impl sdk__::typed::Typed for ChannelViewResponse { fn schema() -> &'static sdk__::schema::Node { &S__ChannelViewResponse } }
pub static S__ChannelViewResponse: sdk__::schema::Node = sdk__::schema::Node::Choice(&I__22, &P__29);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ChannelViewResponse_NotFound {
}
impl sdk__::typed::Encode for ChannelViewResponse_NotFound { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 1usize); sdk__::cbor::write_text(s__, "status"); sdk__::cbor::write_text(s__, "not-found");  } }
impl sdk__::typed::FromValid for ChannelViewResponse_NotFound { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { }) } }
impl sdk__::wipe::Wipe for ChannelViewResponse_NotFound { fn wipe(&mut self) { } }
impl sdk__::typed::Typed for ChannelViewResponse_NotFound { fn schema() -> &'static sdk__::schema::Node { &S__ChannelViewResponse_NotFound } }
static S__ChannelViewResponse_NotFound: sdk__::schema::Node = sdk__::schema::Node::Map(&F__31);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ChannelViewResponse_Unavailable {
    pub code: Code,
    pub reason: Reason,
}
impl sdk__::typed::Encode for ChannelViewResponse_Unavailable { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 3usize); sdk__::cbor::write_text(s__, "code"); sdk__::typed::Encode::encode(&self.code, s__); sdk__::cbor::write_text(s__, "reason"); sdk__::typed::Encode::encode(&self.reason, s__); sdk__::cbor::write_text(s__, "status"); sdk__::cbor::write_text(s__, "unavailable");  } }
impl sdk__::typed::FromValid for ChannelViewResponse_Unavailable { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { code: <Code as sdk__::typed::FromValid>::from_valid(v__.get("code")?)?, reason: <Reason as sdk__::typed::FromValid>::from_valid(v__.get("reason")?)?, }) } }
impl sdk__::wipe::Wipe for ChannelViewResponse_Unavailable { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.code); sdk__::wipe::Wipe::wipe(&mut self.reason); } }
impl sdk__::typed::Typed for ChannelViewResponse_Unavailable { fn schema() -> &'static sdk__::schema::Node { &S__ChannelViewResponse_Unavailable } }
static S__ChannelViewResponse_Unavailable: sdk__::schema::Node = sdk__::schema::Node::Map(&F__33);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ChannelViewResponse_Ok {
    pub accredited_keys: ::std::vec::Vec<PublicKey>,
    pub config_tip_hash: Hash,
    pub configuration_threshold: u16,
    pub posting_timeframe: u32,
    pub posting_timeout: u32,
    pub tip: Hash,
    pub tip_message: Hash,
    pub tip_sequencer: u16,
    pub tip_sequencer_starting_slot: u64,
    pub tip_slot: u64,
    pub transfer_threshold: u16,
}
impl sdk__::typed::Encode for ChannelViewResponse_Ok { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 12usize); sdk__::cbor::write_text(s__, "tip"); sdk__::typed::Encode::encode(&self.tip, s__); sdk__::cbor::write_text(s__, "status"); sdk__::cbor::write_text(s__, "ok"); sdk__::cbor::write_text(s__, "tip_slot"); sdk__::cbor::write_uint(s__, *(&self.tip_slot)); sdk__::cbor::write_text(s__, "tip_message"); sdk__::typed::Encode::encode(&self.tip_message, s__); sdk__::cbor::write_text(s__, "tip_sequencer"); sdk__::cbor::write_uint(s__, u64::from(*(&self.tip_sequencer))); sdk__::cbor::write_text(s__, "accredited_keys"); { let l1__ = &self.accredited_keys; sdk__::cbor::write_array_head(s__, l1__.len()); for x1__ in l1__.iter() { sdk__::typed::Encode::encode(x1__, s__); } } sdk__::cbor::write_text(s__, "config_tip_hash"); sdk__::typed::Encode::encode(&self.config_tip_hash, s__); sdk__::cbor::write_text(s__, "posting_timeout"); sdk__::cbor::write_uint(s__, u64::from(*(&self.posting_timeout))); sdk__::cbor::write_text(s__, "posting_timeframe"); sdk__::cbor::write_uint(s__, u64::from(*(&self.posting_timeframe))); sdk__::cbor::write_text(s__, "transfer_threshold"); sdk__::cbor::write_uint(s__, u64::from(*(&self.transfer_threshold))); sdk__::cbor::write_text(s__, "configuration_threshold"); sdk__::cbor::write_uint(s__, u64::from(*(&self.configuration_threshold))); sdk__::cbor::write_text(s__, "tip_sequencer_starting_slot"); sdk__::cbor::write_uint(s__, *(&self.tip_sequencer_starting_slot));  } }
impl sdk__::typed::FromValid for ChannelViewResponse_Ok { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { accredited_keys: { let xs1__ = (v__.get("accredited_keys")?).as_array()?; let mut o1__: ::std::vec::Vec<PublicKey> = ::std::vec::Vec::with_capacity(xs1__.len()); for x1__ in xs1__ { o1__.push(<PublicKey as sdk__::typed::FromValid>::from_valid(x1__)?); } o1__ }, config_tip_hash: <Hash as sdk__::typed::FromValid>::from_valid(v__.get("config_tip_hash")?)?, configuration_threshold: <u16>::try_from((v__.get("configuration_threshold")?).as_u64()?).ok()?, posting_timeframe: <u32>::try_from((v__.get("posting_timeframe")?).as_u64()?).ok()?, posting_timeout: <u32>::try_from((v__.get("posting_timeout")?).as_u64()?).ok()?, tip: <Hash as sdk__::typed::FromValid>::from_valid(v__.get("tip")?)?, tip_message: <Hash as sdk__::typed::FromValid>::from_valid(v__.get("tip_message")?)?, tip_sequencer: <u16>::try_from((v__.get("tip_sequencer")?).as_u64()?).ok()?, tip_sequencer_starting_slot: (v__.get("tip_sequencer_starting_slot")?).as_u64()?, tip_slot: (v__.get("tip_slot")?).as_u64()?, transfer_threshold: <u16>::try_from((v__.get("transfer_threshold")?).as_u64()?).ok()?, }) } }
impl sdk__::wipe::Wipe for ChannelViewResponse_Ok { fn wipe(&mut self) { { let l1__ = &mut self.accredited_keys; for x1__ in l1__.iter_mut() { sdk__::wipe::Wipe::wipe(x1__); } sdk__::typed::wipe_storage(l1__); } sdk__::wipe::Wipe::wipe(&mut self.config_tip_hash); sdk__::wipe::Wipe::wipe(&mut self.configuration_threshold); sdk__::wipe::Wipe::wipe(&mut self.posting_timeframe); sdk__::wipe::Wipe::wipe(&mut self.posting_timeout); sdk__::wipe::Wipe::wipe(&mut self.tip); sdk__::wipe::Wipe::wipe(&mut self.tip_message); sdk__::wipe::Wipe::wipe(&mut self.tip_sequencer); sdk__::wipe::Wipe::wipe(&mut self.tip_sequencer_starting_slot); sdk__::wipe::Wipe::wipe(&mut self.tip_slot); sdk__::wipe::Wipe::wipe(&mut self.transfer_threshold); } }
impl sdk__::typed::Typed for ChannelViewResponse_Ok { fn schema() -> &'static sdk__::schema::Node { &S__ChannelViewResponse_Ok } }
static S__ChannelViewResponse_Ok: sdk__::schema::Node = sdk__::schema::Node::Map(&F__36);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Code(pub sdk__::typed::BoundedText<1, 64>);
impl sdk__::typed::Encode for Code { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_text(s__, (&self.0).as_str()); } }
impl sdk__::typed::FromValid for Code { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self(<sdk__::typed::BoundedText<1, 64>>::new((v__).as_str()?).ok()?)) } }
impl sdk__::wipe::Wipe for Code { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.0);} }
impl sdk__::typed::Typed for Code { fn schema() -> &'static sdk__::schema::Node { &S__Code } }
pub static S__Code: sdk__::schema::Node = sdk__::schema::Node::Text(sdk__::schema::Size { min: 1, max: 64 });
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Hash(pub [u8; 32]);
impl sdk__::typed::Encode for Hash { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_bytes(s__, &self.0); } }
impl sdk__::typed::FromValid for Hash { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self(<[u8; 32]>::try_from((v__).as_bytes()?).ok()?)) } }
impl sdk__::wipe::Wipe for Hash { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.0);} }
impl sdk__::typed::Typed for Hash { fn schema() -> &'static sdk__::schema::Node { &S__Hash } }
pub static S__Hash: sdk__::schema::Node = sdk__::schema::Node::Bytes(sdk__::schema::Size { min: 32, max: 32 });
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Kind(pub sdk__::typed::BoundedText<1, 64>);
impl sdk__::typed::Encode for Kind { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_text(s__, (&self.0).as_str()); } }
impl sdk__::typed::FromValid for Kind { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self(<sdk__::typed::BoundedText<1, 64>>::new((v__).as_str()?).ok()?)) } }
impl sdk__::wipe::Wipe for Kind { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.0);} }
impl sdk__::typed::Typed for Kind { fn schema() -> &'static sdk__::schema::Node { &S__Kind } }
pub static S__Kind: sdk__::schema::Node = sdk__::schema::Node::Text(sdk__::schema::Size { min: 1, max: 64 });
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MadeNote {
    pub output_index: u64,
    pub public_key: PublicKey,
    pub value: u64,
}
impl sdk__::typed::Encode for MadeNote { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 3usize); sdk__::cbor::write_text(s__, "value"); sdk__::cbor::write_uint(s__, *(&self.value)); sdk__::cbor::write_text(s__, "public_key"); sdk__::typed::Encode::encode(&self.public_key, s__); sdk__::cbor::write_text(s__, "output_index"); sdk__::cbor::write_uint(s__, *(&self.output_index));  } }
impl sdk__::typed::FromValid for MadeNote { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { output_index: (v__.get("output_index")?).as_u64()?, public_key: <PublicKey as sdk__::typed::FromValid>::from_valid(v__.get("public_key")?)?, value: (v__.get("value")?).as_u64()?, }) } }
impl sdk__::wipe::Wipe for MadeNote { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.output_index); sdk__::wipe::Wipe::wipe(&mut self.public_key); sdk__::wipe::Wipe::wipe(&mut self.value); } }
impl sdk__::typed::Typed for MadeNote { fn schema() -> &'static sdk__::schema::Node { &S__MadeNote } }
pub static S__MadeNote: sdk__::schema::Node = sdk__::schema::Node::Map(&F__37);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NoteId(pub [u8; 32]);
impl sdk__::typed::Encode for NoteId { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_bytes(s__, &self.0); } }
impl sdk__::typed::FromValid for NoteId { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self(<[u8; 32]>::try_from((v__).as_bytes()?).ok()?)) } }
impl sdk__::wipe::Wipe for NoteId { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.0);} }
impl sdk__::typed::Typed for NoteId { fn schema() -> &'static sdk__::schema::Node { &S__NoteId } }
pub static S__NoteId: sdk__::schema::Node = sdk__::schema::Node::Bytes(sdk__::schema::Size { min: 32, max: 32 });
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OperationEffects {
    pub channel_id: ::core::option::Option<Hash>,
    pub freed: ::std::vec::Vec<NoteId>,
    pub kind: Kind,
    pub locked: ::std::vec::Vec<NoteId>,
    pub made: ::std::vec::Vec<MadeNote>,
    pub op_id: ::core::option::Option<Hash>,
    pub spent: ::std::vec::Vec<NoteId>,
}
impl sdk__::typed::Encode for OperationEffects { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 5usize + usize::from(self.channel_id.is_some()) + usize::from(self.op_id.is_some())); sdk__::cbor::write_text(s__, "kind"); sdk__::typed::Encode::encode(&self.kind, s__); sdk__::cbor::write_text(s__, "made"); { let l1__ = &self.made; sdk__::cbor::write_array_head(s__, l1__.len()); for x1__ in l1__.iter() { sdk__::typed::Encode::encode(x1__, s__); } } sdk__::cbor::write_text(s__, "freed"); { let l1__ = &self.freed; sdk__::cbor::write_array_head(s__, l1__.len()); for x1__ in l1__.iter() { sdk__::typed::Encode::encode(x1__, s__); } } if let ::core::option::Option::Some(x1__) = &self.op_id { sdk__::cbor::write_text(s__, "op_id"); sdk__::typed::Encode::encode(x1__, s__); } sdk__::cbor::write_text(s__, "spent"); { let l1__ = &self.spent; sdk__::cbor::write_array_head(s__, l1__.len()); for x1__ in l1__.iter() { sdk__::typed::Encode::encode(x1__, s__); } } sdk__::cbor::write_text(s__, "locked"); { let l1__ = &self.locked; sdk__::cbor::write_array_head(s__, l1__.len()); for x1__ in l1__.iter() { sdk__::typed::Encode::encode(x1__, s__); } } if let ::core::option::Option::Some(x1__) = &self.channel_id { sdk__::cbor::write_text(s__, "channel_id"); sdk__::typed::Encode::encode(x1__, s__); }  } }
impl sdk__::typed::FromValid for OperationEffects { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { channel_id: match v__.get("channel_id") { ::core::option::Option::Some(x1__) => ::core::option::Option::Some(<Hash as sdk__::typed::FromValid>::from_valid(x1__)?), ::core::option::Option::None => ::core::option::Option::None }, freed: { let xs1__ = (v__.get("freed")?).as_array()?; let mut o1__: ::std::vec::Vec<NoteId> = ::std::vec::Vec::with_capacity(xs1__.len()); for x1__ in xs1__ { o1__.push(<NoteId as sdk__::typed::FromValid>::from_valid(x1__)?); } o1__ }, kind: <Kind as sdk__::typed::FromValid>::from_valid(v__.get("kind")?)?, locked: { let xs1__ = (v__.get("locked")?).as_array()?; let mut o1__: ::std::vec::Vec<NoteId> = ::std::vec::Vec::with_capacity(xs1__.len()); for x1__ in xs1__ { o1__.push(<NoteId as sdk__::typed::FromValid>::from_valid(x1__)?); } o1__ }, made: { let xs1__ = (v__.get("made")?).as_array()?; let mut o1__: ::std::vec::Vec<MadeNote> = ::std::vec::Vec::with_capacity(xs1__.len()); for x1__ in xs1__ { o1__.push(<MadeNote as sdk__::typed::FromValid>::from_valid(x1__)?); } o1__ }, op_id: match v__.get("op_id") { ::core::option::Option::Some(x1__) => ::core::option::Option::Some(<Hash as sdk__::typed::FromValid>::from_valid(x1__)?), ::core::option::Option::None => ::core::option::Option::None }, spent: { let xs1__ = (v__.get("spent")?).as_array()?; let mut o1__: ::std::vec::Vec<NoteId> = ::std::vec::Vec::with_capacity(xs1__.len()); for x1__ in xs1__ { o1__.push(<NoteId as sdk__::typed::FromValid>::from_valid(x1__)?); } o1__ }, }) } }
impl sdk__::wipe::Wipe for OperationEffects { fn wipe(&mut self) { if let ::core::option::Option::Some(x1__) = &mut self.channel_id { sdk__::wipe::Wipe::wipe(x1__); } self.channel_id = ::core::option::Option::None; { let l1__ = &mut self.freed; for x1__ in l1__.iter_mut() { sdk__::wipe::Wipe::wipe(x1__); } sdk__::typed::wipe_storage(l1__); } sdk__::wipe::Wipe::wipe(&mut self.kind); { let l1__ = &mut self.locked; for x1__ in l1__.iter_mut() { sdk__::wipe::Wipe::wipe(x1__); } sdk__::typed::wipe_storage(l1__); } { let l1__ = &mut self.made; for x1__ in l1__.iter_mut() { sdk__::wipe::Wipe::wipe(x1__); } sdk__::typed::wipe_storage(l1__); } if let ::core::option::Option::Some(x1__) = &mut self.op_id { sdk__::wipe::Wipe::wipe(x1__); } self.op_id = ::core::option::Option::None; { let l1__ = &mut self.spent; for x1__ in l1__.iter_mut() { sdk__::wipe::Wipe::wipe(x1__); } sdk__::typed::wipe_storage(l1__); } } }
impl sdk__::typed::Typed for OperationEffects { fn schema() -> &'static sdk__::schema::Node { &S__OperationEffects } }
pub static S__OperationEffects: sdk__::schema::Node = sdk__::schema::Node::Map(&F__42);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OperationGas {
    pub gas: u64,
    pub kind: Kind,
    pub per_key: bool,
}
impl sdk__::typed::Encode for OperationGas { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 3usize); sdk__::cbor::write_text(s__, "gas"); sdk__::cbor::write_uint(s__, *(&self.gas)); sdk__::cbor::write_text(s__, "kind"); sdk__::typed::Encode::encode(&self.kind, s__); sdk__::cbor::write_text(s__, "per_key"); sdk__::cbor::write_bool(s__, *(&self.per_key));  } }
impl sdk__::typed::FromValid for OperationGas { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { gas: (v__.get("gas")?).as_u64()?, kind: <Kind as sdk__::typed::FromValid>::from_valid(v__.get("kind")?)?, per_key: (v__.get("per_key")?).as_bool()?, }) } }
impl sdk__::wipe::Wipe for OperationGas { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.gas); sdk__::wipe::Wipe::wipe(&mut self.kind); sdk__::wipe::Wipe::wipe(&mut self.per_key); } }
impl sdk__::typed::Typed for OperationGas { fn schema() -> &'static sdk__::schema::Node { &S__OperationGas } }
pub static S__OperationGas: sdk__::schema::Node = sdk__::schema::Node::Map(&F__43);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PublicKey(pub [u8; 32]);
impl sdk__::typed::Encode for PublicKey { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_bytes(s__, &self.0); } }
impl sdk__::typed::FromValid for PublicKey { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self(<[u8; 32]>::try_from((v__).as_bytes()?).ok()?)) } }
impl sdk__::wipe::Wipe for PublicKey { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.0);} }
impl sdk__::typed::Typed for PublicKey { fn schema() -> &'static sdk__::schema::Node { &S__PublicKey } }
pub static S__PublicKey: sdk__::schema::Node = sdk__::schema::Node::Bytes(sdk__::schema::Size { min: 32, max: 32 });
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RawTransactionRequest {
    pub header_id: ::core::option::Option<Hash>,
    pub tx_hash: Hash,
}
impl sdk__::typed::Encode for RawTransactionRequest { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 1usize + usize::from(self.header_id.is_some())); sdk__::cbor::write_text(s__, "tx_hash"); sdk__::typed::Encode::encode(&self.tx_hash, s__); if let ::core::option::Option::Some(x1__) = &self.header_id { sdk__::cbor::write_text(s__, "header_id"); sdk__::typed::Encode::encode(x1__, s__); }  } }
impl sdk__::typed::FromValid for RawTransactionRequest { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { header_id: match v__.get("header_id") { ::core::option::Option::Some(x1__) => ::core::option::Option::Some(<Hash as sdk__::typed::FromValid>::from_valid(x1__)?), ::core::option::Option::None => ::core::option::Option::None }, tx_hash: <Hash as sdk__::typed::FromValid>::from_valid(v__.get("tx_hash")?)?, }) } }
impl sdk__::wipe::Wipe for RawTransactionRequest { fn wipe(&mut self) { if let ::core::option::Option::Some(x1__) = &mut self.header_id { sdk__::wipe::Wipe::wipe(x1__); } self.header_id = ::core::option::Option::None; sdk__::wipe::Wipe::wipe(&mut self.tx_hash); } }
impl sdk__::typed::Typed for RawTransactionRequest { fn schema() -> &'static sdk__::schema::Node { &S__RawTransactionRequest } }
pub static S__RawTransactionRequest: sdk__::schema::Node = sdk__::schema::Node::Map(&F__44);
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RawTransactionResponse {
    NotFound(RawTransactionResponse_NotFound),
    Unavailable(RawTransactionResponse_Unavailable),
    Ok(RawTransactionResponse_Ok),
}
impl sdk__::typed::Encode for RawTransactionResponse { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { match self { Self::NotFound(x1__) => { sdk__::typed::Encode::encode(x1__, s__); } Self::Unavailable(x1__) => { sdk__::typed::Encode::encode(x1__, s__); } Self::Ok(x1__) => { sdk__::typed::Encode::encode(x1__, s__); } } } }
impl sdk__::typed::FromValid for RawTransactionResponse { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { match sdk__::schema::select_arm(&S__RawTransactionResponse, v__)? { 0 => ::core::option::Option::Some(Self::NotFound(<RawTransactionResponse_NotFound as sdk__::typed::FromValid>::from_valid(v__)?)), 1 => ::core::option::Option::Some(Self::Unavailable(<RawTransactionResponse_Unavailable as sdk__::typed::FromValid>::from_valid(v__)?)), 2 => ::core::option::Option::Some(Self::Ok(<RawTransactionResponse_Ok as sdk__::typed::FromValid>::from_valid(v__)?)), _ => ::core::option::Option::None } } }
impl sdk__::wipe::Wipe for RawTransactionResponse { fn wipe(&mut self) { match self { Self::NotFound(x1__) => { sdk__::wipe::Wipe::wipe(x1__); } Self::Unavailable(x1__) => { sdk__::wipe::Wipe::wipe(x1__); } Self::Ok(x1__) => { sdk__::wipe::Wipe::wipe(x1__); } }} }
impl sdk__::typed::Typed for RawTransactionResponse { fn schema() -> &'static sdk__::schema::Node { &S__RawTransactionResponse } }
pub static S__RawTransactionResponse: sdk__::schema::Node = sdk__::schema::Node::Choice(&I__45, &P__52);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RawTransactionResponse_NotFound {
}
impl sdk__::typed::Encode for RawTransactionResponse_NotFound { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 1usize); sdk__::cbor::write_text(s__, "status"); sdk__::cbor::write_text(s__, "not-found");  } }
impl sdk__::typed::FromValid for RawTransactionResponse_NotFound { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { }) } }
impl sdk__::wipe::Wipe for RawTransactionResponse_NotFound { fn wipe(&mut self) { } }
impl sdk__::typed::Typed for RawTransactionResponse_NotFound { fn schema() -> &'static sdk__::schema::Node { &S__RawTransactionResponse_NotFound } }
static S__RawTransactionResponse_NotFound: sdk__::schema::Node = sdk__::schema::Node::Map(&F__54);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RawTransactionResponse_Unavailable {
    pub code: Code,
    pub reason: Reason,
}
impl sdk__::typed::Encode for RawTransactionResponse_Unavailable { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 3usize); sdk__::cbor::write_text(s__, "code"); sdk__::typed::Encode::encode(&self.code, s__); sdk__::cbor::write_text(s__, "reason"); sdk__::typed::Encode::encode(&self.reason, s__); sdk__::cbor::write_text(s__, "status"); sdk__::cbor::write_text(s__, "unavailable");  } }
impl sdk__::typed::FromValid for RawTransactionResponse_Unavailable { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { code: <Code as sdk__::typed::FromValid>::from_valid(v__.get("code")?)?, reason: <Reason as sdk__::typed::FromValid>::from_valid(v__.get("reason")?)?, }) } }
impl sdk__::wipe::Wipe for RawTransactionResponse_Unavailable { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.code); sdk__::wipe::Wipe::wipe(&mut self.reason); } }
impl sdk__::typed::Typed for RawTransactionResponse_Unavailable { fn schema() -> &'static sdk__::schema::Node { &S__RawTransactionResponse_Unavailable } }
static S__RawTransactionResponse_Unavailable: sdk__::schema::Node = sdk__::schema::Node::Map(&F__56);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RawTransactionResponse_Ok {
    pub fork_digest: ::core::option::Option<[u8; 32]>,
    pub transaction: ::std::vec::Vec<u8>,
}
impl sdk__::typed::Encode for RawTransactionResponse_Ok { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 2usize + usize::from(self.fork_digest.is_some())); sdk__::cbor::write_text(s__, "status"); sdk__::cbor::write_text(s__, "ok"); if let ::core::option::Option::Some(x1__) = &self.fork_digest { sdk__::cbor::write_text(s__, "fork_digest"); sdk__::cbor::write_bytes(s__, x1__); } sdk__::cbor::write_text(s__, "transaction"); sdk__::cbor::write_bytes(s__, &self.transaction);  } }
impl sdk__::typed::FromValid for RawTransactionResponse_Ok { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { fork_digest: match v__.get("fork_digest") { ::core::option::Option::Some(x1__) => ::core::option::Option::Some(<[u8; 32]>::try_from((x1__).as_bytes()?).ok()?), ::core::option::Option::None => ::core::option::Option::None }, transaction: (v__.get("transaction")?).as_bytes()?.to_vec(), }) } }
impl sdk__::wipe::Wipe for RawTransactionResponse_Ok { fn wipe(&mut self) { if let ::core::option::Option::Some(x1__) = &mut self.fork_digest { sdk__::wipe::Wipe::wipe(x1__); } self.fork_digest = ::core::option::Option::None; sdk__::wipe::Wipe::wipe(&mut self.transaction); } }
impl sdk__::typed::Typed for RawTransactionResponse_Ok { fn schema() -> &'static sdk__::schema::Node { &S__RawTransactionResponse_Ok } }
static S__RawTransactionResponse_Ok: sdk__::schema::Node = sdk__::schema::Node::Map(&F__59);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Reason(pub sdk__::typed::BoundedText<0, 512>);
impl sdk__::typed::Encode for Reason { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_text(s__, (&self.0).as_str()); } }
impl sdk__::typed::FromValid for Reason { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self(<sdk__::typed::BoundedText<0, 512>>::new((v__).as_str()?).ok()?)) } }
impl sdk__::wipe::Wipe for Reason { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.0);} }
impl sdk__::typed::Typed for Reason { fn schema() -> &'static sdk__::schema::Node { &S__Reason } }
pub static S__Reason: sdk__::schema::Node = sdk__::schema::Node::Text(sdk__::schema::Size { min: 0, max: 512 });
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TransactionEffects {
    pub operations: ::std::vec::Vec<OperationEffects>,
    pub tx_hash: Hash,
}
impl sdk__::typed::Encode for TransactionEffects { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 2usize); sdk__::cbor::write_text(s__, "tx_hash"); sdk__::typed::Encode::encode(&self.tx_hash, s__); sdk__::cbor::write_text(s__, "operations"); { let l1__ = &self.operations; sdk__::cbor::write_array_head(s__, l1__.len()); for x1__ in l1__.iter() { sdk__::typed::Encode::encode(x1__, s__); } }  } }
impl sdk__::typed::FromValid for TransactionEffects { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { operations: { let xs1__ = (v__.get("operations")?).as_array()?; let mut o1__: ::std::vec::Vec<OperationEffects> = ::std::vec::Vec::with_capacity(xs1__.len()); for x1__ in xs1__ { o1__.push(<OperationEffects as sdk__::typed::FromValid>::from_valid(x1__)?); } o1__ }, tx_hash: <Hash as sdk__::typed::FromValid>::from_valid(v__.get("tx_hash")?)?, }) } }
impl sdk__::wipe::Wipe for TransactionEffects { fn wipe(&mut self) { { let l1__ = &mut self.operations; for x1__ in l1__.iter_mut() { sdk__::wipe::Wipe::wipe(x1__); } sdk__::typed::wipe_storage(l1__); } sdk__::wipe::Wipe::wipe(&mut self.tx_hash); } }
impl sdk__::typed::Typed for TransactionEffects { fn schema() -> &'static sdk__::schema::Node { &S__TransactionEffects } }
pub static S__TransactionEffects: sdk__::schema::Node = sdk__::schema::Node::Map(&F__61);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TransactionTermsRequest {
}
impl sdk__::typed::Encode for TransactionTermsRequest { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 0usize);  } }
impl sdk__::typed::FromValid for TransactionTermsRequest { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { }) } }
impl sdk__::wipe::Wipe for TransactionTermsRequest { fn wipe(&mut self) { } }
impl sdk__::typed::Typed for TransactionTermsRequest { fn schema() -> &'static sdk__::schema::Node { &S__TransactionTermsRequest } }
pub static S__TransactionTermsRequest: sdk__::schema::Node = sdk__::schema::Node::Map(&F__62);
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TransactionTermsResponse {
    Unavailable(TransactionTermsResponse_Unavailable),
    Ok(TransactionTermsResponse_Ok),
}
impl sdk__::typed::Encode for TransactionTermsResponse { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { match self { Self::Unavailable(x1__) => { sdk__::typed::Encode::encode(x1__, s__); } Self::Ok(x1__) => { sdk__::typed::Encode::encode(x1__, s__); } } } }
impl sdk__::typed::FromValid for TransactionTermsResponse { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { match sdk__::schema::select_arm(&S__TransactionTermsResponse, v__)? { 0 => ::core::option::Option::Some(Self::Unavailable(<TransactionTermsResponse_Unavailable as sdk__::typed::FromValid>::from_valid(v__)?)), 1 => ::core::option::Option::Some(Self::Ok(<TransactionTermsResponse_Ok as sdk__::typed::FromValid>::from_valid(v__)?)), _ => ::core::option::Option::None } } }
impl sdk__::wipe::Wipe for TransactionTermsResponse { fn wipe(&mut self) { match self { Self::Unavailable(x1__) => { sdk__::wipe::Wipe::wipe(x1__); } Self::Ok(x1__) => { sdk__::wipe::Wipe::wipe(x1__); } }} }
impl sdk__::typed::Typed for TransactionTermsResponse { fn schema() -> &'static sdk__::schema::Node { &S__TransactionTermsResponse } }
pub static S__TransactionTermsResponse: sdk__::schema::Node = sdk__::schema::Node::Choice(&I__63, &P__67);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TransactionTermsResponse_Unavailable {
    pub code: Code,
    pub reason: Reason,
}
impl sdk__::typed::Encode for TransactionTermsResponse_Unavailable { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 3usize); sdk__::cbor::write_text(s__, "code"); sdk__::typed::Encode::encode(&self.code, s__); sdk__::cbor::write_text(s__, "reason"); sdk__::typed::Encode::encode(&self.reason, s__); sdk__::cbor::write_text(s__, "status"); sdk__::cbor::write_text(s__, "unavailable");  } }
impl sdk__::typed::FromValid for TransactionTermsResponse_Unavailable { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { code: <Code as sdk__::typed::FromValid>::from_valid(v__.get("code")?)?, reason: <Reason as sdk__::typed::FromValid>::from_valid(v__.get("reason")?)?, }) } }
impl sdk__::wipe::Wipe for TransactionTermsResponse_Unavailable { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.code); sdk__::wipe::Wipe::wipe(&mut self.reason); } }
impl sdk__::typed::Typed for TransactionTermsResponse_Unavailable { fn schema() -> &'static sdk__::schema::Node { &S__TransactionTermsResponse_Unavailable } }
static S__TransactionTermsResponse_Unavailable: sdk__::schema::Node = sdk__::schema::Node::Map(&F__69);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TransactionTermsResponse_Ok {
    pub chain_id: sdk__::typed::BoundedText<1, 256>,
    pub execution_gas_price: u64,
    pub fork_digest: ::core::option::Option<[u8; 32]>,
    pub lib: Hash,
    pub lib_slot: u64,
    pub max_operation_data: u64,
    pub mode: TransactionTermsResponse_Ok_Mode,
    pub operation_gas: ::std::vec::Vec<OperationGas>,
    pub storage_gas_price: u64,
    pub tip: Hash,
    pub tip_slot: u64,
}
impl sdk__::typed::Encode for TransactionTermsResponse_Ok { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 11usize + usize::from(self.fork_digest.is_some())); sdk__::cbor::write_text(s__, "lib"); sdk__::typed::Encode::encode(&self.lib, s__); sdk__::cbor::write_text(s__, "tip"); sdk__::typed::Encode::encode(&self.tip, s__); sdk__::cbor::write_text(s__, "mode"); sdk__::typed::Encode::encode(&self.mode, s__); sdk__::cbor::write_text(s__, "status"); sdk__::cbor::write_text(s__, "ok"); sdk__::cbor::write_text(s__, "chain_id"); sdk__::cbor::write_text(s__, (&self.chain_id).as_str()); sdk__::cbor::write_text(s__, "lib_slot"); sdk__::cbor::write_uint(s__, *(&self.lib_slot)); sdk__::cbor::write_text(s__, "tip_slot"); sdk__::cbor::write_uint(s__, *(&self.tip_slot)); if let ::core::option::Option::Some(x1__) = &self.fork_digest { sdk__::cbor::write_text(s__, "fork_digest"); sdk__::cbor::write_bytes(s__, x1__); } sdk__::cbor::write_text(s__, "operation_gas"); { let l1__ = &self.operation_gas; sdk__::cbor::write_array_head(s__, l1__.len()); for x1__ in l1__.iter() { sdk__::typed::Encode::encode(x1__, s__); } } sdk__::cbor::write_text(s__, "storage_gas_price"); sdk__::cbor::write_uint(s__, *(&self.storage_gas_price)); sdk__::cbor::write_text(s__, "max_operation_data"); sdk__::cbor::write_uint(s__, *(&self.max_operation_data)); sdk__::cbor::write_text(s__, "execution_gas_price"); sdk__::cbor::write_uint(s__, *(&self.execution_gas_price));  } }
impl sdk__::typed::FromValid for TransactionTermsResponse_Ok { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { chain_id: <sdk__::typed::BoundedText<1, 256>>::new((v__.get("chain_id")?).as_str()?).ok()?, execution_gas_price: (v__.get("execution_gas_price")?).as_u64()?, fork_digest: match v__.get("fork_digest") { ::core::option::Option::Some(x1__) => ::core::option::Option::Some(<[u8; 32]>::try_from((x1__).as_bytes()?).ok()?), ::core::option::Option::None => ::core::option::Option::None }, lib: <Hash as sdk__::typed::FromValid>::from_valid(v__.get("lib")?)?, lib_slot: (v__.get("lib_slot")?).as_u64()?, max_operation_data: (v__.get("max_operation_data")?).as_u64()?, mode: <TransactionTermsResponse_Ok_Mode as sdk__::typed::FromValid>::from_valid(v__.get("mode")?)?, operation_gas: { let xs1__ = (v__.get("operation_gas")?).as_array()?; let mut o1__: ::std::vec::Vec<OperationGas> = ::std::vec::Vec::with_capacity(xs1__.len()); for x1__ in xs1__ { o1__.push(<OperationGas as sdk__::typed::FromValid>::from_valid(x1__)?); } o1__ }, storage_gas_price: (v__.get("storage_gas_price")?).as_u64()?, tip: <Hash as sdk__::typed::FromValid>::from_valid(v__.get("tip")?)?, tip_slot: (v__.get("tip_slot")?).as_u64()?, }) } }
impl sdk__::wipe::Wipe for TransactionTermsResponse_Ok { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.chain_id); sdk__::wipe::Wipe::wipe(&mut self.execution_gas_price); if let ::core::option::Option::Some(x1__) = &mut self.fork_digest { sdk__::wipe::Wipe::wipe(x1__); } self.fork_digest = ::core::option::Option::None; sdk__::wipe::Wipe::wipe(&mut self.lib); sdk__::wipe::Wipe::wipe(&mut self.lib_slot); sdk__::wipe::Wipe::wipe(&mut self.max_operation_data); sdk__::wipe::Wipe::wipe(&mut self.mode); { let l1__ = &mut self.operation_gas; for x1__ in l1__.iter_mut() { sdk__::wipe::Wipe::wipe(x1__); } sdk__::typed::wipe_storage(l1__); } sdk__::wipe::Wipe::wipe(&mut self.storage_gas_price); sdk__::wipe::Wipe::wipe(&mut self.tip); sdk__::wipe::Wipe::wipe(&mut self.tip_slot); } }
impl sdk__::typed::Typed for TransactionTermsResponse_Ok { fn schema() -> &'static sdk__::schema::Node { &S__TransactionTermsResponse_Ok } }
static S__TransactionTermsResponse_Ok: sdk__::schema::Node = sdk__::schema::Node::Map(&F__74);
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TransactionTermsResponse_Ok_Mode {
    Other,
    Online,
    Bootstrapping,
}
impl sdk__::typed::Encode for TransactionTermsResponse_Ok_Mode { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { match self { Self::Other => { sdk__::cbor::write_text(s__, "other"); } Self::Online => { sdk__::cbor::write_text(s__, "online"); } Self::Bootstrapping => { sdk__::cbor::write_text(s__, "bootstrapping"); } } } }
impl sdk__::typed::FromValid for TransactionTermsResponse_Ok_Mode { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { match sdk__::schema::select_arm(&S__TransactionTermsResponse_Ok_Mode, v__)? { 0 => ::core::option::Option::Some(Self::Other), 1 => ::core::option::Option::Some(Self::Online), 2 => ::core::option::Option::Some(Self::Bootstrapping), _ => ::core::option::Option::None } } }
impl sdk__::wipe::Wipe for TransactionTermsResponse_Ok_Mode { fn wipe(&mut self) { match self { Self::Other => {} Self::Online => {} Self::Bootstrapping => {} }} }
impl sdk__::typed::Typed for TransactionTermsResponse_Ok_Mode { fn schema() -> &'static sdk__::schema::Node { &S__TransactionTermsResponse_Ok_Mode } }
static S__TransactionTermsResponse_Ok_Mode: sdk__::schema::Node = sdk__::schema::Node::Choice(&I__78, &P__83);
static N__1: sdk__::schema::Node = sdk__::schema::Node::List(&S__OperationEffects);
static N__2: sdk__::schema::Node = sdk__::schema::Node::List(&S__TransactionEffects);
static F__3: [sdk__::schema::Field; 5] = [sdk__::schema::Field { name: "block", optional: false, node: &N__1 }, sdk__::schema::Field { name: "header_id", optional: false, node: &S__Hash }, sdk__::schema::Field { name: "parent_id", optional: false, node: &S__Hash }, sdk__::schema::Field { name: "slot", optional: false, node: &sdk__::schema::UINT64 }, sdk__::schema::Field { name: "transactions", optional: false, node: &N__2 }];
static F__4: [sdk__::schema::Field; 2] = [sdk__::schema::Field { name: "from_slot", optional: false, node: &sdk__::schema::UINT64 }, sdk__::schema::Field { name: "tip", optional: true, node: &S__Hash }];
static I__5: [&sdk__::schema::Node; 3] = [&S__ChainEffectsResponse_NotFound, &S__ChainEffectsResponse_Unavailable, &S__ChainEffectsResponse_Ok];
static P__6: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(0);
static P__7: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(1);
static B__8: [sdk__::schema::Branch; 3] = [sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Absent, next: ::core::option::Option::Some(&P__6) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Other, next: ::core::option::Option::Some(&P__7) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::NotApplicable, next: ::core::option::Option::None }];
static P__9: sdk__::schema::Plan = sdk__::schema::Plan::Test(sdk__::schema::Test::FieldLiteral, "code", &B__8);
static P__10: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(2);
static B__11: [sdk__::schema::Branch; 3] = [sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Absent, next: ::core::option::Option::Some(&P__9) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Other, next: ::core::option::Option::Some(&P__10) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::NotApplicable, next: ::core::option::Option::None }];
static P__12: sdk__::schema::Plan = sdk__::schema::Plan::Test(sdk__::schema::Test::FieldLiteral, "blocks", &B__11);
static N__13: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("not-found"));
static F__14: [sdk__::schema::Field; 1] = [sdk__::schema::Field { name: "status", optional: false, node: &N__13 }];
static N__15: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("unavailable"));
static F__16: [sdk__::schema::Field; 3] = [sdk__::schema::Field { name: "code", optional: false, node: &S__Code }, sdk__::schema::Field { name: "reason", optional: false, node: &S__Reason }, sdk__::schema::Field { name: "status", optional: false, node: &N__15 }];
static N__17: sdk__::schema::Node = sdk__::schema::Node::List(&S__BlockEffects);
static N__18: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("ok"));
static F__19: [sdk__::schema::Field; 6] = [sdk__::schema::Field { name: "blocks", optional: false, node: &N__17 }, sdk__::schema::Field { name: "lib", optional: false, node: &S__Hash }, sdk__::schema::Field { name: "lib_slot", optional: false, node: &sdk__::schema::UINT64 }, sdk__::schema::Field { name: "next_slot", optional: true, node: &sdk__::schema::UINT64 }, sdk__::schema::Field { name: "status", optional: false, node: &N__18 }, sdk__::schema::Field { name: "tip", optional: false, node: &S__Hash }];
static F__20: [sdk__::schema::Field; 4] = [sdk__::schema::Field { name: "lib", optional: false, node: &S__Hash }, sdk__::schema::Field { name: "lib_slot", optional: false, node: &sdk__::schema::UINT64 }, sdk__::schema::Field { name: "tip", optional: false, node: &S__Hash }, sdk__::schema::Field { name: "tip_slot", optional: false, node: &sdk__::schema::UINT64 }];
static F__21: [sdk__::schema::Field; 1] = [sdk__::schema::Field { name: "channel_id", optional: false, node: &S__Hash }];
static I__22: [&sdk__::schema::Node; 3] = [&S__ChannelViewResponse_NotFound, &S__ChannelViewResponse_Unavailable, &S__ChannelViewResponse_Ok];
static P__23: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(0);
static P__24: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(1);
static B__25: [sdk__::schema::Branch; 3] = [sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Absent, next: ::core::option::Option::Some(&P__23) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Other, next: ::core::option::Option::Some(&P__24) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::NotApplicable, next: ::core::option::Option::None }];
static P__26: sdk__::schema::Plan = sdk__::schema::Plan::Test(sdk__::schema::Test::FieldLiteral, "code", &B__25);
static P__27: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(2);
static B__28: [sdk__::schema::Branch; 3] = [sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Absent, next: ::core::option::Option::Some(&P__26) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Other, next: ::core::option::Option::Some(&P__27) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::NotApplicable, next: ::core::option::Option::None }];
static P__29: sdk__::schema::Plan = sdk__::schema::Plan::Test(sdk__::schema::Test::FieldLiteral, "accredited_keys", &B__28);
static N__30: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("not-found"));
static F__31: [sdk__::schema::Field; 1] = [sdk__::schema::Field { name: "status", optional: false, node: &N__30 }];
static N__32: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("unavailable"));
static F__33: [sdk__::schema::Field; 3] = [sdk__::schema::Field { name: "code", optional: false, node: &S__Code }, sdk__::schema::Field { name: "reason", optional: false, node: &S__Reason }, sdk__::schema::Field { name: "status", optional: false, node: &N__32 }];
static N__34: sdk__::schema::Node = sdk__::schema::Node::List(&S__PublicKey);
static N__35: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("ok"));
static F__36: [sdk__::schema::Field; 12] = [sdk__::schema::Field { name: "accredited_keys", optional: false, node: &N__34 }, sdk__::schema::Field { name: "config_tip_hash", optional: false, node: &S__Hash }, sdk__::schema::Field { name: "configuration_threshold", optional: false, node: &sdk__::schema::UINT16 }, sdk__::schema::Field { name: "posting_timeframe", optional: false, node: &sdk__::schema::UINT32 }, sdk__::schema::Field { name: "posting_timeout", optional: false, node: &sdk__::schema::UINT32 }, sdk__::schema::Field { name: "status", optional: false, node: &N__35 }, sdk__::schema::Field { name: "tip", optional: false, node: &S__Hash }, sdk__::schema::Field { name: "tip_message", optional: false, node: &S__Hash }, sdk__::schema::Field { name: "tip_sequencer", optional: false, node: &sdk__::schema::UINT16 }, sdk__::schema::Field { name: "tip_sequencer_starting_slot", optional: false, node: &sdk__::schema::UINT64 }, sdk__::schema::Field { name: "tip_slot", optional: false, node: &sdk__::schema::UINT64 }, sdk__::schema::Field { name: "transfer_threshold", optional: false, node: &sdk__::schema::UINT16 }];
static F__37: [sdk__::schema::Field; 3] = [sdk__::schema::Field { name: "output_index", optional: false, node: &sdk__::schema::UINT64 }, sdk__::schema::Field { name: "public_key", optional: false, node: &S__PublicKey }, sdk__::schema::Field { name: "value", optional: false, node: &sdk__::schema::UINT64 }];
static N__38: sdk__::schema::Node = sdk__::schema::Node::List(&S__NoteId);
static N__39: sdk__::schema::Node = sdk__::schema::Node::List(&S__NoteId);
static N__40: sdk__::schema::Node = sdk__::schema::Node::List(&S__MadeNote);
static N__41: sdk__::schema::Node = sdk__::schema::Node::List(&S__NoteId);
static F__42: [sdk__::schema::Field; 7] = [sdk__::schema::Field { name: "channel_id", optional: true, node: &S__Hash }, sdk__::schema::Field { name: "freed", optional: false, node: &N__38 }, sdk__::schema::Field { name: "kind", optional: false, node: &S__Kind }, sdk__::schema::Field { name: "locked", optional: false, node: &N__39 }, sdk__::schema::Field { name: "made", optional: false, node: &N__40 }, sdk__::schema::Field { name: "op_id", optional: true, node: &S__Hash }, sdk__::schema::Field { name: "spent", optional: false, node: &N__41 }];
static F__43: [sdk__::schema::Field; 3] = [sdk__::schema::Field { name: "gas", optional: false, node: &sdk__::schema::UINT64 }, sdk__::schema::Field { name: "kind", optional: false, node: &S__Kind }, sdk__::schema::Field { name: "per_key", optional: false, node: &sdk__::schema::BOOL }];
static F__44: [sdk__::schema::Field; 2] = [sdk__::schema::Field { name: "header_id", optional: true, node: &S__Hash }, sdk__::schema::Field { name: "tx_hash", optional: false, node: &S__Hash }];
static I__45: [&sdk__::schema::Node; 3] = [&S__RawTransactionResponse_NotFound, &S__RawTransactionResponse_Unavailable, &S__RawTransactionResponse_Ok];
static P__46: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(2);
static P__47: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(0);
static B__48: [sdk__::schema::Branch; 5] = [sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Absent, next: ::core::option::Option::None }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Literal(sdk__::schema::Literal::Text("ok")), next: ::core::option::Option::Some(&P__46) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Literal(sdk__::schema::Literal::Text("not-found")), next: ::core::option::Option::Some(&P__47) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Other, next: ::core::option::Option::None }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::NotApplicable, next: ::core::option::Option::None }];
static P__49: sdk__::schema::Plan = sdk__::schema::Plan::Test(sdk__::schema::Test::FieldLiteral, "status", &B__48);
static P__50: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(1);
static B__51: [sdk__::schema::Branch; 3] = [sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Absent, next: ::core::option::Option::Some(&P__49) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Other, next: ::core::option::Option::Some(&P__50) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::NotApplicable, next: ::core::option::Option::None }];
static P__52: sdk__::schema::Plan = sdk__::schema::Plan::Test(sdk__::schema::Test::FieldLiteral, "code", &B__51);
static N__53: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("not-found"));
static F__54: [sdk__::schema::Field; 1] = [sdk__::schema::Field { name: "status", optional: false, node: &N__53 }];
static N__55: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("unavailable"));
static F__56: [sdk__::schema::Field; 3] = [sdk__::schema::Field { name: "code", optional: false, node: &S__Code }, sdk__::schema::Field { name: "reason", optional: false, node: &S__Reason }, sdk__::schema::Field { name: "status", optional: false, node: &N__55 }];
static N__57: sdk__::schema::Node = sdk__::schema::Node::Bytes(sdk__::schema::Size { min: 32, max: 32 });
static N__58: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("ok"));
static F__59: [sdk__::schema::Field; 3] = [sdk__::schema::Field { name: "fork_digest", optional: true, node: &N__57 }, sdk__::schema::Field { name: "status", optional: false, node: &N__58 }, sdk__::schema::Field { name: "transaction", optional: false, node: &sdk__::schema::BSTR }];
static N__60: sdk__::schema::Node = sdk__::schema::Node::List(&S__OperationEffects);
static F__61: [sdk__::schema::Field; 2] = [sdk__::schema::Field { name: "operations", optional: false, node: &N__60 }, sdk__::schema::Field { name: "tx_hash", optional: false, node: &S__Hash }];
static F__62: [sdk__::schema::Field; 0] = [];
static I__63: [&sdk__::schema::Node; 2] = [&S__TransactionTermsResponse_Unavailable, &S__TransactionTermsResponse_Ok];
static P__64: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(0);
static P__65: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(1);
static B__66: [sdk__::schema::Branch; 3] = [sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Absent, next: ::core::option::Option::Some(&P__64) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Other, next: ::core::option::Option::Some(&P__65) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::NotApplicable, next: ::core::option::Option::None }];
static P__67: sdk__::schema::Plan = sdk__::schema::Plan::Test(sdk__::schema::Test::FieldLiteral, "chain_id", &B__66);
static N__68: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("unavailable"));
static F__69: [sdk__::schema::Field; 3] = [sdk__::schema::Field { name: "code", optional: false, node: &S__Code }, sdk__::schema::Field { name: "reason", optional: false, node: &S__Reason }, sdk__::schema::Field { name: "status", optional: false, node: &N__68 }];
static N__70: sdk__::schema::Node = sdk__::schema::Node::Text(sdk__::schema::Size { min: 1, max: 256 });
static N__71: sdk__::schema::Node = sdk__::schema::Node::Bytes(sdk__::schema::Size { min: 32, max: 32 });
static N__72: sdk__::schema::Node = sdk__::schema::Node::List(&S__OperationGas);
static N__73: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("ok"));
static F__74: [sdk__::schema::Field; 12] = [sdk__::schema::Field { name: "chain_id", optional: false, node: &N__70 }, sdk__::schema::Field { name: "execution_gas_price", optional: false, node: &sdk__::schema::UINT64 }, sdk__::schema::Field { name: "fork_digest", optional: true, node: &N__71 }, sdk__::schema::Field { name: "lib", optional: false, node: &S__Hash }, sdk__::schema::Field { name: "lib_slot", optional: false, node: &sdk__::schema::UINT64 }, sdk__::schema::Field { name: "max_operation_data", optional: false, node: &sdk__::schema::UINT64 }, sdk__::schema::Field { name: "mode", optional: false, node: &S__TransactionTermsResponse_Ok_Mode }, sdk__::schema::Field { name: "operation_gas", optional: false, node: &N__72 }, sdk__::schema::Field { name: "status", optional: false, node: &N__73 }, sdk__::schema::Field { name: "storage_gas_price", optional: false, node: &sdk__::schema::UINT64 }, sdk__::schema::Field { name: "tip", optional: false, node: &S__Hash }, sdk__::schema::Field { name: "tip_slot", optional: false, node: &sdk__::schema::UINT64 }];
static N__75: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("other"));
static N__76: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("online"));
static N__77: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("bootstrapping"));
static I__78: [&sdk__::schema::Node; 3] = [&N__75, &N__76, &N__77];
static P__79: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(0);
static P__80: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(1);
static P__81: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(2);
static B__82: [sdk__::schema::Branch; 5] = [sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Literal(sdk__::schema::Literal::Text("other")), next: ::core::option::Option::Some(&P__79) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Literal(sdk__::schema::Literal::Text("online")), next: ::core::option::Option::Some(&P__80) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Literal(sdk__::schema::Literal::Text("bootstrapping")), next: ::core::option::Option::Some(&P__81) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Other, next: ::core::option::Option::None }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::NotApplicable, next: ::core::option::Option::None }];
static P__83: sdk__::schema::Plan = sdk__::schema::Plan::Test(sdk__::schema::Test::ScalarLiteral, "", &B__82);
}
#[rustfmt::skip]
pub mod blockchain_public_send {
use ::logos_sdk as sdk__;
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Code(pub sdk__::typed::BoundedText<1, 64>);
impl sdk__::typed::Encode for Code { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_text(s__, (&self.0).as_str()); } }
impl sdk__::typed::FromValid for Code { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self(<sdk__::typed::BoundedText<1, 64>>::new((v__).as_str()?).ok()?)) } }
impl sdk__::wipe::Wipe for Code { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.0);} }
impl sdk__::typed::Typed for Code { fn schema() -> &'static sdk__::schema::Node { &S__Code } }
pub static S__Code: sdk__::schema::Node = sdk__::schema::Node::Text(sdk__::schema::Size { min: 1, max: 64 });
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Hash(pub [u8; 32]);
impl sdk__::typed::Encode for Hash { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_bytes(s__, &self.0); } }
impl sdk__::typed::FromValid for Hash { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self(<[u8; 32]>::try_from((v__).as_bytes()?).ok()?)) } }
impl sdk__::wipe::Wipe for Hash { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.0);} }
impl sdk__::typed::Typed for Hash { fn schema() -> &'static sdk__::schema::Node { &S__Hash } }
pub static S__Hash: sdk__::schema::Node = sdk__::schema::Node::Bytes(sdk__::schema::Size { min: 32, max: 32 });
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Kind(pub sdk__::typed::BoundedText<1, 64>);
impl sdk__::typed::Encode for Kind { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_text(s__, (&self.0).as_str()); } }
impl sdk__::typed::FromValid for Kind { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self(<sdk__::typed::BoundedText<1, 64>>::new((v__).as_str()?).ok()?)) } }
impl sdk__::wipe::Wipe for Kind { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.0);} }
impl sdk__::typed::Typed for Kind { fn schema() -> &'static sdk__::schema::Node { &S__Kind } }
pub static S__Kind: sdk__::schema::Node = sdk__::schema::Node::Text(sdk__::schema::Size { min: 1, max: 64 });
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Reason(pub sdk__::typed::BoundedText<0, 512>);
impl sdk__::typed::Encode for Reason { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_text(s__, (&self.0).as_str()); } }
impl sdk__::typed::FromValid for Reason { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self(<sdk__::typed::BoundedText<0, 512>>::new((v__).as_str()?).ok()?)) } }
impl sdk__::wipe::Wipe for Reason { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.0);} }
impl sdk__::typed::Typed for Reason { fn schema() -> &'static sdk__::schema::Node { &S__Reason } }
pub static S__Reason: sdk__::schema::Node = sdk__::schema::Node::Text(sdk__::schema::Size { min: 0, max: 512 });
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SendTermsRequest {
}
impl sdk__::typed::Encode for SendTermsRequest { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 0usize);  } }
impl sdk__::typed::FromValid for SendTermsRequest { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { }) } }
impl sdk__::wipe::Wipe for SendTermsRequest { fn wipe(&mut self) { } }
impl sdk__::typed::Typed for SendTermsRequest { fn schema() -> &'static sdk__::schema::Node { &S__SendTermsRequest } }
pub static S__SendTermsRequest: sdk__::schema::Node = sdk__::schema::Node::Map(&F__1);
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SendTermsResponse {
    Unavailable(SendTermsResponse_Unavailable),
    Ok(SendTermsResponse_Ok),
}
impl sdk__::typed::Encode for SendTermsResponse { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { match self { Self::Unavailable(x1__) => { sdk__::typed::Encode::encode(x1__, s__); } Self::Ok(x1__) => { sdk__::typed::Encode::encode(x1__, s__); } } } }
impl sdk__::typed::FromValid for SendTermsResponse { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { match sdk__::schema::select_arm(&S__SendTermsResponse, v__)? { 0 => ::core::option::Option::Some(Self::Unavailable(<SendTermsResponse_Unavailable as sdk__::typed::FromValid>::from_valid(v__)?)), 1 => ::core::option::Option::Some(Self::Ok(<SendTermsResponse_Ok as sdk__::typed::FromValid>::from_valid(v__)?)), _ => ::core::option::Option::None } } }
impl sdk__::wipe::Wipe for SendTermsResponse { fn wipe(&mut self) { match self { Self::Unavailable(x1__) => { sdk__::wipe::Wipe::wipe(x1__); } Self::Ok(x1__) => { sdk__::wipe::Wipe::wipe(x1__); } }} }
impl sdk__::typed::Typed for SendTermsResponse { fn schema() -> &'static sdk__::schema::Node { &S__SendTermsResponse } }
pub static S__SendTermsResponse: sdk__::schema::Node = sdk__::schema::Node::Choice(&I__2, &P__6);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SendTermsResponse_Unavailable {
    pub code: Code,
    pub reason: Reason,
}
impl sdk__::typed::Encode for SendTermsResponse_Unavailable { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 3usize); sdk__::cbor::write_text(s__, "code"); sdk__::typed::Encode::encode(&self.code, s__); sdk__::cbor::write_text(s__, "reason"); sdk__::typed::Encode::encode(&self.reason, s__); sdk__::cbor::write_text(s__, "status"); sdk__::cbor::write_text(s__, "unavailable");  } }
impl sdk__::typed::FromValid for SendTermsResponse_Unavailable { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { code: <Code as sdk__::typed::FromValid>::from_valid(v__.get("code")?)?, reason: <Reason as sdk__::typed::FromValid>::from_valid(v__.get("reason")?)?, }) } }
impl sdk__::wipe::Wipe for SendTermsResponse_Unavailable { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.code); sdk__::wipe::Wipe::wipe(&mut self.reason); } }
impl sdk__::typed::Typed for SendTermsResponse_Unavailable { fn schema() -> &'static sdk__::schema::Node { &S__SendTermsResponse_Unavailable } }
static S__SendTermsResponse_Unavailable: sdk__::schema::Node = sdk__::schema::Node::Map(&F__8);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SendTermsResponse_Ok {
    pub kinds: ::std::vec::Vec<Kind>,
    pub max_operations: u64,
    pub max_size: u64,
}
impl sdk__::typed::Encode for SendTermsResponse_Ok { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 4usize); sdk__::cbor::write_text(s__, "kinds"); { let l1__ = &self.kinds; sdk__::cbor::write_array_head(s__, l1__.len()); for x1__ in l1__.iter() { sdk__::typed::Encode::encode(x1__, s__); } } sdk__::cbor::write_text(s__, "status"); sdk__::cbor::write_text(s__, "ok"); sdk__::cbor::write_text(s__, "max_size"); sdk__::cbor::write_uint(s__, *(&self.max_size)); sdk__::cbor::write_text(s__, "max_operations"); sdk__::cbor::write_uint(s__, *(&self.max_operations));  } }
impl sdk__::typed::FromValid for SendTermsResponse_Ok { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { kinds: { let xs1__ = (v__.get("kinds")?).as_array()?; let mut o1__: ::std::vec::Vec<Kind> = ::std::vec::Vec::with_capacity(xs1__.len()); for x1__ in xs1__ { o1__.push(<Kind as sdk__::typed::FromValid>::from_valid(x1__)?); } o1__ }, max_operations: (v__.get("max_operations")?).as_u64()?, max_size: (v__.get("max_size")?).as_u64()?, }) } }
impl sdk__::wipe::Wipe for SendTermsResponse_Ok { fn wipe(&mut self) { { let l1__ = &mut self.kinds; for x1__ in l1__.iter_mut() { sdk__::wipe::Wipe::wipe(x1__); } sdk__::typed::wipe_storage(l1__); } sdk__::wipe::Wipe::wipe(&mut self.max_operations); sdk__::wipe::Wipe::wipe(&mut self.max_size); } }
impl sdk__::typed::Typed for SendTermsResponse_Ok { fn schema() -> &'static sdk__::schema::Node { &S__SendTermsResponse_Ok } }
static S__SendTermsResponse_Ok: sdk__::schema::Node = sdk__::schema::Node::Map(&F__11);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SendTransactionRequest {
    pub transaction: ::std::vec::Vec<u8>,
}
impl sdk__::typed::Encode for SendTransactionRequest { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 1usize); sdk__::cbor::write_text(s__, "transaction"); sdk__::cbor::write_bytes(s__, &self.transaction);  } }
impl sdk__::typed::FromValid for SendTransactionRequest { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { transaction: (v__.get("transaction")?).as_bytes()?.to_vec(), }) } }
impl sdk__::wipe::Wipe for SendTransactionRequest { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.transaction); } }
impl sdk__::typed::Typed for SendTransactionRequest { fn schema() -> &'static sdk__::schema::Node { &S__SendTransactionRequest } }
pub static S__SendTransactionRequest: sdk__::schema::Node = sdk__::schema::Node::Map(&F__12);
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SendTransactionResponse {
    Submitted(SendTransactionResponse_Submitted),
    Refused(SendTransactionResponse_Refused),
    Unavailable(SendTransactionResponse_Unavailable),
}
impl sdk__::typed::Encode for SendTransactionResponse { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { match self { Self::Submitted(x1__) => { sdk__::typed::Encode::encode(x1__, s__); } Self::Refused(x1__) => { sdk__::typed::Encode::encode(x1__, s__); } Self::Unavailable(x1__) => { sdk__::typed::Encode::encode(x1__, s__); } } } }
impl sdk__::typed::FromValid for SendTransactionResponse { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { match sdk__::schema::select_arm(&S__SendTransactionResponse, v__)? { 0 => ::core::option::Option::Some(Self::Submitted(<SendTransactionResponse_Submitted as sdk__::typed::FromValid>::from_valid(v__)?)), 1 => ::core::option::Option::Some(Self::Refused(<SendTransactionResponse_Refused as sdk__::typed::FromValid>::from_valid(v__)?)), 2 => ::core::option::Option::Some(Self::Unavailable(<SendTransactionResponse_Unavailable as sdk__::typed::FromValid>::from_valid(v__)?)), _ => ::core::option::Option::None } } }
impl sdk__::wipe::Wipe for SendTransactionResponse { fn wipe(&mut self) { match self { Self::Submitted(x1__) => { sdk__::wipe::Wipe::wipe(x1__); } Self::Refused(x1__) => { sdk__::wipe::Wipe::wipe(x1__); } Self::Unavailable(x1__) => { sdk__::wipe::Wipe::wipe(x1__); } }} }
impl sdk__::typed::Typed for SendTransactionResponse { fn schema() -> &'static sdk__::schema::Node { &S__SendTransactionResponse } }
pub static S__SendTransactionResponse: sdk__::schema::Node = sdk__::schema::Node::Choice(&I__13, &P__20);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SendTransactionResponse_Submitted {
    pub tx_hash: Hash,
}
impl sdk__::typed::Encode for SendTransactionResponse_Submitted { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 2usize); sdk__::cbor::write_text(s__, "status"); sdk__::cbor::write_text(s__, "submitted"); sdk__::cbor::write_text(s__, "tx_hash"); sdk__::typed::Encode::encode(&self.tx_hash, s__);  } }
impl sdk__::typed::FromValid for SendTransactionResponse_Submitted { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { tx_hash: <Hash as sdk__::typed::FromValid>::from_valid(v__.get("tx_hash")?)?, }) } }
impl sdk__::wipe::Wipe for SendTransactionResponse_Submitted { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.tx_hash); } }
impl sdk__::typed::Typed for SendTransactionResponse_Submitted { fn schema() -> &'static sdk__::schema::Node { &S__SendTransactionResponse_Submitted } }
static S__SendTransactionResponse_Submitted: sdk__::schema::Node = sdk__::schema::Node::Map(&F__22);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SendTransactionResponse_Refused {
    pub code: Code,
    pub reason: Reason,
}
impl sdk__::typed::Encode for SendTransactionResponse_Refused { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 3usize); sdk__::cbor::write_text(s__, "code"); sdk__::typed::Encode::encode(&self.code, s__); sdk__::cbor::write_text(s__, "reason"); sdk__::typed::Encode::encode(&self.reason, s__); sdk__::cbor::write_text(s__, "status"); sdk__::cbor::write_text(s__, "refused");  } }
impl sdk__::typed::FromValid for SendTransactionResponse_Refused { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { code: <Code as sdk__::typed::FromValid>::from_valid(v__.get("code")?)?, reason: <Reason as sdk__::typed::FromValid>::from_valid(v__.get("reason")?)?, }) } }
impl sdk__::wipe::Wipe for SendTransactionResponse_Refused { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.code); sdk__::wipe::Wipe::wipe(&mut self.reason); } }
impl sdk__::typed::Typed for SendTransactionResponse_Refused { fn schema() -> &'static sdk__::schema::Node { &S__SendTransactionResponse_Refused } }
static S__SendTransactionResponse_Refused: sdk__::schema::Node = sdk__::schema::Node::Map(&F__24);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SendTransactionResponse_Unavailable {
    pub code: Code,
    pub reason: Reason,
}
impl sdk__::typed::Encode for SendTransactionResponse_Unavailable { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 3usize); sdk__::cbor::write_text(s__, "code"); sdk__::typed::Encode::encode(&self.code, s__); sdk__::cbor::write_text(s__, "reason"); sdk__::typed::Encode::encode(&self.reason, s__); sdk__::cbor::write_text(s__, "status"); sdk__::cbor::write_text(s__, "unavailable");  } }
impl sdk__::typed::FromValid for SendTransactionResponse_Unavailable { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { code: <Code as sdk__::typed::FromValid>::from_valid(v__.get("code")?)?, reason: <Reason as sdk__::typed::FromValid>::from_valid(v__.get("reason")?)?, }) } }
impl sdk__::wipe::Wipe for SendTransactionResponse_Unavailable { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.code); sdk__::wipe::Wipe::wipe(&mut self.reason); } }
impl sdk__::typed::Typed for SendTransactionResponse_Unavailable { fn schema() -> &'static sdk__::schema::Node { &S__SendTransactionResponse_Unavailable } }
static S__SendTransactionResponse_Unavailable: sdk__::schema::Node = sdk__::schema::Node::Map(&F__26);
static F__1: [sdk__::schema::Field; 0] = [];
static I__2: [&sdk__::schema::Node; 2] = [&S__SendTermsResponse_Unavailable, &S__SendTermsResponse_Ok];
static P__3: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(1);
static P__4: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(0);
static B__5: [sdk__::schema::Branch; 3] = [sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Absent, next: ::core::option::Option::Some(&P__3) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Other, next: ::core::option::Option::Some(&P__4) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::NotApplicable, next: ::core::option::Option::None }];
static P__6: sdk__::schema::Plan = sdk__::schema::Plan::Test(sdk__::schema::Test::FieldLiteral, "code", &B__5);
static N__7: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("unavailable"));
static F__8: [sdk__::schema::Field; 3] = [sdk__::schema::Field { name: "code", optional: false, node: &S__Code }, sdk__::schema::Field { name: "reason", optional: false, node: &S__Reason }, sdk__::schema::Field { name: "status", optional: false, node: &N__7 }];
static N__9: sdk__::schema::Node = sdk__::schema::Node::List(&S__Kind);
static N__10: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("ok"));
static F__11: [sdk__::schema::Field; 4] = [sdk__::schema::Field { name: "kinds", optional: false, node: &N__9 }, sdk__::schema::Field { name: "max_operations", optional: false, node: &sdk__::schema::UINT64 }, sdk__::schema::Field { name: "max_size", optional: false, node: &sdk__::schema::UINT64 }, sdk__::schema::Field { name: "status", optional: false, node: &N__10 }];
static F__12: [sdk__::schema::Field; 1] = [sdk__::schema::Field { name: "transaction", optional: false, node: &sdk__::schema::BSTR }];
static I__13: [&sdk__::schema::Node; 3] = [&S__SendTransactionResponse_Submitted, &S__SendTransactionResponse_Refused, &S__SendTransactionResponse_Unavailable];
static P__14: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(0);
static P__15: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(1);
static P__16: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(2);
static B__17: [sdk__::schema::Branch; 5] = [sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Absent, next: ::core::option::Option::None }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Literal(sdk__::schema::Literal::Text("refused")), next: ::core::option::Option::Some(&P__15) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Literal(sdk__::schema::Literal::Text("unavailable")), next: ::core::option::Option::Some(&P__16) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Other, next: ::core::option::Option::None }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::NotApplicable, next: ::core::option::Option::None }];
static P__18: sdk__::schema::Plan = sdk__::schema::Plan::Test(sdk__::schema::Test::FieldLiteral, "status", &B__17);
static B__19: [sdk__::schema::Branch; 3] = [sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Absent, next: ::core::option::Option::Some(&P__14) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Other, next: ::core::option::Option::Some(&P__18) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::NotApplicable, next: ::core::option::Option::None }];
static P__20: sdk__::schema::Plan = sdk__::schema::Plan::Test(sdk__::schema::Test::FieldLiteral, "code", &B__19);
static N__21: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("submitted"));
static F__22: [sdk__::schema::Field; 2] = [sdk__::schema::Field { name: "status", optional: false, node: &N__21 }, sdk__::schema::Field { name: "tx_hash", optional: false, node: &S__Hash }];
static N__23: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("refused"));
static F__24: [sdk__::schema::Field; 3] = [sdk__::schema::Field { name: "code", optional: false, node: &S__Code }, sdk__::schema::Field { name: "reason", optional: false, node: &S__Reason }, sdk__::schema::Field { name: "status", optional: false, node: &N__23 }];
static N__25: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("unavailable"));
static F__26: [sdk__::schema::Field; 3] = [sdk__::schema::Field { name: "code", optional: false, node: &S__Code }, sdk__::schema::Field { name: "reason", optional: false, node: &S__Reason }, sdk__::schema::Field { name: "status", optional: false, node: &N__25 }];
}
#[rustfmt::skip]
pub mod lcn {
#[rustfmt::skip]
pub mod metrics_source {
use ::logos_sdk as sdk__;
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CollectMetricsRequest {
}
impl sdk__::typed::Encode for CollectMetricsRequest { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 0usize);  } }
impl sdk__::typed::FromValid for CollectMetricsRequest { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { }) } }
impl sdk__::wipe::Wipe for CollectMetricsRequest { fn wipe(&mut self) { } }
impl sdk__::typed::Typed for CollectMetricsRequest { fn schema() -> &'static sdk__::schema::Node { &S__CollectMetricsRequest } }
pub static S__CollectMetricsRequest: sdk__::schema::Node = sdk__::schema::Node::Map(&F__1);
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CollectMetricsResponse {
    MapFailure(CollectMetricsResponse_MapFailure),
    MapMetrics(CollectMetricsResponse_MapMetrics),
}
impl sdk__::typed::Encode for CollectMetricsResponse { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { match self { Self::MapFailure(x1__) => { sdk__::typed::Encode::encode(x1__, s__); } Self::MapMetrics(x1__) => { sdk__::typed::Encode::encode(x1__, s__); } } } }
impl sdk__::typed::FromValid for CollectMetricsResponse { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { match sdk__::schema::select_arm(&S__CollectMetricsResponse, v__)? { 0 => ::core::option::Option::Some(Self::MapFailure(<CollectMetricsResponse_MapFailure as sdk__::typed::FromValid>::from_valid(v__)?)), 1 => ::core::option::Option::Some(Self::MapMetrics(<CollectMetricsResponse_MapMetrics as sdk__::typed::FromValid>::from_valid(v__)?)), _ => ::core::option::Option::None } } }
impl sdk__::wipe::Wipe for CollectMetricsResponse { fn wipe(&mut self) { match self { Self::MapFailure(x1__) => { sdk__::wipe::Wipe::wipe(x1__); } Self::MapMetrics(x1__) => { sdk__::wipe::Wipe::wipe(x1__); } }} }
impl sdk__::typed::Typed for CollectMetricsResponse { fn schema() -> &'static sdk__::schema::Node { &S__CollectMetricsResponse } }
pub static S__CollectMetricsResponse: sdk__::schema::Node = sdk__::schema::Node::Choice(&I__2, &P__6);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CollectMetricsResponse_MapFailure {
    pub failure: Failure,
}
impl sdk__::typed::Encode for CollectMetricsResponse_MapFailure { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 1usize); sdk__::cbor::write_text(s__, "failure"); sdk__::typed::Encode::encode(&self.failure, s__);  } }
impl sdk__::typed::FromValid for CollectMetricsResponse_MapFailure { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { failure: <Failure as sdk__::typed::FromValid>::from_valid(v__.get("failure")?)?, }) } }
impl sdk__::wipe::Wipe for CollectMetricsResponse_MapFailure { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.failure); } }
impl sdk__::typed::Typed for CollectMetricsResponse_MapFailure { fn schema() -> &'static sdk__::schema::Node { &S__CollectMetricsResponse_MapFailure } }
static S__CollectMetricsResponse_MapFailure: sdk__::schema::Node = sdk__::schema::Node::Map(&F__7);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CollectMetricsResponse_MapMetrics {
    pub metrics: ::std::vec::Vec<Metric>,
}
impl sdk__::typed::Encode for CollectMetricsResponse_MapMetrics { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 1usize); sdk__::cbor::write_text(s__, "metrics"); { let l1__ = &self.metrics; sdk__::cbor::write_array_head(s__, l1__.len()); for x1__ in l1__.iter() { sdk__::typed::Encode::encode(x1__, s__); } }  } }
impl sdk__::typed::FromValid for CollectMetricsResponse_MapMetrics { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { metrics: { let xs1__ = (v__.get("metrics")?).as_array()?; let mut o1__: ::std::vec::Vec<Metric> = ::std::vec::Vec::with_capacity(xs1__.len()); for x1__ in xs1__ { o1__.push(<Metric as sdk__::typed::FromValid>::from_valid(x1__)?); } o1__ }, }) } }
impl sdk__::wipe::Wipe for CollectMetricsResponse_MapMetrics { fn wipe(&mut self) { { let l1__ = &mut self.metrics; for x1__ in l1__.iter_mut() { sdk__::wipe::Wipe::wipe(x1__); } sdk__::typed::wipe_storage(l1__); } } }
impl sdk__::typed::Typed for CollectMetricsResponse_MapMetrics { fn schema() -> &'static sdk__::schema::Node { &S__CollectMetricsResponse_MapMetrics } }
static S__CollectMetricsResponse_MapMetrics: sdk__::schema::Node = sdk__::schema::Node::Map(&F__9);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CollectOpenMetricsTextRequest {
}
impl sdk__::typed::Encode for CollectOpenMetricsTextRequest { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 0usize);  } }
impl sdk__::typed::FromValid for CollectOpenMetricsTextRequest { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { }) } }
impl sdk__::wipe::Wipe for CollectOpenMetricsTextRequest { fn wipe(&mut self) { } }
impl sdk__::typed::Typed for CollectOpenMetricsTextRequest { fn schema() -> &'static sdk__::schema::Node { &S__CollectOpenMetricsTextRequest } }
pub static S__CollectOpenMetricsTextRequest: sdk__::schema::Node = sdk__::schema::Node::Map(&F__10);
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CollectOpenMetricsTextResponse {
    MapText(CollectOpenMetricsTextResponse_MapText),
    MapFailure(CollectOpenMetricsTextResponse_MapFailure),
}
impl sdk__::typed::Encode for CollectOpenMetricsTextResponse { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { match self { Self::MapText(x1__) => { sdk__::typed::Encode::encode(x1__, s__); } Self::MapFailure(x1__) => { sdk__::typed::Encode::encode(x1__, s__); } } } }
impl sdk__::typed::FromValid for CollectOpenMetricsTextResponse { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { match sdk__::schema::select_arm(&S__CollectOpenMetricsTextResponse, v__)? { 0 => ::core::option::Option::Some(Self::MapText(<CollectOpenMetricsTextResponse_MapText as sdk__::typed::FromValid>::from_valid(v__)?)), 1 => ::core::option::Option::Some(Self::MapFailure(<CollectOpenMetricsTextResponse_MapFailure as sdk__::typed::FromValid>::from_valid(v__)?)), _ => ::core::option::Option::None } } }
impl sdk__::wipe::Wipe for CollectOpenMetricsTextResponse { fn wipe(&mut self) { match self { Self::MapText(x1__) => { sdk__::wipe::Wipe::wipe(x1__); } Self::MapFailure(x1__) => { sdk__::wipe::Wipe::wipe(x1__); } }} }
impl sdk__::typed::Typed for CollectOpenMetricsTextResponse { fn schema() -> &'static sdk__::schema::Node { &S__CollectOpenMetricsTextResponse } }
pub static S__CollectOpenMetricsTextResponse: sdk__::schema::Node = sdk__::schema::Node::Choice(&I__11, &P__15);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CollectOpenMetricsTextResponse_MapText {
    pub text: sdk__::typed::BoundedText<0, 1048576>,
}
impl sdk__::typed::Encode for CollectOpenMetricsTextResponse_MapText { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 1usize); sdk__::cbor::write_text(s__, "text"); sdk__::cbor::write_text(s__, (&self.text).as_str());  } }
impl sdk__::typed::FromValid for CollectOpenMetricsTextResponse_MapText { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { text: <sdk__::typed::BoundedText<0, 1048576>>::new((v__.get("text")?).as_str()?).ok()?, }) } }
impl sdk__::wipe::Wipe for CollectOpenMetricsTextResponse_MapText { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.text); } }
impl sdk__::typed::Typed for CollectOpenMetricsTextResponse_MapText { fn schema() -> &'static sdk__::schema::Node { &S__CollectOpenMetricsTextResponse_MapText } }
static S__CollectOpenMetricsTextResponse_MapText: sdk__::schema::Node = sdk__::schema::Node::Map(&F__17);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CollectOpenMetricsTextResponse_MapFailure {
    pub failure: Failure,
}
impl sdk__::typed::Encode for CollectOpenMetricsTextResponse_MapFailure { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 1usize); sdk__::cbor::write_text(s__, "failure"); sdk__::typed::Encode::encode(&self.failure, s__);  } }
impl sdk__::typed::FromValid for CollectOpenMetricsTextResponse_MapFailure { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { failure: <Failure as sdk__::typed::FromValid>::from_valid(v__.get("failure")?)?, }) } }
impl sdk__::wipe::Wipe for CollectOpenMetricsTextResponse_MapFailure { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.failure); } }
impl sdk__::typed::Typed for CollectOpenMetricsTextResponse_MapFailure { fn schema() -> &'static sdk__::schema::Node { &S__CollectOpenMetricsTextResponse_MapFailure } }
static S__CollectOpenMetricsTextResponse_MapFailure: sdk__::schema::Node = sdk__::schema::Node::Map(&F__18);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Failure {
    pub code: Failure_Code,
    pub detail: ::core::option::Option<sdk__::typed::BoundedText<1, 256>>,
}
impl sdk__::typed::Encode for Failure { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 1usize + usize::from(self.detail.is_some())); sdk__::cbor::write_text(s__, "code"); sdk__::typed::Encode::encode(&self.code, s__); if let ::core::option::Option::Some(x1__) = &self.detail { sdk__::cbor::write_text(s__, "detail"); sdk__::cbor::write_text(s__, (x1__).as_str()); }  } }
impl sdk__::typed::FromValid for Failure { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { code: <Failure_Code as sdk__::typed::FromValid>::from_valid(v__.get("code")?)?, detail: match v__.get("detail") { ::core::option::Option::Some(x1__) => ::core::option::Option::Some(<sdk__::typed::BoundedText<1, 256>>::new((x1__).as_str()?).ok()?), ::core::option::Option::None => ::core::option::Option::None }, }) } }
impl sdk__::wipe::Wipe for Failure { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.code); if let ::core::option::Option::Some(x1__) = &mut self.detail { sdk__::wipe::Wipe::wipe(x1__); } self.detail = ::core::option::Option::None; } }
impl sdk__::typed::Typed for Failure { fn schema() -> &'static sdk__::schema::Node { &S__Failure } }
pub static S__Failure: sdk__::schema::Node = sdk__::schema::Node::Map(&F__20);
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Failure_Code {
    Failed,
    TooLarge,
    MetricsOff,
    Unavailable,
}
impl sdk__::typed::Encode for Failure_Code { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { match self { Self::Failed => { sdk__::cbor::write_text(s__, "failed"); } Self::TooLarge => { sdk__::cbor::write_text(s__, "too-large"); } Self::MetricsOff => { sdk__::cbor::write_text(s__, "metrics-off"); } Self::Unavailable => { sdk__::cbor::write_text(s__, "unavailable"); } } } }
impl sdk__::typed::FromValid for Failure_Code { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { match sdk__::schema::select_arm(&S__Failure_Code, v__)? { 0 => ::core::option::Option::Some(Self::Failed), 1 => ::core::option::Option::Some(Self::TooLarge), 2 => ::core::option::Option::Some(Self::MetricsOff), 3 => ::core::option::Option::Some(Self::Unavailable), _ => ::core::option::Option::None } } }
impl sdk__::wipe::Wipe for Failure_Code { fn wipe(&mut self) { match self { Self::Failed => {} Self::TooLarge => {} Self::MetricsOff => {} Self::Unavailable => {} }} }
impl sdk__::typed::Typed for Failure_Code { fn schema() -> &'static sdk__::schema::Node { &S__Failure_Code } }
static S__Failure_Code: sdk__::schema::Node = sdk__::schema::Node::Choice(&I__25, &P__31);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Label {
    pub name: sdk__::typed::BoundedText<1, 128>,
    pub value: sdk__::typed::BoundedText<0, 256>,
}
impl sdk__::typed::Encode for Label { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 2usize); sdk__::cbor::write_text(s__, "name"); sdk__::cbor::write_text(s__, (&self.name).as_str()); sdk__::cbor::write_text(s__, "value"); sdk__::cbor::write_text(s__, (&self.value).as_str());  } }
impl sdk__::typed::FromValid for Label { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { name: <sdk__::typed::BoundedText<1, 128>>::new((v__.get("name")?).as_str()?).ok()?, value: <sdk__::typed::BoundedText<0, 256>>::new((v__.get("value")?).as_str()?).ok()?, }) } }
impl sdk__::wipe::Wipe for Label { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.name); sdk__::wipe::Wipe::wipe(&mut self.value); } }
impl sdk__::typed::Typed for Label { fn schema() -> &'static sdk__::schema::Node { &S__Label } }
pub static S__Label: sdk__::schema::Node = sdk__::schema::Node::Map(&F__34);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Metric {
    pub help: sdk__::typed::BoundedText<0, 512>,
    pub kind: MetricKind,
    pub labels: ::std::vec::Vec<Label>,
    pub name: sdk__::typed::BoundedText<1, 128>,
    pub value: sdk__::typed::BoundedText<1, 64>,
}
impl sdk__::typed::Encode for Metric { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 5usize); sdk__::cbor::write_text(s__, "help"); sdk__::cbor::write_text(s__, (&self.help).as_str()); sdk__::cbor::write_text(s__, "kind"); sdk__::typed::Encode::encode(&self.kind, s__); sdk__::cbor::write_text(s__, "name"); sdk__::cbor::write_text(s__, (&self.name).as_str()); sdk__::cbor::write_text(s__, "value"); sdk__::cbor::write_text(s__, (&self.value).as_str()); sdk__::cbor::write_text(s__, "labels"); { let l1__ = &self.labels; sdk__::cbor::write_array_head(s__, l1__.len()); for x1__ in l1__.iter() { sdk__::typed::Encode::encode(x1__, s__); } }  } }
impl sdk__::typed::FromValid for Metric { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { help: <sdk__::typed::BoundedText<0, 512>>::new((v__.get("help")?).as_str()?).ok()?, kind: <MetricKind as sdk__::typed::FromValid>::from_valid(v__.get("kind")?)?, labels: { let xs1__ = (v__.get("labels")?).as_array()?; let mut o1__: ::std::vec::Vec<Label> = ::std::vec::Vec::with_capacity(xs1__.len()); for x1__ in xs1__ { o1__.push(<Label as sdk__::typed::FromValid>::from_valid(x1__)?); } o1__ }, name: <sdk__::typed::BoundedText<1, 128>>::new((v__.get("name")?).as_str()?).ok()?, value: <sdk__::typed::BoundedText<1, 64>>::new((v__.get("value")?).as_str()?).ok()?, }) } }
impl sdk__::wipe::Wipe for Metric { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.help); sdk__::wipe::Wipe::wipe(&mut self.kind); { let l1__ = &mut self.labels; for x1__ in l1__.iter_mut() { sdk__::wipe::Wipe::wipe(x1__); } sdk__::typed::wipe_storage(l1__); } sdk__::wipe::Wipe::wipe(&mut self.name); sdk__::wipe::Wipe::wipe(&mut self.value); } }
impl sdk__::typed::Typed for Metric { fn schema() -> &'static sdk__::schema::Node { &S__Metric } }
pub static S__Metric: sdk__::schema::Node = sdk__::schema::Node::Map(&F__39);
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum MetricKind {
    Info,
    Gauge,
    Counter,
    Summary,
    Unknown,
    Stateset,
    Histogram,
    Gaugehistogram,
}
impl sdk__::typed::Encode for MetricKind { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { match self { Self::Info => { sdk__::cbor::write_text(s__, "info"); } Self::Gauge => { sdk__::cbor::write_text(s__, "gauge"); } Self::Counter => { sdk__::cbor::write_text(s__, "counter"); } Self::Summary => { sdk__::cbor::write_text(s__, "summary"); } Self::Unknown => { sdk__::cbor::write_text(s__, "unknown"); } Self::Stateset => { sdk__::cbor::write_text(s__, "stateset"); } Self::Histogram => { sdk__::cbor::write_text(s__, "histogram"); } Self::Gaugehistogram => { sdk__::cbor::write_text(s__, "gaugehistogram"); } } } }
impl sdk__::typed::FromValid for MetricKind { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { match sdk__::schema::select_arm(&S__MetricKind, v__)? { 0 => ::core::option::Option::Some(Self::Info), 1 => ::core::option::Option::Some(Self::Gauge), 2 => ::core::option::Option::Some(Self::Counter), 3 => ::core::option::Option::Some(Self::Summary), 4 => ::core::option::Option::Some(Self::Unknown), 5 => ::core::option::Option::Some(Self::Stateset), 6 => ::core::option::Option::Some(Self::Histogram), 7 => ::core::option::Option::Some(Self::Gaugehistogram), _ => ::core::option::Option::None } } }
impl sdk__::wipe::Wipe for MetricKind { fn wipe(&mut self) { match self { Self::Info => {} Self::Gauge => {} Self::Counter => {} Self::Summary => {} Self::Unknown => {} Self::Stateset => {} Self::Histogram => {} Self::Gaugehistogram => {} }} }
impl sdk__::typed::Typed for MetricKind { fn schema() -> &'static sdk__::schema::Node { &S__MetricKind } }
pub static S__MetricKind: sdk__::schema::Node = sdk__::schema::Node::Choice(&I__48, &P__58);
static F__1: [sdk__::schema::Field; 0] = [];
static I__2: [&sdk__::schema::Node; 2] = [&S__CollectMetricsResponse_MapFailure, &S__CollectMetricsResponse_MapMetrics];
static P__3: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(1);
static P__4: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(0);
static B__5: [sdk__::schema::Branch; 3] = [sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Absent, next: ::core::option::Option::Some(&P__3) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Other, next: ::core::option::Option::Some(&P__4) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::NotApplicable, next: ::core::option::Option::None }];
static P__6: sdk__::schema::Plan = sdk__::schema::Plan::Test(sdk__::schema::Test::FieldLiteral, "failure", &B__5);
static F__7: [sdk__::schema::Field; 1] = [sdk__::schema::Field { name: "failure", optional: false, node: &S__Failure }];
static N__8: sdk__::schema::Node = sdk__::schema::Node::List(&S__Metric);
static F__9: [sdk__::schema::Field; 1] = [sdk__::schema::Field { name: "metrics", optional: false, node: &N__8 }];
static F__10: [sdk__::schema::Field; 0] = [];
static I__11: [&sdk__::schema::Node; 2] = [&S__CollectOpenMetricsTextResponse_MapText, &S__CollectOpenMetricsTextResponse_MapFailure];
static P__12: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(0);
static P__13: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(1);
static B__14: [sdk__::schema::Branch; 3] = [sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Absent, next: ::core::option::Option::Some(&P__12) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Other, next: ::core::option::Option::Some(&P__13) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::NotApplicable, next: ::core::option::Option::None }];
static P__15: sdk__::schema::Plan = sdk__::schema::Plan::Test(sdk__::schema::Test::FieldLiteral, "failure", &B__14);
static N__16: sdk__::schema::Node = sdk__::schema::Node::Text(sdk__::schema::Size { min: 0, max: 1048576 });
static F__17: [sdk__::schema::Field; 1] = [sdk__::schema::Field { name: "text", optional: false, node: &N__16 }];
static F__18: [sdk__::schema::Field; 1] = [sdk__::schema::Field { name: "failure", optional: false, node: &S__Failure }];
static N__19: sdk__::schema::Node = sdk__::schema::Node::Text(sdk__::schema::Size { min: 1, max: 256 });
static F__20: [sdk__::schema::Field; 2] = [sdk__::schema::Field { name: "code", optional: false, node: &S__Failure_Code }, sdk__::schema::Field { name: "detail", optional: true, node: &N__19 }];
static N__21: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("failed"));
static N__22: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("too-large"));
static N__23: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("metrics-off"));
static N__24: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("unavailable"));
static I__25: [&sdk__::schema::Node; 4] = [&N__21, &N__22, &N__23, &N__24];
static P__26: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(0);
static P__27: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(1);
static P__28: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(2);
static P__29: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(3);
static B__30: [sdk__::schema::Branch; 6] = [sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Literal(sdk__::schema::Literal::Text("failed")), next: ::core::option::Option::Some(&P__26) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Literal(sdk__::schema::Literal::Text("too-large")), next: ::core::option::Option::Some(&P__27) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Literal(sdk__::schema::Literal::Text("metrics-off")), next: ::core::option::Option::Some(&P__28) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Literal(sdk__::schema::Literal::Text("unavailable")), next: ::core::option::Option::Some(&P__29) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Other, next: ::core::option::Option::None }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::NotApplicable, next: ::core::option::Option::None }];
static P__31: sdk__::schema::Plan = sdk__::schema::Plan::Test(sdk__::schema::Test::ScalarLiteral, "", &B__30);
static N__32: sdk__::schema::Node = sdk__::schema::Node::Text(sdk__::schema::Size { min: 1, max: 128 });
static N__33: sdk__::schema::Node = sdk__::schema::Node::Text(sdk__::schema::Size { min: 0, max: 256 });
static F__34: [sdk__::schema::Field; 2] = [sdk__::schema::Field { name: "name", optional: false, node: &N__32 }, sdk__::schema::Field { name: "value", optional: false, node: &N__33 }];
static N__35: sdk__::schema::Node = sdk__::schema::Node::Text(sdk__::schema::Size { min: 0, max: 512 });
static N__36: sdk__::schema::Node = sdk__::schema::Node::List(&S__Label);
static N__37: sdk__::schema::Node = sdk__::schema::Node::Text(sdk__::schema::Size { min: 1, max: 128 });
static N__38: sdk__::schema::Node = sdk__::schema::Node::Text(sdk__::schema::Size { min: 1, max: 64 });
static F__39: [sdk__::schema::Field; 5] = [sdk__::schema::Field { name: "help", optional: false, node: &N__35 }, sdk__::schema::Field { name: "kind", optional: false, node: &S__MetricKind }, sdk__::schema::Field { name: "labels", optional: false, node: &N__36 }, sdk__::schema::Field { name: "name", optional: false, node: &N__37 }, sdk__::schema::Field { name: "value", optional: false, node: &N__38 }];
static N__40: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("info"));
static N__41: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("gauge"));
static N__42: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("counter"));
static N__43: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("summary"));
static N__44: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("unknown"));
static N__45: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("stateset"));
static N__46: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("histogram"));
static N__47: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("gaugehistogram"));
static I__48: [&sdk__::schema::Node; 8] = [&N__40, &N__41, &N__42, &N__43, &N__44, &N__45, &N__46, &N__47];
static P__49: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(0);
static P__50: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(1);
static P__51: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(2);
static P__52: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(3);
static P__53: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(4);
static P__54: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(5);
static P__55: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(6);
static P__56: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(7);
static B__57: [sdk__::schema::Branch; 10] = [sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Literal(sdk__::schema::Literal::Text("info")), next: ::core::option::Option::Some(&P__49) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Literal(sdk__::schema::Literal::Text("gauge")), next: ::core::option::Option::Some(&P__50) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Literal(sdk__::schema::Literal::Text("counter")), next: ::core::option::Option::Some(&P__51) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Literal(sdk__::schema::Literal::Text("summary")), next: ::core::option::Option::Some(&P__52) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Literal(sdk__::schema::Literal::Text("unknown")), next: ::core::option::Option::Some(&P__53) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Literal(sdk__::schema::Literal::Text("stateset")), next: ::core::option::Option::Some(&P__54) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Literal(sdk__::schema::Literal::Text("histogram")), next: ::core::option::Option::Some(&P__55) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Literal(sdk__::schema::Literal::Text("gaugehistogram")), next: ::core::option::Option::Some(&P__56) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Other, next: ::core::option::Option::None }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::NotApplicable, next: ::core::option::Option::None }];
static P__58: sdk__::schema::Plan = sdk__::schema::Plan::Test(sdk__::schema::Test::ScalarLiteral, "", &B__57);
}
}
/// The module's configuration types and commitment roots (CONFIG §2, §6).
#[rustfmt::skip]
pub mod configuration {
pub static ROOTS: ::logos_sdk::provider::ConfigurationRoots = ::logos_sdk::provider::ConfigurationRoots { schema_root: [0xe5, 0x34, 0xfa, 0xe0, 0x47, 0x15, 0x2a, 0xcc, 0x52, 0xa6, 0x36, 0xd5, 0x11, 0x2c, 0xad, 0x3c, 0x96, 0x5c, 0xe9, 0xb9, 0xf8, 0xa7, 0x5f, 0x30, 0xa2, 0x50, 0x2f, 0x78, 0xf5, 0x24, 0xfa, 0xa8], subtree_root: [0xdb, 0x59, 0xf1, 0x79, 0x5a, 0x61, 0x11, 0x83, 0x31, 0xa9, 0xb1, 0xd6, 0x5d, 0x47, 0x65, 0x42, 0x34, 0x0b, 0x73, 0x34, 0x92, 0xfd, 0xf5, 0x13, 0x18, 0xbf, 0x17, 0xd9, 0xd5, 0x4f, 0x4c, 0x55] };
#[rustfmt::skip]
pub mod blockchain_config {
use ::logos_sdk as sdk__;
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Blend {
    pub port: u16,
}
impl sdk__::typed::Encode for Blend { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 1usize); sdk__::cbor::write_text(s__, "port"); sdk__::cbor::write_uint(s__, u64::from(*(&self.port)));  } }
impl sdk__::typed::FromValid for Blend { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { port: <u16>::try_from((v__.get("port")?).as_u64()?).ok()?, }) } }
impl sdk__::wipe::Wipe for Blend { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.port); } }
impl sdk__::typed::Typed for Blend { fn schema() -> &'static sdk__::schema::Node { &S__Blend } }
pub static S__Blend: sdk__::schema::Node = sdk__::schema::Node::Map(&F__1);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Cryptarchia {
    pub prolonged_bootstrap_period: u32,
}
impl sdk__::typed::Encode for Cryptarchia { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 1usize); sdk__::cbor::write_text(s__, "prolonged_bootstrap_period"); sdk__::cbor::write_uint(s__, u64::from(*(&self.prolonged_bootstrap_period)));  } }
impl sdk__::typed::FromValid for Cryptarchia { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { prolonged_bootstrap_period: <u32>::try_from((v__.get("prolonged_bootstrap_period")?).as_u64()?).ok()?, }) } }
impl sdk__::wipe::Wipe for Cryptarchia { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.prolonged_bootstrap_period); } }
impl sdk__::typed::Typed for Cryptarchia { fn schema() -> &'static sdk__::schema::Node { &S__Cryptarchia } }
pub static S__Cryptarchia: sdk__::schema::Node = sdk__::schema::Node::Map(&F__2);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DeploymentFile {
    pub file: Path,
    pub sha256: ::core::option::Option<[u8; 32]>,
}
impl sdk__::typed::Encode for DeploymentFile { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 1usize + usize::from(self.sha256.is_some())); sdk__::cbor::write_text(s__, "file"); sdk__::typed::Encode::encode(&self.file, s__); if let ::core::option::Option::Some(x1__) = &self.sha256 { sdk__::cbor::write_text(s__, "sha256"); sdk__::cbor::write_bytes(s__, x1__); }  } }
impl sdk__::typed::FromValid for DeploymentFile { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { file: <Path as sdk__::typed::FromValid>::from_valid(v__.get("file")?)?, sha256: match v__.get("sha256") { ::core::option::Option::Some(x1__) => ::core::option::Option::Some(<[u8; 32]>::try_from((x1__).as_bytes()?).ok()?), ::core::option::Option::None => ::core::option::Option::None }, }) } }
impl sdk__::wipe::Wipe for DeploymentFile { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.file); if let ::core::option::Option::Some(x1__) = &mut self.sha256 { sdk__::wipe::Wipe::wipe(x1__); } self.sha256 = ::core::option::Option::None; } }
impl sdk__::typed::Typed for DeploymentFile { fn schema() -> &'static sdk__::schema::Node { &S__DeploymentFile } }
pub static S__DeploymentFile: sdk__::schema::Node = sdk__::schema::Node::Map(&F__4);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Log {
    pub filter: ::core::option::Option<sdk__::typed::BoundedText<1, 512>>,
    pub level: Log_Level,
}
impl sdk__::typed::Encode for Log { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 1usize + usize::from(self.filter.is_some())); sdk__::cbor::write_text(s__, "level"); sdk__::typed::Encode::encode(&self.level, s__); if let ::core::option::Option::Some(x1__) = &self.filter { sdk__::cbor::write_text(s__, "filter"); sdk__::cbor::write_text(s__, (x1__).as_str()); }  } }
impl sdk__::typed::FromValid for Log { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { filter: match v__.get("filter") { ::core::option::Option::Some(x1__) => ::core::option::Option::Some(<sdk__::typed::BoundedText<1, 512>>::new((x1__).as_str()?).ok()?), ::core::option::Option::None => ::core::option::Option::None }, level: <Log_Level as sdk__::typed::FromValid>::from_valid(v__.get("level")?)?, }) } }
impl sdk__::wipe::Wipe for Log { fn wipe(&mut self) { if let ::core::option::Option::Some(x1__) = &mut self.filter { sdk__::wipe::Wipe::wipe(x1__); } self.filter = ::core::option::Option::None; sdk__::wipe::Wipe::wipe(&mut self.level); } }
impl sdk__::typed::Typed for Log { fn schema() -> &'static sdk__::schema::Node { &S__Log } }
pub static S__Log: sdk__::schema::Node = sdk__::schema::Node::Map(&F__6);
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Log_Level {
    Arm0,
    Arm1,
    Arm2,
    Arm3,
    Arm4,
}
impl sdk__::typed::Encode for Log_Level { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { match self { Self::Arm0 => { sdk__::cbor::write_text(s__, "info"); } Self::Arm1 => { sdk__::cbor::write_text(s__, "warn"); } Self::Arm2 => { sdk__::cbor::write_text(s__, "debug"); } Self::Arm3 => { sdk__::cbor::write_text(s__, "error"); } Self::Arm4 => { sdk__::cbor::write_text(s__, "trace"); } } } }
impl sdk__::typed::FromValid for Log_Level { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { match sdk__::schema::select_arm(&S__Log_Level, v__)? { 0 => ::core::option::Option::Some(Self::Arm0), 1 => ::core::option::Option::Some(Self::Arm1), 2 => ::core::option::Option::Some(Self::Arm2), 3 => ::core::option::Option::Some(Self::Arm3), 4 => ::core::option::Option::Some(Self::Arm4), _ => ::core::option::Option::None } } }
impl sdk__::wipe::Wipe for Log_Level { fn wipe(&mut self) { match self { Self::Arm0 => {} Self::Arm1 => {} Self::Arm2 => {} Self::Arm3 => {} Self::Arm4 => {} }} }
impl sdk__::typed::Typed for Log_Level { fn schema() -> &'static sdk__::schema::Node { &S__Log_Level } }
static S__Log_Level: sdk__::schema::Node = sdk__::schema::Node::Choice(&I__12, &P__19);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Metrics {
    pub open_metrics: ::core::option::Option<bool>,
}
impl sdk__::typed::Encode for Metrics { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 0usize + usize::from(self.open_metrics.is_some())); if let ::core::option::Option::Some(x1__) = &self.open_metrics { sdk__::cbor::write_text(s__, "open_metrics"); sdk__::cbor::write_bool(s__, *(x1__)); }  } }
impl sdk__::typed::FromValid for Metrics { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { open_metrics: match v__.get("open_metrics") { ::core::option::Option::Some(x1__) => ::core::option::Option::Some((x1__).as_bool()?), ::core::option::Option::None => ::core::option::Option::None }, }) } }
impl sdk__::wipe::Wipe for Metrics { fn wipe(&mut self) { if let ::core::option::Option::Some(x1__) = &mut self.open_metrics { sdk__::wipe::Wipe::wipe(x1__); } self.open_metrics = ::core::option::Option::None; } }
impl sdk__::typed::Typed for Metrics { fn schema() -> &'static sdk__::schema::Node { &S__Metrics } }
pub static S__Metrics: sdk__::schema::Node = sdk__::schema::Node::Map(&F__20);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Network {
    pub external_address: ::core::option::Option<sdk__::typed::BoundedText<1, 256>>,
    pub initial_peers: ::core::option::Option<::std::vec::Vec<sdk__::typed::BoundedText<1, 256>>>,
    pub listen_host: sdk__::typed::BoundedText<1, 64>,
    pub nat: Network_Nat,
    pub port: u16,
}
impl sdk__::typed::Encode for Network { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 3usize + usize::from(self.external_address.is_some()) + usize::from(self.initial_peers.is_some())); sdk__::cbor::write_text(s__, "nat"); sdk__::typed::Encode::encode(&self.nat, s__); sdk__::cbor::write_text(s__, "port"); sdk__::cbor::write_uint(s__, u64::from(*(&self.port))); sdk__::cbor::write_text(s__, "listen_host"); sdk__::cbor::write_text(s__, (&self.listen_host).as_str()); if let ::core::option::Option::Some(x1__) = &self.initial_peers { sdk__::cbor::write_text(s__, "initial_peers"); { let l2__ = x1__; sdk__::cbor::write_array_head(s__, l2__.len()); for x2__ in l2__.iter() { sdk__::cbor::write_text(s__, (x2__).as_str()); } } } if let ::core::option::Option::Some(x1__) = &self.external_address { sdk__::cbor::write_text(s__, "external_address"); sdk__::cbor::write_text(s__, (x1__).as_str()); }  } }
impl sdk__::typed::FromValid for Network { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { external_address: match v__.get("external_address") { ::core::option::Option::Some(x1__) => ::core::option::Option::Some(<sdk__::typed::BoundedText<1, 256>>::new((x1__).as_str()?).ok()?), ::core::option::Option::None => ::core::option::Option::None }, initial_peers: match v__.get("initial_peers") { ::core::option::Option::Some(x1__) => ::core::option::Option::Some({ let xs2__ = (x1__).as_array()?; let mut o2__: ::std::vec::Vec<sdk__::typed::BoundedText<1, 256>> = ::std::vec::Vec::with_capacity(xs2__.len()); for x2__ in xs2__ { o2__.push(<sdk__::typed::BoundedText<1, 256>>::new((x2__).as_str()?).ok()?); } o2__ }), ::core::option::Option::None => ::core::option::Option::None }, listen_host: <sdk__::typed::BoundedText<1, 64>>::new((v__.get("listen_host")?).as_str()?).ok()?, nat: <Network_Nat as sdk__::typed::FromValid>::from_valid(v__.get("nat")?)?, port: <u16>::try_from((v__.get("port")?).as_u64()?).ok()?, }) } }
impl sdk__::wipe::Wipe for Network { fn wipe(&mut self) { if let ::core::option::Option::Some(x1__) = &mut self.external_address { sdk__::wipe::Wipe::wipe(x1__); } self.external_address = ::core::option::Option::None; if let ::core::option::Option::Some(x1__) = &mut self.initial_peers { { let l2__ = x1__; for x2__ in l2__.iter_mut() { sdk__::wipe::Wipe::wipe(x2__); } sdk__::typed::wipe_storage(l2__); } } self.initial_peers = ::core::option::Option::None; sdk__::wipe::Wipe::wipe(&mut self.listen_host); sdk__::wipe::Wipe::wipe(&mut self.nat); sdk__::wipe::Wipe::wipe(&mut self.port); } }
impl sdk__::typed::Typed for Network { fn schema() -> &'static sdk__::schema::Node { &S__Network } }
pub static S__Network: sdk__::schema::Node = sdk__::schema::Node::Map(&F__25);
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Network_Nat {
    Arm0,
    Arm1,
}
impl sdk__::typed::Encode for Network_Nat { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { match self { Self::Arm0 => { sdk__::cbor::write_text(s__, "static"); } Self::Arm1 => { sdk__::cbor::write_text(s__, "traversal"); } } } }
impl sdk__::typed::FromValid for Network_Nat { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { match sdk__::schema::select_arm(&S__Network_Nat, v__)? { 0 => ::core::option::Option::Some(Self::Arm0), 1 => ::core::option::Option::Some(Self::Arm1), _ => ::core::option::Option::None } } }
impl sdk__::wipe::Wipe for Network_Nat { fn wipe(&mut self) { match self { Self::Arm0 => {} Self::Arm1 => {} }} }
impl sdk__::typed::Typed for Network_Nat { fn schema() -> &'static sdk__::schema::Node { &S__Network_Nat } }
static S__Network_Nat: sdk__::schema::Node = sdk__::schema::Node::Choice(&I__28, &P__32);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Path(pub sdk__::typed::BoundedText<1, 4096>);
impl sdk__::typed::Encode for Path { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_text(s__, (&self.0).as_str()); } }
impl sdk__::typed::FromValid for Path { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self(<sdk__::typed::BoundedText<1, 4096>>::new((v__).as_str()?).ok()?)) } }
impl sdk__::wipe::Wipe for Path { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.0);} }
impl sdk__::typed::Typed for Path { fn schema() -> &'static sdk__::schema::Node { &S__Path } }
pub static S__Path: sdk__::schema::Node = sdk__::schema::Node::Text(sdk__::schema::Size { min: 1, max: 4096 });
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Pow {
    pub auto_claim: ::core::option::Option<bool>,
    pub claim_tick_seconds: ::core::option::Option<u32>,
    pub max_threads: ::core::option::Option<u16>,
    pub max_tickets_per_block: ::core::option::Option<u16>,
    pub mining: ::core::option::Option<bool>,
}
impl sdk__::typed::Encode for Pow { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 0usize + usize::from(self.auto_claim.is_some()) + usize::from(self.claim_tick_seconds.is_some()) + usize::from(self.max_threads.is_some()) + usize::from(self.max_tickets_per_block.is_some()) + usize::from(self.mining.is_some())); if let ::core::option::Option::Some(x1__) = &self.mining { sdk__::cbor::write_text(s__, "mining"); sdk__::cbor::write_bool(s__, *(x1__)); } if let ::core::option::Option::Some(x1__) = &self.auto_claim { sdk__::cbor::write_text(s__, "auto_claim"); sdk__::cbor::write_bool(s__, *(x1__)); } if let ::core::option::Option::Some(x1__) = &self.max_threads { sdk__::cbor::write_text(s__, "max_threads"); sdk__::cbor::write_uint(s__, u64::from(*(x1__))); } if let ::core::option::Option::Some(x1__) = &self.claim_tick_seconds { sdk__::cbor::write_text(s__, "claim_tick_seconds"); sdk__::cbor::write_uint(s__, u64::from(*(x1__))); } if let ::core::option::Option::Some(x1__) = &self.max_tickets_per_block { sdk__::cbor::write_text(s__, "max_tickets_per_block"); sdk__::cbor::write_uint(s__, u64::from(*(x1__))); }  } }
impl sdk__::typed::FromValid for Pow { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { auto_claim: match v__.get("auto_claim") { ::core::option::Option::Some(x1__) => ::core::option::Option::Some((x1__).as_bool()?), ::core::option::Option::None => ::core::option::Option::None }, claim_tick_seconds: match v__.get("claim_tick_seconds") { ::core::option::Option::Some(x1__) => ::core::option::Option::Some(<u32>::try_from((x1__).as_u64()?).ok()?), ::core::option::Option::None => ::core::option::Option::None }, max_threads: match v__.get("max_threads") { ::core::option::Option::Some(x1__) => ::core::option::Option::Some(<u16>::try_from((x1__).as_u64()?).ok()?), ::core::option::Option::None => ::core::option::Option::None }, max_tickets_per_block: match v__.get("max_tickets_per_block") { ::core::option::Option::Some(x1__) => ::core::option::Option::Some(<u16>::try_from((x1__).as_u64()?).ok()?), ::core::option::Option::None => ::core::option::Option::None }, mining: match v__.get("mining") { ::core::option::Option::Some(x1__) => ::core::option::Option::Some((x1__).as_bool()?), ::core::option::Option::None => ::core::option::Option::None }, }) } }
impl sdk__::wipe::Wipe for Pow { fn wipe(&mut self) { if let ::core::option::Option::Some(x1__) = &mut self.auto_claim { sdk__::wipe::Wipe::wipe(x1__); } self.auto_claim = ::core::option::Option::None; if let ::core::option::Option::Some(x1__) = &mut self.claim_tick_seconds { sdk__::wipe::Wipe::wipe(x1__); } self.claim_tick_seconds = ::core::option::Option::None; if let ::core::option::Option::Some(x1__) = &mut self.max_threads { sdk__::wipe::Wipe::wipe(x1__); } self.max_threads = ::core::option::Option::None; if let ::core::option::Option::Some(x1__) = &mut self.max_tickets_per_block { sdk__::wipe::Wipe::wipe(x1__); } self.max_tickets_per_block = ::core::option::Option::None; if let ::core::option::Option::Some(x1__) = &mut self.mining { sdk__::wipe::Wipe::wipe(x1__); } self.mining = ::core::option::Option::None; } }
impl sdk__::typed::Typed for Pow { fn schema() -> &'static sdk__::schema::Node { &S__Pow } }
pub static S__Pow: sdk__::schema::Node = sdk__::schema::Node::Map(&F__33);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PublicSend {
    pub kinds: ::std::vec::Vec<sdk__::typed::BoundedText<1, 64>>,
    pub max_operations: u16,
    pub max_size: u32,
    pub max_waiting: u16,
    pub proofs_per_second: u16,
}
impl sdk__::typed::Encode for PublicSend { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 5usize); sdk__::cbor::write_text(s__, "kinds"); { let l1__ = &self.kinds; sdk__::cbor::write_array_head(s__, l1__.len()); for x1__ in l1__.iter() { sdk__::cbor::write_text(s__, (x1__).as_str()); } } sdk__::cbor::write_text(s__, "max_size"); sdk__::cbor::write_uint(s__, u64::from(*(&self.max_size))); sdk__::cbor::write_text(s__, "max_waiting"); sdk__::cbor::write_uint(s__, u64::from(*(&self.max_waiting))); sdk__::cbor::write_text(s__, "max_operations"); sdk__::cbor::write_uint(s__, u64::from(*(&self.max_operations))); sdk__::cbor::write_text(s__, "proofs_per_second"); sdk__::cbor::write_uint(s__, u64::from(*(&self.proofs_per_second)));  } }
impl sdk__::typed::FromValid for PublicSend { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { kinds: { let xs1__ = (v__.get("kinds")?).as_array()?; let mut o1__: ::std::vec::Vec<sdk__::typed::BoundedText<1, 64>> = ::std::vec::Vec::with_capacity(xs1__.len()); for x1__ in xs1__ { o1__.push(<sdk__::typed::BoundedText<1, 64>>::new((x1__).as_str()?).ok()?); } o1__ }, max_operations: <u16>::try_from((v__.get("max_operations")?).as_u64()?).ok()?, max_size: <u32>::try_from((v__.get("max_size")?).as_u64()?).ok()?, max_waiting: <u16>::try_from((v__.get("max_waiting")?).as_u64()?).ok()?, proofs_per_second: <u16>::try_from((v__.get("proofs_per_second")?).as_u64()?).ok()?, }) } }
impl sdk__::wipe::Wipe for PublicSend { fn wipe(&mut self) { { let l1__ = &mut self.kinds; for x1__ in l1__.iter_mut() { sdk__::wipe::Wipe::wipe(x1__); } sdk__::typed::wipe_storage(l1__); } sdk__::wipe::Wipe::wipe(&mut self.max_operations); sdk__::wipe::Wipe::wipe(&mut self.max_size); sdk__::wipe::Wipe::wipe(&mut self.max_waiting); sdk__::wipe::Wipe::wipe(&mut self.proofs_per_second); } }
impl sdk__::typed::Typed for PublicSend { fn schema() -> &'static sdk__::schema::Node { &S__PublicSend } }
pub static S__PublicSend: sdk__::schema::Node = sdk__::schema::Node::Map(&F__36);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Root {
    pub blend: Blend,
    pub cryptarchia: ::core::option::Option<Cryptarchia>,
    pub deployment: Root_Deployment,
    pub log: ::core::option::Option<Log>,
    pub metrics: ::core::option::Option<Metrics>,
    pub network: Network,
    pub pow: ::core::option::Option<Pow>,
    pub public_send: ::core::option::Option<PublicSend>,
    pub time: Time,
}
impl sdk__::typed::Encode for Root { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 4usize + usize::from(self.cryptarchia.is_some()) + usize::from(self.log.is_some()) + usize::from(self.metrics.is_some()) + usize::from(self.pow.is_some()) + usize::from(self.public_send.is_some())); if let ::core::option::Option::Some(x1__) = &self.log { sdk__::cbor::write_text(s__, "log"); sdk__::typed::Encode::encode(x1__, s__); } if let ::core::option::Option::Some(x1__) = &self.pow { sdk__::cbor::write_text(s__, "pow"); sdk__::typed::Encode::encode(x1__, s__); } sdk__::cbor::write_text(s__, "time"); sdk__::typed::Encode::encode(&self.time, s__); sdk__::cbor::write_text(s__, "blend"); sdk__::typed::Encode::encode(&self.blend, s__); if let ::core::option::Option::Some(x1__) = &self.metrics { sdk__::cbor::write_text(s__, "metrics"); sdk__::typed::Encode::encode(x1__, s__); } sdk__::cbor::write_text(s__, "network"); sdk__::typed::Encode::encode(&self.network, s__); sdk__::cbor::write_text(s__, "deployment"); sdk__::typed::Encode::encode(&self.deployment, s__); if let ::core::option::Option::Some(x1__) = &self.cryptarchia { sdk__::cbor::write_text(s__, "cryptarchia"); sdk__::typed::Encode::encode(x1__, s__); } if let ::core::option::Option::Some(x1__) = &self.public_send { sdk__::cbor::write_text(s__, "public_send"); sdk__::typed::Encode::encode(x1__, s__); }  } }
impl sdk__::typed::FromValid for Root { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { blend: <Blend as sdk__::typed::FromValid>::from_valid(v__.get("blend")?)?, cryptarchia: match v__.get("cryptarchia") { ::core::option::Option::Some(x1__) => ::core::option::Option::Some(<Cryptarchia as sdk__::typed::FromValid>::from_valid(x1__)?), ::core::option::Option::None => ::core::option::Option::None }, deployment: <Root_Deployment as sdk__::typed::FromValid>::from_valid(v__.get("deployment")?)?, log: match v__.get("log") { ::core::option::Option::Some(x1__) => ::core::option::Option::Some(<Log as sdk__::typed::FromValid>::from_valid(x1__)?), ::core::option::Option::None => ::core::option::Option::None }, metrics: match v__.get("metrics") { ::core::option::Option::Some(x1__) => ::core::option::Option::Some(<Metrics as sdk__::typed::FromValid>::from_valid(x1__)?), ::core::option::Option::None => ::core::option::Option::None }, network: <Network as sdk__::typed::FromValid>::from_valid(v__.get("network")?)?, pow: match v__.get("pow") { ::core::option::Option::Some(x1__) => ::core::option::Option::Some(<Pow as sdk__::typed::FromValid>::from_valid(x1__)?), ::core::option::Option::None => ::core::option::Option::None }, public_send: match v__.get("public_send") { ::core::option::Option::Some(x1__) => ::core::option::Option::Some(<PublicSend as sdk__::typed::FromValid>::from_valid(x1__)?), ::core::option::Option::None => ::core::option::Option::None }, time: <Time as sdk__::typed::FromValid>::from_valid(v__.get("time")?)?, }) } }
impl sdk__::wipe::Wipe for Root { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.blend); if let ::core::option::Option::Some(x1__) = &mut self.cryptarchia { sdk__::wipe::Wipe::wipe(x1__); } self.cryptarchia = ::core::option::Option::None; sdk__::wipe::Wipe::wipe(&mut self.deployment); if let ::core::option::Option::Some(x1__) = &mut self.log { sdk__::wipe::Wipe::wipe(x1__); } self.log = ::core::option::Option::None; if let ::core::option::Option::Some(x1__) = &mut self.metrics { sdk__::wipe::Wipe::wipe(x1__); } self.metrics = ::core::option::Option::None; sdk__::wipe::Wipe::wipe(&mut self.network); if let ::core::option::Option::Some(x1__) = &mut self.pow { sdk__::wipe::Wipe::wipe(x1__); } self.pow = ::core::option::Option::None; if let ::core::option::Option::Some(x1__) = &mut self.public_send { sdk__::wipe::Wipe::wipe(x1__); } self.public_send = ::core::option::Option::None; sdk__::wipe::Wipe::wipe(&mut self.time); } }
impl sdk__::typed::Typed for Root { fn schema() -> &'static sdk__::schema::Node { &S__Root } }
pub static S__Root: sdk__::schema::Node = sdk__::schema::Node::Map(&F__37);
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Root_Deployment {
    Arm0(DeploymentFile),
    Arm1,
}
impl sdk__::typed::Encode for Root_Deployment { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { match self { Self::Arm0(x1__) => { sdk__::typed::Encode::encode(x1__, s__); } Self::Arm1 => { sdk__::cbor::write_text(s__, "built-in"); } } } }
impl sdk__::typed::FromValid for Root_Deployment { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { match sdk__::schema::select_arm(&S__Root_Deployment, v__)? { 0 => ::core::option::Option::Some(Self::Arm0(<DeploymentFile as sdk__::typed::FromValid>::from_valid(v__)?)), 1 => ::core::option::Option::Some(Self::Arm1), _ => ::core::option::Option::None } } }
impl sdk__::wipe::Wipe for Root_Deployment { fn wipe(&mut self) { match self { Self::Arm0(x1__) => { sdk__::wipe::Wipe::wipe(x1__); } Self::Arm1 => {} }} }
impl sdk__::typed::Typed for Root_Deployment { fn schema() -> &'static sdk__::schema::Node { &S__Root_Deployment } }
static S__Root_Deployment: sdk__::schema::Node = sdk__::schema::Node::Choice(&I__39, &P__43);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Time {
    pub ntp_server: sdk__::typed::BoundedText<1, 255>,
    pub update_interval: ::core::option::Option<u32>,
}
impl sdk__::typed::Encode for Time { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 1usize + usize::from(self.update_interval.is_some())); sdk__::cbor::write_text(s__, "ntp_server"); sdk__::cbor::write_text(s__, (&self.ntp_server).as_str()); if let ::core::option::Option::Some(x1__) = &self.update_interval { sdk__::cbor::write_text(s__, "update_interval"); sdk__::cbor::write_uint(s__, u64::from(*(x1__))); }  } }
impl sdk__::typed::FromValid for Time { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { ntp_server: <sdk__::typed::BoundedText<1, 255>>::new((v__.get("ntp_server")?).as_str()?).ok()?, update_interval: match v__.get("update_interval") { ::core::option::Option::Some(x1__) => ::core::option::Option::Some(<u32>::try_from((x1__).as_u64()?).ok()?), ::core::option::Option::None => ::core::option::Option::None }, }) } }
impl sdk__::wipe::Wipe for Time { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.ntp_server); if let ::core::option::Option::Some(x1__) = &mut self.update_interval { sdk__::wipe::Wipe::wipe(x1__); } self.update_interval = ::core::option::Option::None; } }
impl sdk__::typed::Typed for Time { fn schema() -> &'static sdk__::schema::Node { &S__Time } }
pub static S__Time: sdk__::schema::Node = sdk__::schema::Node::Map(&F__45);
static F__1: [sdk__::schema::Field; 1] = [sdk__::schema::Field { name: "port", optional: false, node: &sdk__::schema::UINT16 }];
static F__2: [sdk__::schema::Field; 1] = [sdk__::schema::Field { name: "prolonged_bootstrap_period", optional: false, node: &sdk__::schema::UINT32 }];
static N__3: sdk__::schema::Node = sdk__::schema::Node::Bytes(sdk__::schema::Size { min: 32, max: 32 });
static F__4: [sdk__::schema::Field; 2] = [sdk__::schema::Field { name: "file", optional: false, node: &S__Path }, sdk__::schema::Field { name: "sha256", optional: true, node: &N__3 }];
static N__5: sdk__::schema::Node = sdk__::schema::Node::Text(sdk__::schema::Size { min: 1, max: 512 });
static F__6: [sdk__::schema::Field; 2] = [sdk__::schema::Field { name: "filter", optional: true, node: &N__5 }, sdk__::schema::Field { name: "level", optional: false, node: &S__Log_Level }];
static N__7: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("info"));
static N__8: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("warn"));
static N__9: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("debug"));
static N__10: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("error"));
static N__11: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("trace"));
static I__12: [&sdk__::schema::Node; 5] = [&N__7, &N__8, &N__9, &N__10, &N__11];
static P__13: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(0);
static P__14: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(1);
static P__15: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(2);
static P__16: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(3);
static P__17: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(4);
static B__18: [sdk__::schema::Branch; 7] = [sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Literal(sdk__::schema::Literal::Text("info")), next: ::core::option::Option::Some(&P__13) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Literal(sdk__::schema::Literal::Text("warn")), next: ::core::option::Option::Some(&P__14) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Literal(sdk__::schema::Literal::Text("debug")), next: ::core::option::Option::Some(&P__15) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Literal(sdk__::schema::Literal::Text("error")), next: ::core::option::Option::Some(&P__16) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Literal(sdk__::schema::Literal::Text("trace")), next: ::core::option::Option::Some(&P__17) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Other, next: ::core::option::Option::None }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::NotApplicable, next: ::core::option::Option::None }];
static P__19: sdk__::schema::Plan = sdk__::schema::Plan::Test(sdk__::schema::Test::ScalarLiteral, "", &B__18);
static F__20: [sdk__::schema::Field; 1] = [sdk__::schema::Field { name: "open_metrics", optional: true, node: &sdk__::schema::BOOL }];
static N__21: sdk__::schema::Node = sdk__::schema::Node::Text(sdk__::schema::Size { min: 1, max: 256 });
static N__22: sdk__::schema::Node = sdk__::schema::Node::Text(sdk__::schema::Size { min: 1, max: 256 });
static N__23: sdk__::schema::Node = sdk__::schema::Node::List(&N__22);
static N__24: sdk__::schema::Node = sdk__::schema::Node::Text(sdk__::schema::Size { min: 1, max: 64 });
static F__25: [sdk__::schema::Field; 5] = [sdk__::schema::Field { name: "external_address", optional: true, node: &N__21 }, sdk__::schema::Field { name: "initial_peers", optional: true, node: &N__23 }, sdk__::schema::Field { name: "listen_host", optional: false, node: &N__24 }, sdk__::schema::Field { name: "nat", optional: false, node: &S__Network_Nat }, sdk__::schema::Field { name: "port", optional: false, node: &sdk__::schema::UINT16 }];
static N__26: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("static"));
static N__27: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("traversal"));
static I__28: [&sdk__::schema::Node; 2] = [&N__26, &N__27];
static P__29: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(0);
static P__30: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(1);
static B__31: [sdk__::schema::Branch; 4] = [sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Literal(sdk__::schema::Literal::Text("static")), next: ::core::option::Option::Some(&P__29) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Literal(sdk__::schema::Literal::Text("traversal")), next: ::core::option::Option::Some(&P__30) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Other, next: ::core::option::Option::None }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::NotApplicable, next: ::core::option::Option::None }];
static P__32: sdk__::schema::Plan = sdk__::schema::Plan::Test(sdk__::schema::Test::ScalarLiteral, "", &B__31);
static F__33: [sdk__::schema::Field; 5] = [sdk__::schema::Field { name: "auto_claim", optional: true, node: &sdk__::schema::BOOL }, sdk__::schema::Field { name: "claim_tick_seconds", optional: true, node: &sdk__::schema::UINT32 }, sdk__::schema::Field { name: "max_threads", optional: true, node: &sdk__::schema::UINT16 }, sdk__::schema::Field { name: "max_tickets_per_block", optional: true, node: &sdk__::schema::UINT16 }, sdk__::schema::Field { name: "mining", optional: true, node: &sdk__::schema::BOOL }];
static N__34: sdk__::schema::Node = sdk__::schema::Node::Text(sdk__::schema::Size { min: 1, max: 64 });
static N__35: sdk__::schema::Node = sdk__::schema::Node::List(&N__34);
static F__36: [sdk__::schema::Field; 5] = [sdk__::schema::Field { name: "kinds", optional: false, node: &N__35 }, sdk__::schema::Field { name: "max_operations", optional: false, node: &sdk__::schema::UINT16 }, sdk__::schema::Field { name: "max_size", optional: false, node: &sdk__::schema::UINT32 }, sdk__::schema::Field { name: "max_waiting", optional: false, node: &sdk__::schema::UINT16 }, sdk__::schema::Field { name: "proofs_per_second", optional: false, node: &sdk__::schema::UINT16 }];
static F__37: [sdk__::schema::Field; 9] = [sdk__::schema::Field { name: "blend", optional: false, node: &S__Blend }, sdk__::schema::Field { name: "cryptarchia", optional: true, node: &S__Cryptarchia }, sdk__::schema::Field { name: "deployment", optional: false, node: &S__Root_Deployment }, sdk__::schema::Field { name: "log", optional: true, node: &S__Log }, sdk__::schema::Field { name: "metrics", optional: true, node: &S__Metrics }, sdk__::schema::Field { name: "network", optional: false, node: &S__Network }, sdk__::schema::Field { name: "pow", optional: true, node: &S__Pow }, sdk__::schema::Field { name: "public_send", optional: true, node: &S__PublicSend }, sdk__::schema::Field { name: "time", optional: false, node: &S__Time }];
static N__38: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("built-in"));
static I__39: [&sdk__::schema::Node; 2] = [&S__DeploymentFile, &N__38];
static P__40: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(1);
static P__41: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(0);
static B__42: [sdk__::schema::Branch; 8] = [sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Major(0), next: ::core::option::Option::None }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Major(1), next: ::core::option::Option::None }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Major(2), next: ::core::option::Option::None }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Major(3), next: ::core::option::Option::Some(&P__40) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Major(4), next: ::core::option::Option::None }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Major(5), next: ::core::option::Option::Some(&P__41) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Major(6), next: ::core::option::Option::None }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Major(7), next: ::core::option::Option::None }];
static P__43: sdk__::schema::Plan = sdk__::schema::Plan::Test(sdk__::schema::Test::MajorType, "", &B__42);
static N__44: sdk__::schema::Node = sdk__::schema::Node::Text(sdk__::schema::Size { min: 1, max: 255 });
static F__45: [sdk__::schema::Field; 2] = [sdk__::schema::Field { name: "ntp_server", optional: false, node: &N__44 }, sdk__::schema::Field { name: "update_interval", optional: true, node: &sdk__::schema::UINT32 }];
}
}
/// The C mirror of blockchain_module_types.h: its declarations, laid out as the C compiler lays them out.
#[rustfmt::skip]
pub mod C {
use ::logos_sdk as sdk__;
pub type logos_bstr_size_0_1024_t = *const u8;
pub type logos_tstr_size_0_1048576_t = *const ::std::ffi::c_char;
pub type logos_tstr_size_0_256_t = *const ::std::ffi::c_char;
pub type logos_tstr_size_0_512_t = *const ::std::ffi::c_char;
pub type logos_tstr_size_0_64_t = *const ::std::ffi::c_char;
pub type logos_tstr_size_1_128_t = *const ::std::ffi::c_char;
pub type logos_tstr_size_1_256_t = *const ::std::ffi::c_char;
pub type logos_tstr_size_1_512_t = *const ::std::ffi::c_char;
pub type logos_tstr_size_1_64_t = *const ::std::ffi::c_char;
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_blockchain_Balance_response_AR_Not_found_t {
    pub status: *const ::std::ffi::c_char,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_blockchain_Blend_core_t {
    pub epoch_peers_healthy: u64,
    pub epoch_peers_total: u64,
    pub tokens_collected_in_current_epoch: u64,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_blockchain_Blend_requirements_response_AR_Ok_t {
    pub declaration_activation_delay_epochs: u32,
    pub inactivity_timeout_epochs: u32,
    pub minimum_network_size_for_rewards: u64,
    pub minimum_stake: u64,
    pub status: *const ::std::ffi::c_char,
    pub withdrawal_unlock_delay_epochs: u32,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_blockchain_Blend_reward_estimate_t {
    pub activity_epoch: u32,
    pub did_submit_proof: bool,
    pub estimated_reward: u64,
    pub in_activity_epoch: bool,
    pub is_premium: bool,
    pub network_proofs: u64,
    pub network_size: u64,
    pub pool: u64,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_blockchain_Block_events_response_AR_Not_found_t {
    pub status: *const ::std::ffi::c_char,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_blockchain_Block_response_AR_Not_found_t {
    pub status: *const ::std::ffi::c_char,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_blockchain_Blocks_entry_AR_Unmapped_t {
    pub kind: *const ::std::ffi::c_char,
    pub slot: u64,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_blockchain_Channel_state_response_AR_Not_found_t {
    pub status: *const ::std::ffi::c_char,
}
pub type logos_blockchain_Code_t = logos_tstr_size_1_64_t;
pub type logos_blockchain_Cryptarchia_info_response_AR_Ok_Mode_KIND_t = u32;
pub const LOGOS_ARM_blockchain_Cryptarchia_info_response_AR_Ok_Mode_CASE_Bootstrapping: logos_blockchain_Cryptarchia_info_response_AR_Ok_Mode_KIND_t = 0;
pub const LOGOS_ARM_blockchain_Cryptarchia_info_response_AR_Ok_Mode_CASE_Online: logos_blockchain_Cryptarchia_info_response_AR_Ok_Mode_KIND_t = 1;
pub const LOGOS_ARM_blockchain_Cryptarchia_info_response_AR_Ok_Mode_CASE_Other: logos_blockchain_Cryptarchia_info_response_AR_Ok_Mode_KIND_t = 2;
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_blockchain_Cryptarchia_info_response_AR_Ok_Mode_t {
    pub kind: logos_blockchain_Cryptarchia_info_response_AR_Ok_Mode_KIND_t,
}
pub type logos_blockchain_Declaration_state_KIND_t = u32;
pub const LOGOS_ARM_blockchain_Declaration_state_CASE_Activating: logos_blockchain_Declaration_state_KIND_t = 0;
pub const LOGOS_ARM_blockchain_Declaration_state_CASE_Active: logos_blockchain_Declaration_state_KIND_t = 1;
pub const LOGOS_ARM_blockchain_Declaration_state_CASE_Inactive: logos_blockchain_Declaration_state_KIND_t = 2;
pub const LOGOS_ARM_blockchain_Declaration_state_CASE_Not_declared: logos_blockchain_Declaration_state_KIND_t = 3;
pub const LOGOS_ARM_blockchain_Declaration_state_CASE_Pending: logos_blockchain_Declaration_state_KIND_t = 4;
pub const LOGOS_ARM_blockchain_Declaration_state_CASE_Withdrawn: logos_blockchain_Declaration_state_KIND_t = 5;
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_blockchain_Declaration_state_t {
    pub kind: logos_blockchain_Declaration_state_KIND_t,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_blockchain_Era_timing_t {
    pub first_epoch: u32,
    pub slot_duration_ms: u64,
    pub slots_per_epoch: u64,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_blockchain_Fork_digest_response_AR_Ok_t {
    pub fork_digest: [u8; 32],
    pub status: *const ::std::ffi::c_char,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_blockchain_Groth16_proof_t {
    pub pi_a: [u8; 32],
    pub pi_b: [u8; 64],
    pub pi_c: [u8; 32],
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_blockchain_Hash_t {
    pub data: [u8; 32],
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_blockchain_Header_id_t {
    pub data: [u8; 32],
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_blockchain_Key_t {
    pub data: [u8; 32],
}
pub type logos_blockchain_Key_title_t = logos_tstr_size_1_64_t;
pub type logos_blockchain_Key_type_KIND_t = u32;
pub const LOGOS_ARM_blockchain_Key_type_CASE_Ed25519: logos_blockchain_Key_type_KIND_t = 0;
pub const LOGOS_ARM_blockchain_Key_type_CASE_Zk: logos_blockchain_Key_type_KIND_t = 1;
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_blockchain_Key_type_t {
    pub kind: logos_blockchain_Key_type_KIND_t,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_blockchain_Leader_claim_proof_t {
    pub kind: *const ::std::ffi::c_char,
    pub proof: [u8; 128],
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_blockchain_Network_info_response_AR_Ok_t {
    pub connections: u32,
    pub discovered_peers: u32,
    pub peers: u32,
    pub pending_connections: u32,
    pub status: *const ::std::ffi::c_char,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_blockchain_No_proof_t {
    pub kind: *const ::std::ffi::c_char,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_blockchain_Node_info_response_AR_Ok_t {
    pub chain_id: logos_tstr_size_1_256_t,
    pub commit: logos_tstr_size_0_64_t,
    pub peer_id: logos_tstr_size_1_128_t,
    pub status: *const ::std::ffi::c_char,
    pub version: logos_tstr_size_1_64_t,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_blockchain_Note_id_t {
    pub data: [u8; 32],
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_blockchain_Open_metrics_response_AR_Ok_t {
    pub status: *const ::std::ffi::c_char,
    pub text: *const ::std::ffi::c_char,
}
pub type logos_blockchain_Peer_id_t = logos_tstr_size_1_128_t;
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_blockchain_Pow_claimable_rewards_response_AR_Ok_t {
    pub claimable_tickets: u64,
    pub slots_until_expiry: *const u64,
    pub slots_until_expiry_count: usize,
    pub status: *const ::std::ffi::c_char,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_blockchain_Pow_start_mining_response_AR_Ok_t {
    pub status: *const ::std::ffi::c_char,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_blockchain_Pow_stop_mining_response_AR_Ok_t {
    pub status: *const ::std::ffi::c_char,
}
pub type logos_blockchain_Proof_reason_KIND_t = u32;
pub const LOGOS_ARM_blockchain_Proof_reason_CASE_Declaration_not_found: logos_blockchain_Proof_reason_KIND_t = 0;
pub const LOGOS_ARM_blockchain_Proof_reason_CASE_First_epoch: logos_blockchain_Proof_reason_KIND_t = 1;
pub const LOGOS_ARM_blockchain_Proof_reason_CASE_Funding_failed: logos_blockchain_Proof_reason_KIND_t = 2;
pub const LOGOS_ARM_blockchain_Proof_reason_CASE_Mempool_rejected: logos_blockchain_Proof_reason_KIND_t = 3;
pub const LOGOS_ARM_blockchain_Proof_reason_CASE_Network_below_minimum: logos_blockchain_Proof_reason_KIND_t = 4;
pub const LOGOS_ARM_blockchain_Proof_reason_CASE_No_proof: logos_blockchain_Proof_reason_KIND_t = 5;
pub const LOGOS_ARM_blockchain_Proof_reason_CASE_Not_in_activity_epoch: logos_blockchain_Proof_reason_KIND_t = 6;
pub const LOGOS_ARM_blockchain_Proof_reason_CASE_Transaction_build_failed: logos_blockchain_Proof_reason_KIND_t = 7;
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_blockchain_Proof_reason_t {
    pub kind: logos_blockchain_Proof_reason_KIND_t,
}
pub type logos_blockchain_Proof_state_KIND_t = u32;
pub const LOGOS_ARM_blockchain_Proof_state_CASE_Accepted: logos_blockchain_Proof_state_KIND_t = 0;
pub const LOGOS_ARM_blockchain_Proof_state_CASE_Failed: logos_blockchain_Proof_state_KIND_t = 1;
pub const LOGOS_ARM_blockchain_Proof_state_CASE_Not_required: logos_blockchain_Proof_state_KIND_t = 2;
pub const LOGOS_ARM_blockchain_Proof_state_CASE_Pending: logos_blockchain_Proof_state_KIND_t = 3;
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_blockchain_Proof_state_t {
    pub kind: logos_blockchain_Proof_state_KIND_t,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_blockchain_Protocol_names_t {
    pub blend: logos_tstr_size_1_256_t,
    pub chain_sync: logos_tstr_size_1_256_t,
    pub cryptarchia: logos_tstr_size_1_256_t,
    pub identify: logos_tstr_size_1_256_t,
    pub kademlia: logos_tstr_size_1_256_t,
    pub mempool: logos_tstr_size_1_256_t,
}
pub type logos_blockchain_Reason_t = logos_tstr_size_0_512_t;
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_blockchain_Request_id_t {
    pub data: [u8; 16],
}
pub type logos_blockchain_Service_type_t = *const ::std::ffi::c_char;
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_blockchain_Signature_t {
    pub data: [u8; 64],
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_blockchain_Spend_status_response_AR_Interrupted_t {
    pub status: *const ::std::ffi::c_char,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_blockchain_Spend_status_response_AR_Running_t {
    pub status: *const ::std::ffi::c_char,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_blockchain_Spend_status_response_AR_Unknown_t {
    pub status: *const ::std::ffi::c_char,
}
pub type logos_blockchain_Tick_unit_KIND_t = u32;
pub const LOGOS_ARM_blockchain_Tick_unit_CASE_Seconds: logos_blockchain_Tick_unit_KIND_t = 0;
pub const LOGOS_ARM_blockchain_Tick_unit_CASE_Slots: logos_blockchain_Tick_unit_KIND_t = 1;
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_blockchain_Tick_unit_t {
    pub kind: logos_blockchain_Tick_unit_KIND_t,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_blockchain_Transaction_response_AR_Not_found_t {
    pub status: *const ::std::ffi::c_char,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_blockchain_Wallet_notes_response_AR_Not_found_t {
    pub status: *const ::std::ffi::c_char,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_blockchain_public_read_Chain_effects_response_AR_Not_found_t {
    pub status: *const ::std::ffi::c_char,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_blockchain_public_read_Channel_view_response_AR_Not_found_t {
    pub status: *const ::std::ffi::c_char,
}
pub type logos_blockchain_public_read_Code_t = logos_tstr_size_1_64_t;
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_blockchain_public_read_Hash_t {
    pub data: [u8; 32],
}
pub type logos_blockchain_public_read_Kind_t = logos_tstr_size_1_64_t;
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_blockchain_public_read_Note_id_t {
    pub data: [u8; 32],
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_blockchain_public_read_Public_key_t {
    pub data: [u8; 32],
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_blockchain_public_read_Raw_transaction_response_AR_Not_found_t {
    pub status: *const ::std::ffi::c_char,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_blockchain_public_read_Raw_transaction_response_AR_Ok_t {
    pub has_fork_digest: bool,
    pub fork_digest: [u8; 32],
    pub status: *const ::std::ffi::c_char,
    pub transaction: *const u8,
    pub transaction_len: usize,
}
pub type logos_blockchain_public_read_Reason_t = logos_tstr_size_0_512_t;
pub type logos_blockchain_public_read_Transaction_terms_response_AR_Ok_Mode_KIND_t = u32;
pub const LOGOS_ARM_blockchain_public_read_Transaction_terms_response_AR_Ok_Mode_CASE_Bootstrapping: logos_blockchain_public_read_Transaction_terms_response_AR_Ok_Mode_KIND_t = 0;
pub const LOGOS_ARM_blockchain_public_read_Transaction_terms_response_AR_Ok_Mode_CASE_Online: logos_blockchain_public_read_Transaction_terms_response_AR_Ok_Mode_KIND_t = 1;
pub const LOGOS_ARM_blockchain_public_read_Transaction_terms_response_AR_Ok_Mode_CASE_Other: logos_blockchain_public_read_Transaction_terms_response_AR_Ok_Mode_KIND_t = 2;
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_blockchain_public_read_Transaction_terms_response_AR_Ok_Mode_t {
    pub kind: logos_blockchain_public_read_Transaction_terms_response_AR_Ok_Mode_KIND_t,
}
pub type logos_blockchain_public_send_Code_t = logos_tstr_size_1_64_t;
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_blockchain_public_send_Hash_t {
    pub data: [u8; 32],
}
pub type logos_blockchain_public_send_Kind_t = logos_tstr_size_1_64_t;
pub type logos_blockchain_public_send_Reason_t = logos_tstr_size_0_512_t;
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_lcn_NS_metrics_source_Collect_open_metrics_text_response_AR_Map_text_t {
    pub text: logos_tstr_size_0_1048576_t,
}
pub type logos_lcn_NS_metrics_source_Failure_Code_KIND_t = u32;
pub const LOGOS_ARM_lcn_NS_metrics_source_Failure_Code_CASE_Failed: logos_lcn_NS_metrics_source_Failure_Code_KIND_t = 0;
pub const LOGOS_ARM_lcn_NS_metrics_source_Failure_Code_CASE_Metrics_off: logos_lcn_NS_metrics_source_Failure_Code_KIND_t = 1;
pub const LOGOS_ARM_lcn_NS_metrics_source_Failure_Code_CASE_Too_large: logos_lcn_NS_metrics_source_Failure_Code_KIND_t = 2;
pub const LOGOS_ARM_lcn_NS_metrics_source_Failure_Code_CASE_Unavailable: logos_lcn_NS_metrics_source_Failure_Code_KIND_t = 3;
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_lcn_NS_metrics_source_Failure_Code_t {
    pub kind: logos_lcn_NS_metrics_source_Failure_Code_KIND_t,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_lcn_NS_metrics_source_Label_t {
    pub name: logos_tstr_size_1_128_t,
    pub value: logos_tstr_size_0_256_t,
}
pub type logos_lcn_NS_metrics_source_Metric_kind_KIND_t = u32;
pub const LOGOS_ARM_lcn_NS_metrics_source_Metric_kind_CASE_Counter: logos_lcn_NS_metrics_source_Metric_kind_KIND_t = 0;
pub const LOGOS_ARM_lcn_NS_metrics_source_Metric_kind_CASE_Gauge: logos_lcn_NS_metrics_source_Metric_kind_KIND_t = 1;
pub const LOGOS_ARM_lcn_NS_metrics_source_Metric_kind_CASE_Gaugehistogram: logos_lcn_NS_metrics_source_Metric_kind_KIND_t = 2;
pub const LOGOS_ARM_lcn_NS_metrics_source_Metric_kind_CASE_Histogram: logos_lcn_NS_metrics_source_Metric_kind_KIND_t = 3;
pub const LOGOS_ARM_lcn_NS_metrics_source_Metric_kind_CASE_Info: logos_lcn_NS_metrics_source_Metric_kind_KIND_t = 4;
pub const LOGOS_ARM_lcn_NS_metrics_source_Metric_kind_CASE_Stateset: logos_lcn_NS_metrics_source_Metric_kind_KIND_t = 5;
pub const LOGOS_ARM_lcn_NS_metrics_source_Metric_kind_CASE_Summary: logos_lcn_NS_metrics_source_Metric_kind_KIND_t = 6;
pub const LOGOS_ARM_lcn_NS_metrics_source_Metric_kind_CASE_Unknown: logos_lcn_NS_metrics_source_Metric_kind_KIND_t = 7;
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_lcn_NS_metrics_source_Metric_kind_t {
    pub kind: logos_lcn_NS_metrics_source_Metric_kind_KIND_t,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_blockchain_Add_placed_key_response_AR_Next_start_ok_t {
    pub applies: *const ::std::ffi::c_char,
    pub public_key: logos_blockchain_Key_t,
    pub status: *const ::std::ffi::c_char,
    pub title: logos_blockchain_Key_title_t,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_blockchain_Add_placed_key_response_AR_Unavailable_t {
    pub code: logos_blockchain_Code_t,
    pub reason: logos_blockchain_Reason_t,
    pub status: *const ::std::ffi::c_char,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_blockchain_Balance_response_AR_Ok_t {
    pub balance: u64,
    pub status: *const ::std::ffi::c_char,
    pub tip: logos_blockchain_Header_id_t,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_blockchain_Balance_response_AR_Unavailable_t {
    pub code: logos_blockchain_Code_t,
    pub reason: logos_blockchain_Reason_t,
    pub status: *const ::std::ffi::c_char,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_blockchain_Blend_activity_t {
    pub has_activity_epoch: bool,
    pub activity_epoch: u32,
    pub last_active_epoch: u32,
    pub has_last_fee: bool,
    pub last_fee: u64,
    pub proof: logos_blockchain_Proof_state_t,
    pub has_proof_reason: bool,
    pub proof_reason: logos_blockchain_Proof_reason_t,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_blockchain_Blend_activity_proof_t {
    pub epoch: u32,
    pub key_nullifier: logos_blockchain_Hash_t,
    pub quota_proof: logos_blockchain_Groth16_proof_t,
    pub selection_randomness: logos_blockchain_Hash_t,
    pub signing_key: logos_blockchain_Key_t,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_blockchain_Blend_declaration_t {
    pub created_epoch: u32,
    pub first_epoch_in_snapshot: u32,
    pub id: logos_blockchain_Hash_t,
    pub locators: *const logos_tstr_size_0_512_t,
    pub locators_count: usize,
    pub locked_note_id: logos_blockchain_Note_id_t,
    pub provider_id: logos_blockchain_Key_t,
    pub has_withdraw_at: bool,
    pub withdraw_at: u32,
    pub zk_id: logos_blockchain_Key_t,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_blockchain_Blend_info_response_AR_Unavailable_t {
    pub code: logos_blockchain_Code_t,
    pub reason: logos_blockchain_Reason_t,
    pub status: *const ::std::ffi::c_char,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_blockchain_Blend_join_as_core_node_response_AR_Declared_t {
    pub declaration_id: logos_blockchain_Hash_t,
    pub status: *const ::std::ffi::c_char,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_blockchain_Blend_join_as_core_node_response_AR_Unavailable_t {
    pub code: logos_blockchain_Code_t,
    pub reason: logos_blockchain_Reason_t,
    pub status: *const ::std::ffi::c_char,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_blockchain_Blend_participation_t {
    pub declaration_id: logos_blockchain_Hash_t,
    pub locators: *const logos_tstr_size_1_512_t,
    pub locators_count: usize,
    pub provider_id: logos_blockchain_Key_t,
    pub service_type: logos_blockchain_Service_type_t,
    pub zk_id: logos_blockchain_Key_t,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_blockchain_Blend_peer_t {
    pub healthy: bool,
    pub peer_id: logos_blockchain_Peer_id_t,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_blockchain_Blend_requirements_response_AR_Unavailable_t {
    pub code: logos_blockchain_Code_t,
    pub reason: logos_blockchain_Reason_t,
    pub status: *const ::std::ffi::c_char,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_blockchain_Blend_rewards_response_AR_Ok_t {
    pub has_estimate: bool,
    pub estimate: logos_blockchain_Blend_reward_estimate_t,
    pub status: *const ::std::ffi::c_char,
    pub zk_id: logos_blockchain_Key_t,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_blockchain_Blend_rewards_response_AR_Unavailable_t {
    pub code: logos_blockchain_Code_t,
    pub reason: logos_blockchain_Reason_t,
    pub status: *const ::std::ffi::c_char,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_blockchain_Blend_status_response_AR_Unavailable_t {
    pub code: logos_blockchain_Code_t,
    pub reason: logos_blockchain_Reason_t,
    pub status: *const ::std::ffi::c_char,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_blockchain_Blend_withdraw_response_AR_Unavailable_t {
    pub code: logos_blockchain_Code_t,
    pub reason: logos_blockchain_Reason_t,
    pub status: *const ::std::ffi::c_char,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_blockchain_Blend_withdraw_response_AR_Withdrawn_t {
    pub status: *const ::std::ffi::c_char,
    pub tx_hash: logos_blockchain_Hash_t,
    pub unlocks_at_epoch: u32,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_blockchain_Block_events_response_AR_Unavailable_t {
    pub code: logos_blockchain_Code_t,
    pub reason: logos_blockchain_Reason_t,
    pub status: *const ::std::ffi::c_char,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_blockchain_Block_response_AR_Unavailable_t {
    pub code: logos_blockchain_Code_t,
    pub reason: logos_blockchain_Reason_t,
    pub status: *const ::std::ffi::c_char,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_blockchain_Blocks_response_AR_Unavailable_t {
    pub code: logos_blockchain_Code_t,
    pub reason: logos_blockchain_Reason_t,
    pub status: *const ::std::ffi::c_char,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_blockchain_Chain_progress_event_t {
    pub header_id: logos_blockchain_Header_id_t,
    pub lib: logos_blockchain_Header_id_t,
    pub lib_slot: u64,
    pub parent_id: logos_blockchain_Header_id_t,
    pub slot: u64,
    pub tip: logos_blockchain_Header_id_t,
    pub tip_slot: u64,
    pub transactions: u32,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_blockchain_Channel_config_op_t {
    pub channel_id: logos_blockchain_Hash_t,
    pub configuration_threshold: u16,
    pub keys: *const logos_blockchain_Key_t,
    pub keys_count: usize,
    pub kind: *const ::std::ffi::c_char,
    pub parent: logos_blockchain_Hash_t,
    pub posting_timeframe: u32,
    pub posting_timeout: u32,
    pub transfer_threshold: u16,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_blockchain_Channel_deposit_op_t {
    pub channel_id: logos_blockchain_Hash_t,
    pub inputs: *const logos_blockchain_Note_id_t,
    pub inputs_count: usize,
    pub kind: *const ::std::ffi::c_char,
    pub metadata: *const u8,
    pub metadata_len: usize,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_blockchain_Channel_deposit_response_AR_Submitted_t {
    pub status: *const ::std::ffi::c_char,
    pub tx_hash: logos_blockchain_Hash_t,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_blockchain_Channel_deposit_response_AR_Unavailable_t {
    pub code: logos_blockchain_Code_t,
    pub reason: logos_blockchain_Reason_t,
    pub status: *const ::std::ffi::c_char,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_blockchain_Channel_deposit_with_notes_response_AR_Submitted_t {
    pub status: *const ::std::ffi::c_char,
    pub tx_hash: logos_blockchain_Hash_t,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_blockchain_Channel_deposit_with_notes_response_AR_Unavailable_t {
    pub code: logos_blockchain_Code_t,
    pub reason: logos_blockchain_Reason_t,
    pub status: *const ::std::ffi::c_char,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_blockchain_Channel_inscribe_op_t {
    pub channel_id: logos_blockchain_Hash_t,
    pub inscription: *const u8,
    pub inscription_len: usize,
    pub kind: *const ::std::ffi::c_char,
    pub parent: logos_blockchain_Hash_t,
    pub signer: logos_blockchain_Key_t,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_blockchain_Channel_signature_t {
    pub key_index: u16,
    pub signature: logos_blockchain_Signature_t,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_blockchain_Channel_state_response_AR_Ok_t {
    pub accredited_keys: *const logos_blockchain_Key_t,
    pub accredited_keys_count: usize,
    pub config_tip_hash: logos_blockchain_Hash_t,
    pub configuration_threshold: u16,
    pub posting_timeframe: u32,
    pub posting_timeout: u32,
    pub status: *const ::std::ffi::c_char,
    pub tip_message: logos_blockchain_Hash_t,
    pub tip_sequencer: u16,
    pub tip_sequencer_starting_slot: u64,
    pub tip_slot: u64,
    pub transfer_threshold: u16,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_blockchain_Channel_state_response_AR_Unavailable_t {
    pub code: logos_blockchain_Code_t,
    pub reason: logos_blockchain_Reason_t,
    pub status: *const ::std::ffi::c_char,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_blockchain_Channel_withdraw_op_t {
    pub channel_id: logos_blockchain_Hash_t,
    pub inputs: *const logos_blockchain_Note_id_t,
    pub inputs_count: usize,
    pub kind: *const ::std::ffi::c_char,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_blockchain_Claimable_voucher_t {
    pub commitment: logos_blockchain_Hash_t,
    pub nullifier: logos_blockchain_Hash_t,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_blockchain_Claimable_vouchers_response_AR_Unavailable_t {
    pub code: logos_blockchain_Code_t,
    pub reason: logos_blockchain_Reason_t,
    pub status: *const ::std::ffi::c_char,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_blockchain_Cryptarchia_info_response_AR_Ok_t {
    pub height: u64,
    pub lib: logos_blockchain_Header_id_t,
    pub mode: logos_blockchain_Cryptarchia_info_response_AR_Ok_Mode_t,
    pub slot: u64,
    pub status: *const ::std::ffi::c_char,
    pub tip: logos_blockchain_Header_id_t,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_blockchain_Cryptarchia_info_response_AR_Unavailable_t {
    pub code: logos_blockchain_Code_t,
    pub reason: logos_blockchain_Reason_t,
    pub status: *const ::std::ffi::c_char,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_blockchain_Deployment_info_response_AR_Ok_t {
    pub chain_id: logos_tstr_size_1_256_t,
    pub genesis_time: u32,
    pub node_version: logos_tstr_size_1_64_t,
    pub protocol_names: logos_blockchain_Protocol_names_t,
    pub status: *const ::std::ffi::c_char,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_blockchain_Deployment_info_response_AR_Unavailable_t {
    pub code: logos_blockchain_Code_t,
    pub reason: logos_blockchain_Reason_t,
    pub status: *const ::std::ffi::c_char,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_blockchain_Deposit_note_t {
    pub note_id: logos_blockchain_Note_id_t,
    pub public_key: logos_blockchain_Key_t,
    pub value: u64,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_blockchain_Ed25519_proof_t {
    pub kind: *const ::std::ffi::c_char,
    pub signature: logos_blockchain_Signature_t,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_blockchain_Fork_digest_response_AR_Unavailable_t {
    pub code: logos_blockchain_Code_t,
    pub reason: logos_blockchain_Reason_t,
    pub status: *const ::std::ffi::c_char,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_blockchain_Generate_key_response_AR_Next_start_ok_t {
    pub applies: *const ::std::ffi::c_char,
    pub public_key: logos_blockchain_Key_t,
    pub status: *const ::std::ffi::c_char,
    pub title: logos_blockchain_Key_title_t,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_blockchain_Generate_key_response_AR_Unavailable_t {
    pub code: logos_blockchain_Code_t,
    pub reason: logos_blockchain_Reason_t,
    pub status: *const ::std::ffi::c_char,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_blockchain_Known_addresses_response_AR_Ok_t {
    pub addresses: *const logos_blockchain_Key_t,
    pub addresses_count: usize,
    pub status: *const ::std::ffi::c_char,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_blockchain_Known_addresses_response_AR_Unavailable_t {
    pub code: logos_blockchain_Code_t,
    pub reason: logos_blockchain_Reason_t,
    pub status: *const ::std::ffi::c_char,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_blockchain_Leader_aged_note_t {
    pub id: logos_blockchain_Note_id_t,
    pub public_key: logos_blockchain_Key_t,
    pub value: u64,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_blockchain_Leader_aged_notes_response_AR_Unavailable_t {
    pub code: logos_blockchain_Code_t,
    pub reason: logos_blockchain_Reason_t,
    pub status: *const ::std::ffi::c_char,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_blockchain_Leader_claim_op_t {
    pub kind: *const ::std::ffi::c_char,
    pub public_key: logos_blockchain_Key_t,
    pub rewards_root: logos_blockchain_Hash_t,
    pub voucher_nullifier: logos_blockchain_Hash_t,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_blockchain_Leader_claim_response_AR_Submitted_t {
    pub status: *const ::std::ffi::c_char,
    pub tx_hash: logos_blockchain_Hash_t,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_blockchain_Leader_claim_response_AR_Unavailable_t {
    pub code: logos_blockchain_Code_t,
    pub reason: logos_blockchain_Reason_t,
    pub status: *const ::std::ffi::c_char,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_blockchain_Leader_proof_t {
    pub entropy_contribution: logos_blockchain_Hash_t,
    pub leader_key: logos_blockchain_Key_t,
    pub proof: [u8; 128],
    pub voucher_cm: logos_blockchain_Hash_t,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_blockchain_Lib_event_t {
    pub header_id: logos_blockchain_Header_id_t,
    pub height: u64,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_blockchain_Network_info_response_AR_Unavailable_t {
    pub code: logos_blockchain_Code_t,
    pub reason: logos_blockchain_Reason_t,
    pub status: *const ::std::ffi::c_char,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_blockchain_New_block_event_t {
    pub header_id: logos_blockchain_Header_id_t,
    pub parent_id: logos_blockchain_Header_id_t,
    pub slot: u64,
    pub transactions: *const logos_blockchain_Hash_t,
    pub transactions_count: usize,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_blockchain_Node_info_response_AR_Unavailable_t {
    pub code: logos_blockchain_Code_t,
    pub reason: logos_blockchain_Reason_t,
    pub status: *const ::std::ffi::c_char,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_blockchain_Note_t {
    pub public_key: logos_blockchain_Key_t,
    pub value: u64,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_blockchain_Open_metrics_response_AR_Unavailable_t {
    pub code: logos_blockchain_Code_t,
    pub reason: logos_blockchain_Reason_t,
    pub status: *const ::std::ffi::c_char,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_blockchain_Participation_data_response_AR_Unavailable_t {
    pub code: logos_blockchain_Code_t,
    pub reason: logos_blockchain_Reason_t,
    pub status: *const ::std::ffi::c_char,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_blockchain_Pow_claim_op_t {
    pub block_hash: logos_blockchain_Hash_t,
    pub epoch_nonce: logos_blockchain_Hash_t,
    pub kind: *const ::std::ffi::c_char,
    pub public_key: logos_blockchain_Key_t,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_blockchain_Pow_claim_response_AR_Submitted_t {
    pub status: *const ::std::ffi::c_char,
    pub tx_hash: logos_blockchain_Hash_t,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_blockchain_Pow_claim_response_AR_Unavailable_t {
    pub code: logos_blockchain_Code_t,
    pub reason: logos_blockchain_Reason_t,
    pub status: *const ::std::ffi::c_char,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_blockchain_Pow_claim_target_t {
    pub has_balance: bool,
    pub balance: u64,
    pub public_key: logos_blockchain_Key_t,
    pub threshold: u64,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_blockchain_Pow_claimable_rewards_response_AR_Unavailable_t {
    pub code: logos_blockchain_Code_t,
    pub reason: logos_blockchain_Reason_t,
    pub status: *const ::std::ffi::c_char,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_blockchain_Pow_start_mining_response_AR_Unavailable_t {
    pub code: logos_blockchain_Code_t,
    pub reason: logos_blockchain_Reason_t,
    pub status: *const ::std::ffi::c_char,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_blockchain_Pow_status_response_AR_Unavailable_t {
    pub code: logos_blockchain_Code_t,
    pub reason: logos_blockchain_Reason_t,
    pub status: *const ::std::ffi::c_char,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_blockchain_Pow_stop_mining_response_AR_Unavailable_t {
    pub code: logos_blockchain_Code_t,
    pub reason: logos_blockchain_Reason_t,
    pub status: *const ::std::ffi::c_char,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_blockchain_Sdp_declare_op_t {
    pub kind: *const ::std::ffi::c_char,
    pub locators: *const logos_tstr_size_1_512_t,
    pub locators_count: usize,
    pub provider_id: logos_blockchain_Key_t,
    pub service_note_id: logos_blockchain_Note_id_t,
    pub service_type: logos_blockchain_Service_type_t,
    pub zk_id: logos_blockchain_Key_t,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_blockchain_Sdp_note_unlocked_t {
    pub declaration_id: logos_blockchain_Hash_t,
    pub kind: *const ::std::ffi::c_char,
    pub note_id: logos_blockchain_Note_id_t,
    pub service_type: logos_blockchain_Service_type_t,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_blockchain_Sdp_withdraw_op_t {
    pub declaration_id: logos_blockchain_Hash_t,
    pub kind: *const ::std::ffi::c_char,
    pub nonce: u64,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_blockchain_Spend_status_response_AR_Declared_t {
    pub declaration_id: logos_blockchain_Hash_t,
    pub status: *const ::std::ffi::c_char,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_blockchain_Spend_status_response_AR_Failed_t {
    pub code: logos_blockchain_Code_t,
    pub status: *const ::std::ffi::c_char,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_blockchain_Spend_status_response_AR_Included_t {
    pub header_id: logos_blockchain_Header_id_t,
    pub slot: u64,
    pub status: *const ::std::ffi::c_char,
    pub tx_hash: logos_blockchain_Hash_t,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_blockchain_Spend_status_response_AR_Submitted_t {
    pub status: *const ::std::ffi::c_char,
    pub tx_hash: logos_blockchain_Hash_t,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_blockchain_Spend_status_response_AR_Unavailable_t {
    pub code: logos_blockchain_Code_t,
    pub reason: logos_blockchain_Reason_t,
    pub status: *const ::std::ffi::c_char,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_blockchain_Spend_status_response_AR_Withdrawn_t {
    pub status: *const ::std::ffi::c_char,
    pub tx_hash: logos_blockchain_Hash_t,
    pub unlocks_at_epoch: u32,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_blockchain_Submit_signed_transaction_response_AR_Submitted_t {
    pub status: *const ::std::ffi::c_char,
    pub tx_hash: logos_blockchain_Hash_t,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_blockchain_Submit_signed_transaction_response_AR_Unavailable_t {
    pub code: logos_blockchain_Code_t,
    pub reason: logos_blockchain_Reason_t,
    pub status: *const ::std::ffi::c_char,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_blockchain_Time_info_response_AR_Ok_t {
    pub current_epoch: u32,
    pub current_slot: u64,
    pub eras: *const logos_blockchain_Era_timing_t,
    pub eras_count: usize,
    pub genesis_time: i64,
    pub status: *const ::std::ffi::c_char,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_blockchain_Time_info_response_AR_Unavailable_t {
    pub code: logos_blockchain_Code_t,
    pub reason: logos_blockchain_Reason_t,
    pub status: *const ::std::ffi::c_char,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_blockchain_Transaction_response_AR_Unavailable_t {
    pub code: logos_blockchain_Code_t,
    pub reason: logos_blockchain_Reason_t,
    pub status: *const ::std::ffi::c_char,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_blockchain_Transfer_funds_response_AR_Submitted_t {
    pub status: *const ::std::ffi::c_char,
    pub tx_hash: logos_blockchain_Hash_t,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_blockchain_Transfer_funds_response_AR_Unavailable_t {
    pub code: logos_blockchain_Code_t,
    pub reason: logos_blockchain_Reason_t,
    pub status: *const ::std::ffi::c_char,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_blockchain_Wallet_fund_tx_response_AR_Unavailable_t {
    pub code: logos_blockchain_Code_t,
    pub reason: logos_blockchain_Reason_t,
    pub status: *const ::std::ffi::c_char,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_blockchain_Wallet_note_t {
    pub id: logos_blockchain_Note_id_t,
    pub value: u64,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_blockchain_Wallet_notes_response_AR_Unavailable_t {
    pub code: logos_blockchain_Code_t,
    pub reason: logos_blockchain_Reason_t,
    pub status: *const ::std::ffi::c_char,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_blockchain_Zk_and_ed25519_proof_t {
    pub ed25519_signature: logos_blockchain_Signature_t,
    pub kind: *const ::std::ffi::c_char,
    pub zk_signature: logos_blockchain_Groth16_proof_t,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_blockchain_Zk_proof_t {
    pub kind: *const ::std::ffi::c_char,
    pub signature: logos_blockchain_Groth16_proof_t,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_blockchain_public_read_Chain_effects_response_AR_Unavailable_t {
    pub code: logos_blockchain_public_read_Code_t,
    pub reason: logos_blockchain_public_read_Reason_t,
    pub status: *const ::std::ffi::c_char,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_blockchain_public_read_Chain_moved_event_t {
    pub lib: logos_blockchain_public_read_Hash_t,
    pub lib_slot: u64,
    pub tip: logos_blockchain_public_read_Hash_t,
    pub tip_slot: u64,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_blockchain_public_read_Channel_view_response_AR_Ok_t {
    pub accredited_keys: *const logos_blockchain_public_read_Public_key_t,
    pub accredited_keys_count: usize,
    pub config_tip_hash: logos_blockchain_public_read_Hash_t,
    pub configuration_threshold: u16,
    pub posting_timeframe: u32,
    pub posting_timeout: u32,
    pub status: *const ::std::ffi::c_char,
    pub tip: logos_blockchain_public_read_Hash_t,
    pub tip_message: logos_blockchain_public_read_Hash_t,
    pub tip_sequencer: u16,
    pub tip_sequencer_starting_slot: u64,
    pub tip_slot: u64,
    pub transfer_threshold: u16,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_blockchain_public_read_Channel_view_response_AR_Unavailable_t {
    pub code: logos_blockchain_public_read_Code_t,
    pub reason: logos_blockchain_public_read_Reason_t,
    pub status: *const ::std::ffi::c_char,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_blockchain_public_read_Made_note_t {
    pub output_index: u64,
    pub public_key: logos_blockchain_public_read_Public_key_t,
    pub value: u64,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_blockchain_public_read_Operation_gas_t {
    pub gas: u64,
    pub kind: logos_blockchain_public_read_Kind_t,
    pub per_key: bool,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_blockchain_public_read_Raw_transaction_response_AR_Unavailable_t {
    pub code: logos_blockchain_public_read_Code_t,
    pub reason: logos_blockchain_public_read_Reason_t,
    pub status: *const ::std::ffi::c_char,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_blockchain_public_read_Transaction_terms_response_AR_Unavailable_t {
    pub code: logos_blockchain_public_read_Code_t,
    pub reason: logos_blockchain_public_read_Reason_t,
    pub status: *const ::std::ffi::c_char,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_blockchain_public_send_Send_terms_response_AR_Ok_t {
    pub kinds: *const logos_blockchain_public_send_Kind_t,
    pub kinds_count: usize,
    pub max_operations: u64,
    pub max_size: u64,
    pub status: *const ::std::ffi::c_char,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_blockchain_public_send_Send_terms_response_AR_Unavailable_t {
    pub code: logos_blockchain_public_send_Code_t,
    pub reason: logos_blockchain_public_send_Reason_t,
    pub status: *const ::std::ffi::c_char,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_blockchain_public_send_Send_transaction_response_AR_Refused_t {
    pub code: logos_blockchain_public_send_Code_t,
    pub reason: logos_blockchain_public_send_Reason_t,
    pub status: *const ::std::ffi::c_char,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_blockchain_public_send_Send_transaction_response_AR_Submitted_t {
    pub status: *const ::std::ffi::c_char,
    pub tx_hash: logos_blockchain_public_send_Hash_t,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_blockchain_public_send_Send_transaction_response_AR_Unavailable_t {
    pub code: logos_blockchain_public_send_Code_t,
    pub reason: logos_blockchain_public_send_Reason_t,
    pub status: *const ::std::ffi::c_char,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_lcn_NS_metrics_source_Failure_t {
    pub code: logos_lcn_NS_metrics_source_Failure_Code_t,
    pub has_detail: bool,
    pub detail: logos_tstr_size_1_256_t,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_lcn_NS_metrics_source_Metric_t {
    pub help: logos_tstr_size_0_512_t,
    pub kind: logos_lcn_NS_metrics_source_Metric_kind_t,
    pub labels: *const logos_lcn_NS_metrics_source_Label_t,
    pub labels_count: usize,
    pub name: logos_tstr_size_1_128_t,
    pub value: logos_tstr_size_1_64_t,
}
pub type logos_blockchain_Add_placed_key_response_KIND_t = u32;
pub const LOGOS_ARM_blockchain_Add_placed_key_response_CASE_Next_start_ok: logos_blockchain_Add_placed_key_response_KIND_t = 0;
pub const LOGOS_ARM_blockchain_Add_placed_key_response_CASE_Unavailable: logos_blockchain_Add_placed_key_response_KIND_t = 1;
#[repr(C)]
#[derive(Clone, Copy)]
pub union logos_blockchain_Add_placed_key_response_t_value {
    pub arm_Next_start_ok: logos_blockchain_Add_placed_key_response_AR_Next_start_ok_t,
    pub arm_Unavailable: logos_blockchain_Add_placed_key_response_AR_Unavailable_t,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_blockchain_Add_placed_key_response_t {
    pub kind: logos_blockchain_Add_placed_key_response_KIND_t,
    pub value: logos_blockchain_Add_placed_key_response_t_value,
}
pub type logos_blockchain_Balance_response_KIND_t = u32;
pub const LOGOS_ARM_blockchain_Balance_response_CASE_Not_found: logos_blockchain_Balance_response_KIND_t = 0;
pub const LOGOS_ARM_blockchain_Balance_response_CASE_Ok: logos_blockchain_Balance_response_KIND_t = 1;
pub const LOGOS_ARM_blockchain_Balance_response_CASE_Unavailable: logos_blockchain_Balance_response_KIND_t = 2;
#[repr(C)]
#[derive(Clone, Copy)]
pub union logos_blockchain_Balance_response_t_value {
    pub arm_Not_found: logos_blockchain_Balance_response_AR_Not_found_t,
    pub arm_Ok: logos_blockchain_Balance_response_AR_Ok_t,
    pub arm_Unavailable: logos_blockchain_Balance_response_AR_Unavailable_t,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_blockchain_Balance_response_t {
    pub kind: logos_blockchain_Balance_response_KIND_t,
    pub value: logos_blockchain_Balance_response_t_value,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_blockchain_Blend_core_info_t {
    pub current_epoch_peers: *const logos_blockchain_Blend_peer_t,
    pub current_epoch_peers_count: usize,
    pub has_old_epoch_peers: bool,
    pub old_epoch_peers: *const logos_blockchain_Peer_id_t,
    pub old_epoch_peers_count: usize,
}
pub type logos_blockchain_Blend_join_as_core_node_response_KIND_t = u32;
pub const LOGOS_ARM_blockchain_Blend_join_as_core_node_response_CASE_Declared: logos_blockchain_Blend_join_as_core_node_response_KIND_t = 0;
pub const LOGOS_ARM_blockchain_Blend_join_as_core_node_response_CASE_Unavailable: logos_blockchain_Blend_join_as_core_node_response_KIND_t = 1;
#[repr(C)]
#[derive(Clone, Copy)]
pub union logos_blockchain_Blend_join_as_core_node_response_t_value {
    pub arm_Declared: logos_blockchain_Blend_join_as_core_node_response_AR_Declared_t,
    pub arm_Unavailable: logos_blockchain_Blend_join_as_core_node_response_AR_Unavailable_t,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_blockchain_Blend_join_as_core_node_response_t {
    pub kind: logos_blockchain_Blend_join_as_core_node_response_KIND_t,
    pub value: logos_blockchain_Blend_join_as_core_node_response_t_value,
}
pub type logos_blockchain_Blend_requirements_response_KIND_t = u32;
pub const LOGOS_ARM_blockchain_Blend_requirements_response_CASE_Ok: logos_blockchain_Blend_requirements_response_KIND_t = 0;
pub const LOGOS_ARM_blockchain_Blend_requirements_response_CASE_Unavailable: logos_blockchain_Blend_requirements_response_KIND_t = 1;
#[repr(C)]
#[derive(Clone, Copy)]
pub union logos_blockchain_Blend_requirements_response_t_value {
    pub arm_Ok: logos_blockchain_Blend_requirements_response_AR_Ok_t,
    pub arm_Unavailable: logos_blockchain_Blend_requirements_response_AR_Unavailable_t,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_blockchain_Blend_requirements_response_t {
    pub kind: logos_blockchain_Blend_requirements_response_KIND_t,
    pub value: logos_blockchain_Blend_requirements_response_t_value,
}
pub type logos_blockchain_Blend_rewards_response_KIND_t = u32;
pub const LOGOS_ARM_blockchain_Blend_rewards_response_CASE_Ok: logos_blockchain_Blend_rewards_response_KIND_t = 0;
pub const LOGOS_ARM_blockchain_Blend_rewards_response_CASE_Unavailable: logos_blockchain_Blend_rewards_response_KIND_t = 1;
#[repr(C)]
#[derive(Clone, Copy)]
pub union logos_blockchain_Blend_rewards_response_t_value {
    pub arm_Ok: logos_blockchain_Blend_rewards_response_AR_Ok_t,
    pub arm_Unavailable: logos_blockchain_Blend_rewards_response_AR_Unavailable_t,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_blockchain_Blend_rewards_response_t {
    pub kind: logos_blockchain_Blend_rewards_response_KIND_t,
    pub value: logos_blockchain_Blend_rewards_response_t_value,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_blockchain_Blend_status_response_AR_Ok_t {
    pub has_activity: bool,
    pub activity: logos_blockchain_Blend_activity_t,
    pub has_core: bool,
    pub core: logos_blockchain_Blend_core_t,
    pub current_epoch: u32,
    pub has_declaration: bool,
    pub declaration: logos_blockchain_Blend_declaration_t,
    pub declaration_state: logos_blockchain_Declaration_state_t,
    pub status: *const ::std::ffi::c_char,
}
pub type logos_blockchain_Blend_withdraw_response_KIND_t = u32;
pub const LOGOS_ARM_blockchain_Blend_withdraw_response_CASE_Unavailable: logos_blockchain_Blend_withdraw_response_KIND_t = 0;
pub const LOGOS_ARM_blockchain_Blend_withdraw_response_CASE_Withdrawn: logos_blockchain_Blend_withdraw_response_KIND_t = 1;
#[repr(C)]
#[derive(Clone, Copy)]
pub union logos_blockchain_Blend_withdraw_response_t_value {
    pub arm_Unavailable: logos_blockchain_Blend_withdraw_response_AR_Unavailable_t,
    pub arm_Withdrawn: logos_blockchain_Blend_withdraw_response_AR_Withdrawn_t,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_blockchain_Blend_withdraw_response_t {
    pub kind: logos_blockchain_Blend_withdraw_response_KIND_t,
    pub value: logos_blockchain_Blend_withdraw_response_t_value,
}
pub type logos_blockchain_Channel_deposit_response_KIND_t = u32;
pub const LOGOS_ARM_blockchain_Channel_deposit_response_CASE_Submitted: logos_blockchain_Channel_deposit_response_KIND_t = 0;
pub const LOGOS_ARM_blockchain_Channel_deposit_response_CASE_Unavailable: logos_blockchain_Channel_deposit_response_KIND_t = 1;
#[repr(C)]
#[derive(Clone, Copy)]
pub union logos_blockchain_Channel_deposit_response_t_value {
    pub arm_Submitted: logos_blockchain_Channel_deposit_response_AR_Submitted_t,
    pub arm_Unavailable: logos_blockchain_Channel_deposit_response_AR_Unavailable_t,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_blockchain_Channel_deposit_response_t {
    pub kind: logos_blockchain_Channel_deposit_response_KIND_t,
    pub value: logos_blockchain_Channel_deposit_response_t_value,
}
pub type logos_blockchain_Channel_deposit_with_notes_response_KIND_t = u32;
pub const LOGOS_ARM_blockchain_Channel_deposit_with_notes_response_CASE_Submitted: logos_blockchain_Channel_deposit_with_notes_response_KIND_t = 0;
pub const LOGOS_ARM_blockchain_Channel_deposit_with_notes_response_CASE_Unavailable: logos_blockchain_Channel_deposit_with_notes_response_KIND_t = 1;
#[repr(C)]
#[derive(Clone, Copy)]
pub union logos_blockchain_Channel_deposit_with_notes_response_t_value {
    pub arm_Submitted: logos_blockchain_Channel_deposit_with_notes_response_AR_Submitted_t,
    pub arm_Unavailable: logos_blockchain_Channel_deposit_with_notes_response_AR_Unavailable_t,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_blockchain_Channel_deposit_with_notes_response_t {
    pub kind: logos_blockchain_Channel_deposit_with_notes_response_KIND_t,
    pub value: logos_blockchain_Channel_deposit_with_notes_response_t_value,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_blockchain_Channel_multi_sig_proof_t {
    pub kind: *const ::std::ffi::c_char,
    pub signatures: *const logos_blockchain_Channel_signature_t,
    pub signatures_count: usize,
}
pub type logos_blockchain_Channel_state_response_KIND_t = u32;
pub const LOGOS_ARM_blockchain_Channel_state_response_CASE_Not_found: logos_blockchain_Channel_state_response_KIND_t = 0;
pub const LOGOS_ARM_blockchain_Channel_state_response_CASE_Ok: logos_blockchain_Channel_state_response_KIND_t = 1;
pub const LOGOS_ARM_blockchain_Channel_state_response_CASE_Unavailable: logos_blockchain_Channel_state_response_KIND_t = 2;
#[repr(C)]
#[derive(Clone, Copy)]
pub union logos_blockchain_Channel_state_response_t_value {
    pub arm_Not_found: logos_blockchain_Channel_state_response_AR_Not_found_t,
    pub arm_Ok: logos_blockchain_Channel_state_response_AR_Ok_t,
    pub arm_Unavailable: logos_blockchain_Channel_state_response_AR_Unavailable_t,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_blockchain_Channel_state_response_t {
    pub kind: logos_blockchain_Channel_state_response_KIND_t,
    pub value: logos_blockchain_Channel_state_response_t_value,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_blockchain_Channel_transfer_op_t {
    pub channel_id: logos_blockchain_Hash_t,
    pub inputs: *const logos_blockchain_Note_id_t,
    pub inputs_count: usize,
    pub kind: *const ::std::ffi::c_char,
    pub outputs: *const logos_blockchain_Note_t,
    pub outputs_count: usize,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_blockchain_Claimable_vouchers_response_AR_Ok_t {
    pub reward_amount: u64,
    pub status: *const ::std::ffi::c_char,
    pub tip: logos_blockchain_Header_id_t,
    pub total_claimable: u64,
    pub vouchers: *const logos_blockchain_Claimable_voucher_t,
    pub vouchers_count: usize,
}
pub type logos_blockchain_Cryptarchia_info_response_KIND_t = u32;
pub const LOGOS_ARM_blockchain_Cryptarchia_info_response_CASE_Ok: logos_blockchain_Cryptarchia_info_response_KIND_t = 0;
pub const LOGOS_ARM_blockchain_Cryptarchia_info_response_CASE_Unavailable: logos_blockchain_Cryptarchia_info_response_KIND_t = 1;
#[repr(C)]
#[derive(Clone, Copy)]
pub union logos_blockchain_Cryptarchia_info_response_t_value {
    pub arm_Ok: logos_blockchain_Cryptarchia_info_response_AR_Ok_t,
    pub arm_Unavailable: logos_blockchain_Cryptarchia_info_response_AR_Unavailable_t,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_blockchain_Cryptarchia_info_response_t {
    pub kind: logos_blockchain_Cryptarchia_info_response_KIND_t,
    pub value: logos_blockchain_Cryptarchia_info_response_t_value,
}
pub type logos_blockchain_Deployment_info_response_KIND_t = u32;
pub const LOGOS_ARM_blockchain_Deployment_info_response_CASE_Ok: logos_blockchain_Deployment_info_response_KIND_t = 0;
pub const LOGOS_ARM_blockchain_Deployment_info_response_CASE_Unavailable: logos_blockchain_Deployment_info_response_KIND_t = 1;
#[repr(C)]
#[derive(Clone, Copy)]
pub union logos_blockchain_Deployment_info_response_t_value {
    pub arm_Ok: logos_blockchain_Deployment_info_response_AR_Ok_t,
    pub arm_Unavailable: logos_blockchain_Deployment_info_response_AR_Unavailable_t,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_blockchain_Deployment_info_response_t {
    pub kind: logos_blockchain_Deployment_info_response_KIND_t,
    pub value: logos_blockchain_Deployment_info_response_t_value,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_blockchain_Deposit_t {
    pub amount: u64,
    pub channel_id: logos_blockchain_Hash_t,
    pub kind: *const ::std::ffi::c_char,
    pub metadata: *const u8,
    pub metadata_len: usize,
    pub notes: *const logos_blockchain_Deposit_note_t,
    pub notes_count: usize,
    pub op_id: logos_blockchain_Hash_t,
    pub tx_hash: logos_blockchain_Hash_t,
}
pub type logos_blockchain_Fork_digest_response_KIND_t = u32;
pub const LOGOS_ARM_blockchain_Fork_digest_response_CASE_Ok: logos_blockchain_Fork_digest_response_KIND_t = 0;
pub const LOGOS_ARM_blockchain_Fork_digest_response_CASE_Unavailable: logos_blockchain_Fork_digest_response_KIND_t = 1;
#[repr(C)]
#[derive(Clone, Copy)]
pub union logos_blockchain_Fork_digest_response_t_value {
    pub arm_Ok: logos_blockchain_Fork_digest_response_AR_Ok_t,
    pub arm_Unavailable: logos_blockchain_Fork_digest_response_AR_Unavailable_t,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_blockchain_Fork_digest_response_t {
    pub kind: logos_blockchain_Fork_digest_response_KIND_t,
    pub value: logos_blockchain_Fork_digest_response_t_value,
}
pub type logos_blockchain_Generate_key_response_KIND_t = u32;
pub const LOGOS_ARM_blockchain_Generate_key_response_CASE_Next_start_ok: logos_blockchain_Generate_key_response_KIND_t = 0;
pub const LOGOS_ARM_blockchain_Generate_key_response_CASE_Unavailable: logos_blockchain_Generate_key_response_KIND_t = 1;
#[repr(C)]
#[derive(Clone, Copy)]
pub union logos_blockchain_Generate_key_response_t_value {
    pub arm_Next_start_ok: logos_blockchain_Generate_key_response_AR_Next_start_ok_t,
    pub arm_Unavailable: logos_blockchain_Generate_key_response_AR_Unavailable_t,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_blockchain_Generate_key_response_t {
    pub kind: logos_blockchain_Generate_key_response_KIND_t,
    pub value: logos_blockchain_Generate_key_response_t_value,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_blockchain_Header_t {
    pub body_root: logos_blockchain_Hash_t,
    pub leader_proof: logos_blockchain_Leader_proof_t,
    pub parent: logos_blockchain_Header_id_t,
    pub slot: u64,
}
pub type logos_blockchain_Known_addresses_response_KIND_t = u32;
pub const LOGOS_ARM_blockchain_Known_addresses_response_CASE_Ok: logos_blockchain_Known_addresses_response_KIND_t = 0;
pub const LOGOS_ARM_blockchain_Known_addresses_response_CASE_Unavailable: logos_blockchain_Known_addresses_response_KIND_t = 1;
#[repr(C)]
#[derive(Clone, Copy)]
pub union logos_blockchain_Known_addresses_response_t_value {
    pub arm_Ok: logos_blockchain_Known_addresses_response_AR_Ok_t,
    pub arm_Unavailable: logos_blockchain_Known_addresses_response_AR_Unavailable_t,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_blockchain_Known_addresses_response_t {
    pub kind: logos_blockchain_Known_addresses_response_KIND_t,
    pub value: logos_blockchain_Known_addresses_response_t_value,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_blockchain_Leader_aged_notes_response_AR_Ok_t {
    pub notes: *const logos_blockchain_Leader_aged_note_t,
    pub notes_count: usize,
    pub status: *const ::std::ffi::c_char,
    pub tip: logos_blockchain_Header_id_t,
    pub total_value: u64,
}
pub type logos_blockchain_Leader_claim_response_KIND_t = u32;
pub const LOGOS_ARM_blockchain_Leader_claim_response_CASE_Submitted: logos_blockchain_Leader_claim_response_KIND_t = 0;
pub const LOGOS_ARM_blockchain_Leader_claim_response_CASE_Unavailable: logos_blockchain_Leader_claim_response_KIND_t = 1;
#[repr(C)]
#[derive(Clone, Copy)]
pub union logos_blockchain_Leader_claim_response_t_value {
    pub arm_Submitted: logos_blockchain_Leader_claim_response_AR_Submitted_t,
    pub arm_Unavailable: logos_blockchain_Leader_claim_response_AR_Unavailable_t,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_blockchain_Leader_claim_response_t {
    pub kind: logos_blockchain_Leader_claim_response_KIND_t,
    pub value: logos_blockchain_Leader_claim_response_t_value,
}
pub type logos_blockchain_Network_info_response_KIND_t = u32;
pub const LOGOS_ARM_blockchain_Network_info_response_CASE_Ok: logos_blockchain_Network_info_response_KIND_t = 0;
pub const LOGOS_ARM_blockchain_Network_info_response_CASE_Unavailable: logos_blockchain_Network_info_response_KIND_t = 1;
#[repr(C)]
#[derive(Clone, Copy)]
pub union logos_blockchain_Network_info_response_t_value {
    pub arm_Ok: logos_blockchain_Network_info_response_AR_Ok_t,
    pub arm_Unavailable: logos_blockchain_Network_info_response_AR_Unavailable_t,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_blockchain_Network_info_response_t {
    pub kind: logos_blockchain_Network_info_response_KIND_t,
    pub value: logos_blockchain_Network_info_response_t_value,
}
pub type logos_blockchain_Node_info_response_KIND_t = u32;
pub const LOGOS_ARM_blockchain_Node_info_response_CASE_Ok: logos_blockchain_Node_info_response_KIND_t = 0;
pub const LOGOS_ARM_blockchain_Node_info_response_CASE_Unavailable: logos_blockchain_Node_info_response_KIND_t = 1;
#[repr(C)]
#[derive(Clone, Copy)]
pub union logos_blockchain_Node_info_response_t_value {
    pub arm_Ok: logos_blockchain_Node_info_response_AR_Ok_t,
    pub arm_Unavailable: logos_blockchain_Node_info_response_AR_Unavailable_t,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_blockchain_Node_info_response_t {
    pub kind: logos_blockchain_Node_info_response_KIND_t,
    pub value: logos_blockchain_Node_info_response_t_value,
}
pub type logos_blockchain_Open_metrics_response_KIND_t = u32;
pub const LOGOS_ARM_blockchain_Open_metrics_response_CASE_Ok: logos_blockchain_Open_metrics_response_KIND_t = 0;
pub const LOGOS_ARM_blockchain_Open_metrics_response_CASE_Unavailable: logos_blockchain_Open_metrics_response_KIND_t = 1;
#[repr(C)]
#[derive(Clone, Copy)]
pub union logos_blockchain_Open_metrics_response_t_value {
    pub arm_Ok: logos_blockchain_Open_metrics_response_AR_Ok_t,
    pub arm_Unavailable: logos_blockchain_Open_metrics_response_AR_Unavailable_t,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_blockchain_Open_metrics_response_t {
    pub kind: logos_blockchain_Open_metrics_response_KIND_t,
    pub value: logos_blockchain_Open_metrics_response_t_value,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_blockchain_Participation_data_response_AR_Ok_t {
    pub has_blend: bool,
    pub blend: logos_blockchain_Blend_participation_t,
    pub leader_funding_key: logos_blockchain_Key_t,
    pub sdp_funding_key: logos_blockchain_Key_t,
    pub stake_key: logos_blockchain_Key_t,
    pub status: *const ::std::ffi::c_char,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_blockchain_Pow_auto_claim_t {
    pub armed: bool,
    pub targets: *const logos_blockchain_Pow_claim_target_t,
    pub targets_count: usize,
    pub tick: u64,
    pub tick_unit: logos_blockchain_Tick_unit_t,
}
pub type logos_blockchain_Pow_claim_response_KIND_t = u32;
pub const LOGOS_ARM_blockchain_Pow_claim_response_CASE_Submitted: logos_blockchain_Pow_claim_response_KIND_t = 0;
pub const LOGOS_ARM_blockchain_Pow_claim_response_CASE_Unavailable: logos_blockchain_Pow_claim_response_KIND_t = 1;
#[repr(C)]
#[derive(Clone, Copy)]
pub union logos_blockchain_Pow_claim_response_t_value {
    pub arm_Submitted: logos_blockchain_Pow_claim_response_AR_Submitted_t,
    pub arm_Unavailable: logos_blockchain_Pow_claim_response_AR_Unavailable_t,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_blockchain_Pow_claim_response_t {
    pub kind: logos_blockchain_Pow_claim_response_KIND_t,
    pub value: logos_blockchain_Pow_claim_response_t_value,
}
pub type logos_blockchain_Pow_claimable_rewards_response_KIND_t = u32;
pub const LOGOS_ARM_blockchain_Pow_claimable_rewards_response_CASE_Ok: logos_blockchain_Pow_claimable_rewards_response_KIND_t = 0;
pub const LOGOS_ARM_blockchain_Pow_claimable_rewards_response_CASE_Unavailable: logos_blockchain_Pow_claimable_rewards_response_KIND_t = 1;
#[repr(C)]
#[derive(Clone, Copy)]
pub union logos_blockchain_Pow_claimable_rewards_response_t_value {
    pub arm_Ok: logos_blockchain_Pow_claimable_rewards_response_AR_Ok_t,
    pub arm_Unavailable: logos_blockchain_Pow_claimable_rewards_response_AR_Unavailable_t,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_blockchain_Pow_claimable_rewards_response_t {
    pub kind: logos_blockchain_Pow_claimable_rewards_response_KIND_t,
    pub value: logos_blockchain_Pow_claimable_rewards_response_t_value,
}
pub type logos_blockchain_Pow_start_mining_response_KIND_t = u32;
pub const LOGOS_ARM_blockchain_Pow_start_mining_response_CASE_Ok: logos_blockchain_Pow_start_mining_response_KIND_t = 0;
pub const LOGOS_ARM_blockchain_Pow_start_mining_response_CASE_Unavailable: logos_blockchain_Pow_start_mining_response_KIND_t = 1;
#[repr(C)]
#[derive(Clone, Copy)]
pub union logos_blockchain_Pow_start_mining_response_t_value {
    pub arm_Ok: logos_blockchain_Pow_start_mining_response_AR_Ok_t,
    pub arm_Unavailable: logos_blockchain_Pow_start_mining_response_AR_Unavailable_t,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_blockchain_Pow_start_mining_response_t {
    pub kind: logos_blockchain_Pow_start_mining_response_KIND_t,
    pub value: logos_blockchain_Pow_start_mining_response_t_value,
}
pub type logos_blockchain_Pow_stop_mining_response_KIND_t = u32;
pub const LOGOS_ARM_blockchain_Pow_stop_mining_response_CASE_Ok: logos_blockchain_Pow_stop_mining_response_KIND_t = 0;
pub const LOGOS_ARM_blockchain_Pow_stop_mining_response_CASE_Unavailable: logos_blockchain_Pow_stop_mining_response_KIND_t = 1;
#[repr(C)]
#[derive(Clone, Copy)]
pub union logos_blockchain_Pow_stop_mining_response_t_value {
    pub arm_Ok: logos_blockchain_Pow_stop_mining_response_AR_Ok_t,
    pub arm_Unavailable: logos_blockchain_Pow_stop_mining_response_AR_Unavailable_t,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_blockchain_Pow_stop_mining_response_t {
    pub kind: logos_blockchain_Pow_stop_mining_response_KIND_t,
    pub value: logos_blockchain_Pow_stop_mining_response_t_value,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_blockchain_Sdp_active_op_t {
    pub activity: logos_blockchain_Blend_activity_proof_t,
    pub declaration_id: logos_blockchain_Hash_t,
    pub kind: *const ::std::ffi::c_char,
    pub nonce: u64,
}
pub type logos_blockchain_Spend_status_response_KIND_t = u32;
pub const LOGOS_ARM_blockchain_Spend_status_response_CASE_Declared: logos_blockchain_Spend_status_response_KIND_t = 0;
pub const LOGOS_ARM_blockchain_Spend_status_response_CASE_Failed: logos_blockchain_Spend_status_response_KIND_t = 1;
pub const LOGOS_ARM_blockchain_Spend_status_response_CASE_Included: logos_blockchain_Spend_status_response_KIND_t = 2;
pub const LOGOS_ARM_blockchain_Spend_status_response_CASE_Interrupted: logos_blockchain_Spend_status_response_KIND_t = 3;
pub const LOGOS_ARM_blockchain_Spend_status_response_CASE_Running: logos_blockchain_Spend_status_response_KIND_t = 4;
pub const LOGOS_ARM_blockchain_Spend_status_response_CASE_Submitted: logos_blockchain_Spend_status_response_KIND_t = 5;
pub const LOGOS_ARM_blockchain_Spend_status_response_CASE_Unavailable: logos_blockchain_Spend_status_response_KIND_t = 6;
pub const LOGOS_ARM_blockchain_Spend_status_response_CASE_Unknown: logos_blockchain_Spend_status_response_KIND_t = 7;
pub const LOGOS_ARM_blockchain_Spend_status_response_CASE_Withdrawn: logos_blockchain_Spend_status_response_KIND_t = 8;
#[repr(C)]
#[derive(Clone, Copy)]
pub union logos_blockchain_Spend_status_response_t_value {
    pub arm_Declared: logos_blockchain_Spend_status_response_AR_Declared_t,
    pub arm_Failed: logos_blockchain_Spend_status_response_AR_Failed_t,
    pub arm_Included: logos_blockchain_Spend_status_response_AR_Included_t,
    pub arm_Interrupted: logos_blockchain_Spend_status_response_AR_Interrupted_t,
    pub arm_Running: logos_blockchain_Spend_status_response_AR_Running_t,
    pub arm_Submitted: logos_blockchain_Spend_status_response_AR_Submitted_t,
    pub arm_Unavailable: logos_blockchain_Spend_status_response_AR_Unavailable_t,
    pub arm_Unknown: logos_blockchain_Spend_status_response_AR_Unknown_t,
    pub arm_Withdrawn: logos_blockchain_Spend_status_response_AR_Withdrawn_t,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_blockchain_Spend_status_response_t {
    pub kind: logos_blockchain_Spend_status_response_KIND_t,
    pub value: logos_blockchain_Spend_status_response_t_value,
}
pub type logos_blockchain_Submit_signed_transaction_response_KIND_t = u32;
pub const LOGOS_ARM_blockchain_Submit_signed_transaction_response_CASE_Submitted: logos_blockchain_Submit_signed_transaction_response_KIND_t = 0;
pub const LOGOS_ARM_blockchain_Submit_signed_transaction_response_CASE_Unavailable: logos_blockchain_Submit_signed_transaction_response_KIND_t = 1;
#[repr(C)]
#[derive(Clone, Copy)]
pub union logos_blockchain_Submit_signed_transaction_response_t_value {
    pub arm_Submitted: logos_blockchain_Submit_signed_transaction_response_AR_Submitted_t,
    pub arm_Unavailable: logos_blockchain_Submit_signed_transaction_response_AR_Unavailable_t,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_blockchain_Submit_signed_transaction_response_t {
    pub kind: logos_blockchain_Submit_signed_transaction_response_KIND_t,
    pub value: logos_blockchain_Submit_signed_transaction_response_t_value,
}
pub type logos_blockchain_Time_info_response_KIND_t = u32;
pub const LOGOS_ARM_blockchain_Time_info_response_CASE_Ok: logos_blockchain_Time_info_response_KIND_t = 0;
pub const LOGOS_ARM_blockchain_Time_info_response_CASE_Unavailable: logos_blockchain_Time_info_response_KIND_t = 1;
#[repr(C)]
#[derive(Clone, Copy)]
pub union logos_blockchain_Time_info_response_t_value {
    pub arm_Ok: logos_blockchain_Time_info_response_AR_Ok_t,
    pub arm_Unavailable: logos_blockchain_Time_info_response_AR_Unavailable_t,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_blockchain_Time_info_response_t {
    pub kind: logos_blockchain_Time_info_response_KIND_t,
    pub value: logos_blockchain_Time_info_response_t_value,
}
pub type logos_blockchain_Transfer_funds_response_KIND_t = u32;
pub const LOGOS_ARM_blockchain_Transfer_funds_response_CASE_Submitted: logos_blockchain_Transfer_funds_response_KIND_t = 0;
pub const LOGOS_ARM_blockchain_Transfer_funds_response_CASE_Unavailable: logos_blockchain_Transfer_funds_response_KIND_t = 1;
#[repr(C)]
#[derive(Clone, Copy)]
pub union logos_blockchain_Transfer_funds_response_t_value {
    pub arm_Submitted: logos_blockchain_Transfer_funds_response_AR_Submitted_t,
    pub arm_Unavailable: logos_blockchain_Transfer_funds_response_AR_Unavailable_t,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_blockchain_Transfer_funds_response_t {
    pub kind: logos_blockchain_Transfer_funds_response_KIND_t,
    pub value: logos_blockchain_Transfer_funds_response_t_value,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_blockchain_Transfer_op_t {
    pub inputs: *const logos_blockchain_Note_id_t,
    pub inputs_count: usize,
    pub kind: *const ::std::ffi::c_char,
    pub outputs: *const logos_blockchain_Note_t,
    pub outputs_count: usize,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_blockchain_Utxo_t {
    pub note: logos_blockchain_Note_t,
    pub op_id: logos_blockchain_Hash_t,
    pub output_index: u64,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_blockchain_Wallet_notes_response_AR_Ok_t {
    pub notes: *const logos_blockchain_Wallet_note_t,
    pub notes_count: usize,
    pub status: *const ::std::ffi::c_char,
    pub tip: logos_blockchain_Header_id_t,
}
pub type logos_blockchain_public_read_Channel_view_response_KIND_t = u32;
pub const LOGOS_ARM_blockchain_public_read_Channel_view_response_CASE_Not_found: logos_blockchain_public_read_Channel_view_response_KIND_t = 0;
pub const LOGOS_ARM_blockchain_public_read_Channel_view_response_CASE_Ok: logos_blockchain_public_read_Channel_view_response_KIND_t = 1;
pub const LOGOS_ARM_blockchain_public_read_Channel_view_response_CASE_Unavailable: logos_blockchain_public_read_Channel_view_response_KIND_t = 2;
#[repr(C)]
#[derive(Clone, Copy)]
pub union logos_blockchain_public_read_Channel_view_response_t_value {
    pub arm_Not_found: logos_blockchain_public_read_Channel_view_response_AR_Not_found_t,
    pub arm_Ok: logos_blockchain_public_read_Channel_view_response_AR_Ok_t,
    pub arm_Unavailable: logos_blockchain_public_read_Channel_view_response_AR_Unavailable_t,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_blockchain_public_read_Channel_view_response_t {
    pub kind: logos_blockchain_public_read_Channel_view_response_KIND_t,
    pub value: logos_blockchain_public_read_Channel_view_response_t_value,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_blockchain_public_read_Operation_effects_t {
    pub has_channel_id: bool,
    pub channel_id: logos_blockchain_public_read_Hash_t,
    pub freed: *const logos_blockchain_public_read_Note_id_t,
    pub freed_count: usize,
    pub kind: logos_blockchain_public_read_Kind_t,
    pub locked: *const logos_blockchain_public_read_Note_id_t,
    pub locked_count: usize,
    pub made: *const logos_blockchain_public_read_Made_note_t,
    pub made_count: usize,
    pub has_op_id: bool,
    pub op_id: logos_blockchain_public_read_Hash_t,
    pub spent: *const logos_blockchain_public_read_Note_id_t,
    pub spent_count: usize,
}
pub type logos_blockchain_public_read_Raw_transaction_response_KIND_t = u32;
pub const LOGOS_ARM_blockchain_public_read_Raw_transaction_response_CASE_Not_found: logos_blockchain_public_read_Raw_transaction_response_KIND_t = 0;
pub const LOGOS_ARM_blockchain_public_read_Raw_transaction_response_CASE_Ok: logos_blockchain_public_read_Raw_transaction_response_KIND_t = 1;
pub const LOGOS_ARM_blockchain_public_read_Raw_transaction_response_CASE_Unavailable: logos_blockchain_public_read_Raw_transaction_response_KIND_t = 2;
#[repr(C)]
#[derive(Clone, Copy)]
pub union logos_blockchain_public_read_Raw_transaction_response_t_value {
    pub arm_Not_found: logos_blockchain_public_read_Raw_transaction_response_AR_Not_found_t,
    pub arm_Ok: logos_blockchain_public_read_Raw_transaction_response_AR_Ok_t,
    pub arm_Unavailable: logos_blockchain_public_read_Raw_transaction_response_AR_Unavailable_t,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_blockchain_public_read_Raw_transaction_response_t {
    pub kind: logos_blockchain_public_read_Raw_transaction_response_KIND_t,
    pub value: logos_blockchain_public_read_Raw_transaction_response_t_value,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_blockchain_public_read_Transaction_terms_response_AR_Ok_t {
    pub chain_id: logos_tstr_size_1_256_t,
    pub execution_gas_price: u64,
    pub has_fork_digest: bool,
    pub fork_digest: [u8; 32],
    pub lib: logos_blockchain_public_read_Hash_t,
    pub lib_slot: u64,
    pub max_operation_data: u64,
    pub mode: logos_blockchain_public_read_Transaction_terms_response_AR_Ok_Mode_t,
    pub operation_gas: *const logos_blockchain_public_read_Operation_gas_t,
    pub operation_gas_count: usize,
    pub status: *const ::std::ffi::c_char,
    pub storage_gas_price: u64,
    pub tip: logos_blockchain_public_read_Hash_t,
    pub tip_slot: u64,
}
pub type logos_blockchain_public_send_Send_terms_response_KIND_t = u32;
pub const LOGOS_ARM_blockchain_public_send_Send_terms_response_CASE_Ok: logos_blockchain_public_send_Send_terms_response_KIND_t = 0;
pub const LOGOS_ARM_blockchain_public_send_Send_terms_response_CASE_Unavailable: logos_blockchain_public_send_Send_terms_response_KIND_t = 1;
#[repr(C)]
#[derive(Clone, Copy)]
pub union logos_blockchain_public_send_Send_terms_response_t_value {
    pub arm_Ok: logos_blockchain_public_send_Send_terms_response_AR_Ok_t,
    pub arm_Unavailable: logos_blockchain_public_send_Send_terms_response_AR_Unavailable_t,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_blockchain_public_send_Send_terms_response_t {
    pub kind: logos_blockchain_public_send_Send_terms_response_KIND_t,
    pub value: logos_blockchain_public_send_Send_terms_response_t_value,
}
pub type logos_blockchain_public_send_Send_transaction_response_KIND_t = u32;
pub const LOGOS_ARM_blockchain_public_send_Send_transaction_response_CASE_Refused: logos_blockchain_public_send_Send_transaction_response_KIND_t = 0;
pub const LOGOS_ARM_blockchain_public_send_Send_transaction_response_CASE_Submitted: logos_blockchain_public_send_Send_transaction_response_KIND_t = 1;
pub const LOGOS_ARM_blockchain_public_send_Send_transaction_response_CASE_Unavailable: logos_blockchain_public_send_Send_transaction_response_KIND_t = 2;
#[repr(C)]
#[derive(Clone, Copy)]
pub union logos_blockchain_public_send_Send_transaction_response_t_value {
    pub arm_Refused: logos_blockchain_public_send_Send_transaction_response_AR_Refused_t,
    pub arm_Submitted: logos_blockchain_public_send_Send_transaction_response_AR_Submitted_t,
    pub arm_Unavailable: logos_blockchain_public_send_Send_transaction_response_AR_Unavailable_t,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_blockchain_public_send_Send_transaction_response_t {
    pub kind: logos_blockchain_public_send_Send_transaction_response_KIND_t,
    pub value: logos_blockchain_public_send_Send_transaction_response_t_value,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_lcn_NS_metrics_source_Collect_metrics_response_AR_Map_failure_t {
    pub failure: logos_lcn_NS_metrics_source_Failure_t,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_lcn_NS_metrics_source_Collect_metrics_response_AR_Map_metrics_t {
    pub metrics: *const logos_lcn_NS_metrics_source_Metric_t,
    pub metrics_count: usize,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_lcn_NS_metrics_source_Collect_open_metrics_text_response_AR_Map_failure_t {
    pub failure: logos_lcn_NS_metrics_source_Failure_t,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_blockchain_Blend_info_response_AR_Ok_t {
    pub has_core: bool,
    pub core: logos_blockchain_Blend_core_info_t,
    pub node_id: logos_blockchain_Peer_id_t,
    pub status: *const ::std::ffi::c_char,
}
pub type logos_blockchain_Blend_status_response_KIND_t = u32;
pub const LOGOS_ARM_blockchain_Blend_status_response_CASE_Ok: logos_blockchain_Blend_status_response_KIND_t = 0;
pub const LOGOS_ARM_blockchain_Blend_status_response_CASE_Unavailable: logos_blockchain_Blend_status_response_KIND_t = 1;
#[repr(C)]
#[derive(Clone, Copy)]
pub union logos_blockchain_Blend_status_response_t_value {
    pub arm_Ok: logos_blockchain_Blend_status_response_AR_Ok_t,
    pub arm_Unavailable: logos_blockchain_Blend_status_response_AR_Unavailable_t,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_blockchain_Blend_status_response_t {
    pub kind: logos_blockchain_Blend_status_response_KIND_t,
    pub value: logos_blockchain_Blend_status_response_t_value,
}
pub type logos_blockchain_Claimable_vouchers_response_KIND_t = u32;
pub const LOGOS_ARM_blockchain_Claimable_vouchers_response_CASE_Ok: logos_blockchain_Claimable_vouchers_response_KIND_t = 0;
pub const LOGOS_ARM_blockchain_Claimable_vouchers_response_CASE_Unavailable: logos_blockchain_Claimable_vouchers_response_KIND_t = 1;
#[repr(C)]
#[derive(Clone, Copy)]
pub union logos_blockchain_Claimable_vouchers_response_t_value {
    pub arm_Ok: logos_blockchain_Claimable_vouchers_response_AR_Ok_t,
    pub arm_Unavailable: logos_blockchain_Claimable_vouchers_response_AR_Unavailable_t,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_blockchain_Claimable_vouchers_response_t {
    pub kind: logos_blockchain_Claimable_vouchers_response_KIND_t,
    pub value: logos_blockchain_Claimable_vouchers_response_t_value,
}
pub type logos_blockchain_Leader_aged_notes_response_KIND_t = u32;
pub const LOGOS_ARM_blockchain_Leader_aged_notes_response_CASE_Ok: logos_blockchain_Leader_aged_notes_response_KIND_t = 0;
pub const LOGOS_ARM_blockchain_Leader_aged_notes_response_CASE_Unavailable: logos_blockchain_Leader_aged_notes_response_KIND_t = 1;
#[repr(C)]
#[derive(Clone, Copy)]
pub union logos_blockchain_Leader_aged_notes_response_t_value {
    pub arm_Ok: logos_blockchain_Leader_aged_notes_response_AR_Ok_t,
    pub arm_Unavailable: logos_blockchain_Leader_aged_notes_response_AR_Unavailable_t,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_blockchain_Leader_aged_notes_response_t {
    pub kind: logos_blockchain_Leader_aged_notes_response_KIND_t,
    pub value: logos_blockchain_Leader_aged_notes_response_t_value,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_blockchain_Leader_reward_claimed_t {
    pub kind: *const ::std::ffi::c_char,
    pub op_id: logos_blockchain_Hash_t,
    pub tx_hash: logos_blockchain_Hash_t,
    pub utxo: logos_blockchain_Utxo_t,
    pub voucher_nullifier: logos_blockchain_Hash_t,
}
pub type logos_blockchain_Op_KIND_t = u32;
pub const LOGOS_ARM_blockchain_Op_CASE_blockchain_Channel_config_op: logos_blockchain_Op_KIND_t = 0;
pub const LOGOS_ARM_blockchain_Op_CASE_blockchain_Channel_deposit_op: logos_blockchain_Op_KIND_t = 1;
pub const LOGOS_ARM_blockchain_Op_CASE_blockchain_Channel_inscribe_op: logos_blockchain_Op_KIND_t = 2;
pub const LOGOS_ARM_blockchain_Op_CASE_blockchain_Channel_transfer_op: logos_blockchain_Op_KIND_t = 3;
pub const LOGOS_ARM_blockchain_Op_CASE_blockchain_Channel_withdraw_op: logos_blockchain_Op_KIND_t = 4;
pub const LOGOS_ARM_blockchain_Op_CASE_blockchain_Leader_claim_op: logos_blockchain_Op_KIND_t = 5;
pub const LOGOS_ARM_blockchain_Op_CASE_blockchain_Pow_claim_op: logos_blockchain_Op_KIND_t = 6;
pub const LOGOS_ARM_blockchain_Op_CASE_blockchain_Sdp_active_op: logos_blockchain_Op_KIND_t = 7;
pub const LOGOS_ARM_blockchain_Op_CASE_blockchain_Sdp_declare_op: logos_blockchain_Op_KIND_t = 8;
pub const LOGOS_ARM_blockchain_Op_CASE_blockchain_Sdp_withdraw_op: logos_blockchain_Op_KIND_t = 9;
pub const LOGOS_ARM_blockchain_Op_CASE_blockchain_Transfer_op: logos_blockchain_Op_KIND_t = 10;
#[repr(C)]
#[derive(Clone, Copy)]
pub union logos_blockchain_Op_t_value {
    pub arm_blockchain_Channel_config_op: logos_blockchain_Channel_config_op_t,
    pub arm_blockchain_Channel_deposit_op: logos_blockchain_Channel_deposit_op_t,
    pub arm_blockchain_Channel_inscribe_op: logos_blockchain_Channel_inscribe_op_t,
    pub arm_blockchain_Channel_transfer_op: logos_blockchain_Channel_transfer_op_t,
    pub arm_blockchain_Channel_withdraw_op: logos_blockchain_Channel_withdraw_op_t,
    pub arm_blockchain_Leader_claim_op: logos_blockchain_Leader_claim_op_t,
    pub arm_blockchain_Pow_claim_op: logos_blockchain_Pow_claim_op_t,
    pub arm_blockchain_Sdp_active_op: logos_blockchain_Sdp_active_op_t,
    pub arm_blockchain_Sdp_declare_op: logos_blockchain_Sdp_declare_op_t,
    pub arm_blockchain_Sdp_withdraw_op: logos_blockchain_Sdp_withdraw_op_t,
    pub arm_blockchain_Transfer_op: logos_blockchain_Transfer_op_t,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_blockchain_Op_t {
    pub kind: logos_blockchain_Op_KIND_t,
    pub value: logos_blockchain_Op_t_value,
}
pub type logos_blockchain_Op_proof_KIND_t = u32;
pub const LOGOS_ARM_blockchain_Op_proof_CASE_blockchain_Channel_multi_sig_proof: logos_blockchain_Op_proof_KIND_t = 0;
pub const LOGOS_ARM_blockchain_Op_proof_CASE_blockchain_Ed25519_proof: logos_blockchain_Op_proof_KIND_t = 1;
pub const LOGOS_ARM_blockchain_Op_proof_CASE_blockchain_Leader_claim_proof: logos_blockchain_Op_proof_KIND_t = 2;
pub const LOGOS_ARM_blockchain_Op_proof_CASE_blockchain_No_proof: logos_blockchain_Op_proof_KIND_t = 3;
pub const LOGOS_ARM_blockchain_Op_proof_CASE_blockchain_Zk_and_ed25519_proof: logos_blockchain_Op_proof_KIND_t = 4;
pub const LOGOS_ARM_blockchain_Op_proof_CASE_blockchain_Zk_proof: logos_blockchain_Op_proof_KIND_t = 5;
#[repr(C)]
#[derive(Clone, Copy)]
pub union logos_blockchain_Op_proof_t_value {
    pub arm_blockchain_Channel_multi_sig_proof: logos_blockchain_Channel_multi_sig_proof_t,
    pub arm_blockchain_Ed25519_proof: logos_blockchain_Ed25519_proof_t,
    pub arm_blockchain_Leader_claim_proof: logos_blockchain_Leader_claim_proof_t,
    pub arm_blockchain_No_proof: logos_blockchain_No_proof_t,
    pub arm_blockchain_Zk_and_ed25519_proof: logos_blockchain_Zk_and_ed25519_proof_t,
    pub arm_blockchain_Zk_proof: logos_blockchain_Zk_proof_t,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_blockchain_Op_proof_t {
    pub kind: logos_blockchain_Op_proof_KIND_t,
    pub value: logos_blockchain_Op_proof_t_value,
}
pub type logos_blockchain_Participation_data_response_KIND_t = u32;
pub const LOGOS_ARM_blockchain_Participation_data_response_CASE_Ok: logos_blockchain_Participation_data_response_KIND_t = 0;
pub const LOGOS_ARM_blockchain_Participation_data_response_CASE_Unavailable: logos_blockchain_Participation_data_response_KIND_t = 1;
#[repr(C)]
#[derive(Clone, Copy)]
pub union logos_blockchain_Participation_data_response_t_value {
    pub arm_Ok: logos_blockchain_Participation_data_response_AR_Ok_t,
    pub arm_Unavailable: logos_blockchain_Participation_data_response_AR_Unavailable_t,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_blockchain_Participation_data_response_t {
    pub kind: logos_blockchain_Participation_data_response_KIND_t,
    pub value: logos_blockchain_Participation_data_response_t_value,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_blockchain_Pow_reward_claimed_t {
    pub kind: *const ::std::ffi::c_char,
    pub op_id: logos_blockchain_Hash_t,
    pub pow_nullifier: logos_blockchain_Hash_t,
    pub tx_hash: logos_blockchain_Hash_t,
    pub utxo: logos_blockchain_Utxo_t,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_blockchain_Pow_status_response_AR_Ok_t {
    pub auto_claim: logos_blockchain_Pow_auto_claim_t,
    pub mining: bool,
    pub rewards_enabled: bool,
    pub status: *const ::std::ffi::c_char,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_blockchain_Sdp_reward_distributed_t {
    pub kind: *const ::std::ffi::c_char,
    pub service_type: logos_blockchain_Service_type_t,
    pub utxo: logos_blockchain_Utxo_t,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_blockchain_Uncle_t {
    pub header: logos_blockchain_Header_t,
    pub signature: logos_blockchain_Signature_t,
}
pub type logos_blockchain_Wallet_notes_response_KIND_t = u32;
pub const LOGOS_ARM_blockchain_Wallet_notes_response_CASE_Not_found: logos_blockchain_Wallet_notes_response_KIND_t = 0;
pub const LOGOS_ARM_blockchain_Wallet_notes_response_CASE_Ok: logos_blockchain_Wallet_notes_response_KIND_t = 1;
pub const LOGOS_ARM_blockchain_Wallet_notes_response_CASE_Unavailable: logos_blockchain_Wallet_notes_response_KIND_t = 2;
#[repr(C)]
#[derive(Clone, Copy)]
pub union logos_blockchain_Wallet_notes_response_t_value {
    pub arm_Not_found: logos_blockchain_Wallet_notes_response_AR_Not_found_t,
    pub arm_Ok: logos_blockchain_Wallet_notes_response_AR_Ok_t,
    pub arm_Unavailable: logos_blockchain_Wallet_notes_response_AR_Unavailable_t,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_blockchain_Wallet_notes_response_t {
    pub kind: logos_blockchain_Wallet_notes_response_KIND_t,
    pub value: logos_blockchain_Wallet_notes_response_t_value,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_blockchain_public_read_Transaction_effects_t {
    pub operations: *const logos_blockchain_public_read_Operation_effects_t,
    pub operations_count: usize,
    pub tx_hash: logos_blockchain_public_read_Hash_t,
}
pub type logos_blockchain_public_read_Transaction_terms_response_KIND_t = u32;
pub const LOGOS_ARM_blockchain_public_read_Transaction_terms_response_CASE_Ok: logos_blockchain_public_read_Transaction_terms_response_KIND_t = 0;
pub const LOGOS_ARM_blockchain_public_read_Transaction_terms_response_CASE_Unavailable: logos_blockchain_public_read_Transaction_terms_response_KIND_t = 1;
#[repr(C)]
#[derive(Clone, Copy)]
pub union logos_blockchain_public_read_Transaction_terms_response_t_value {
    pub arm_Ok: logos_blockchain_public_read_Transaction_terms_response_AR_Ok_t,
    pub arm_Unavailable: logos_blockchain_public_read_Transaction_terms_response_AR_Unavailable_t,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_blockchain_public_read_Transaction_terms_response_t {
    pub kind: logos_blockchain_public_read_Transaction_terms_response_KIND_t,
    pub value: logos_blockchain_public_read_Transaction_terms_response_t_value,
}
pub type logos_lcn_NS_metrics_source_Collect_metrics_response_KIND_t = u32;
pub const LOGOS_ARM_lcn_NS_metrics_source_Collect_metrics_response_CASE_Map_failure: logos_lcn_NS_metrics_source_Collect_metrics_response_KIND_t = 0;
pub const LOGOS_ARM_lcn_NS_metrics_source_Collect_metrics_response_CASE_Map_metrics: logos_lcn_NS_metrics_source_Collect_metrics_response_KIND_t = 1;
#[repr(C)]
#[derive(Clone, Copy)]
pub union logos_lcn_NS_metrics_source_Collect_metrics_response_t_value {
    pub arm_Map_failure: logos_lcn_NS_metrics_source_Collect_metrics_response_AR_Map_failure_t,
    pub arm_Map_metrics: logos_lcn_NS_metrics_source_Collect_metrics_response_AR_Map_metrics_t,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_lcn_NS_metrics_source_Collect_metrics_response_t {
    pub kind: logos_lcn_NS_metrics_source_Collect_metrics_response_KIND_t,
    pub value: logos_lcn_NS_metrics_source_Collect_metrics_response_t_value,
}
pub type logos_lcn_NS_metrics_source_Collect_open_metrics_text_response_KIND_t = u32;
pub const LOGOS_ARM_lcn_NS_metrics_source_Collect_open_metrics_text_response_CASE_Map_failure: logos_lcn_NS_metrics_source_Collect_open_metrics_text_response_KIND_t = 0;
pub const LOGOS_ARM_lcn_NS_metrics_source_Collect_open_metrics_text_response_CASE_Map_text: logos_lcn_NS_metrics_source_Collect_open_metrics_text_response_KIND_t = 1;
#[repr(C)]
#[derive(Clone, Copy)]
pub union logos_lcn_NS_metrics_source_Collect_open_metrics_text_response_t_value {
    pub arm_Map_failure: logos_lcn_NS_metrics_source_Collect_open_metrics_text_response_AR_Map_failure_t,
    pub arm_Map_text: logos_lcn_NS_metrics_source_Collect_open_metrics_text_response_AR_Map_text_t,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_lcn_NS_metrics_source_Collect_open_metrics_text_response_t {
    pub kind: logos_lcn_NS_metrics_source_Collect_open_metrics_text_response_KIND_t,
    pub value: logos_lcn_NS_metrics_source_Collect_open_metrics_text_response_t_value,
}
pub type logos_blockchain_Blend_info_response_KIND_t = u32;
pub const LOGOS_ARM_blockchain_Blend_info_response_CASE_Ok: logos_blockchain_Blend_info_response_KIND_t = 0;
pub const LOGOS_ARM_blockchain_Blend_info_response_CASE_Unavailable: logos_blockchain_Blend_info_response_KIND_t = 1;
#[repr(C)]
#[derive(Clone, Copy)]
pub union logos_blockchain_Blend_info_response_t_value {
    pub arm_Ok: logos_blockchain_Blend_info_response_AR_Ok_t,
    pub arm_Unavailable: logos_blockchain_Blend_info_response_AR_Unavailable_t,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_blockchain_Blend_info_response_t {
    pub kind: logos_blockchain_Blend_info_response_KIND_t,
    pub value: logos_blockchain_Blend_info_response_t_value,
}
pub type logos_blockchain_Block_event_item_KIND_t = u32;
pub const LOGOS_ARM_blockchain_Block_event_item_CASE_blockchain_Deposit: logos_blockchain_Block_event_item_KIND_t = 0;
pub const LOGOS_ARM_blockchain_Block_event_item_CASE_blockchain_Leader_reward_claimed: logos_blockchain_Block_event_item_KIND_t = 1;
pub const LOGOS_ARM_blockchain_Block_event_item_CASE_blockchain_Pow_reward_claimed: logos_blockchain_Block_event_item_KIND_t = 2;
pub const LOGOS_ARM_blockchain_Block_event_item_CASE_blockchain_Sdp_note_unlocked: logos_blockchain_Block_event_item_KIND_t = 3;
pub const LOGOS_ARM_blockchain_Block_event_item_CASE_blockchain_Sdp_reward_distributed: logos_blockchain_Block_event_item_KIND_t = 4;
#[repr(C)]
#[derive(Clone, Copy)]
pub union logos_blockchain_Block_event_item_t_value {
    pub arm_blockchain_Deposit: logos_blockchain_Deposit_t,
    pub arm_blockchain_Leader_reward_claimed: logos_blockchain_Leader_reward_claimed_t,
    pub arm_blockchain_Pow_reward_claimed: logos_blockchain_Pow_reward_claimed_t,
    pub arm_blockchain_Sdp_note_unlocked: logos_blockchain_Sdp_note_unlocked_t,
    pub arm_blockchain_Sdp_reward_distributed: logos_blockchain_Sdp_reward_distributed_t,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_blockchain_Block_event_item_t {
    pub kind: logos_blockchain_Block_event_item_KIND_t,
    pub value: logos_blockchain_Block_event_item_t_value,
}
pub type logos_blockchain_Pow_status_response_KIND_t = u32;
pub const LOGOS_ARM_blockchain_Pow_status_response_CASE_Ok: logos_blockchain_Pow_status_response_KIND_t = 0;
pub const LOGOS_ARM_blockchain_Pow_status_response_CASE_Unavailable: logos_blockchain_Pow_status_response_KIND_t = 1;
#[repr(C)]
#[derive(Clone, Copy)]
pub union logos_blockchain_Pow_status_response_t_value {
    pub arm_Ok: logos_blockchain_Pow_status_response_AR_Ok_t,
    pub arm_Unavailable: logos_blockchain_Pow_status_response_AR_Unavailable_t,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_blockchain_Pow_status_response_t {
    pub kind: logos_blockchain_Pow_status_response_KIND_t,
    pub value: logos_blockchain_Pow_status_response_t_value,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_blockchain_Signed_op_t {
    pub op: logos_blockchain_Op_t,
    pub proof: logos_blockchain_Op_proof_t,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_blockchain_Wallet_fund_tx_response_AR_Ok_t {
    pub fork_digest: [u8; 32],
    pub ops: *const logos_blockchain_Op_t,
    pub ops_count: usize,
    pub status: *const ::std::ffi::c_char,
    pub tip: logos_blockchain_Header_id_t,
    pub has_transfer_proof: bool,
    pub transfer_proof: logos_blockchain_Op_proof_t,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_blockchain_public_read_Block_effects_t {
    pub block: *const logos_blockchain_public_read_Operation_effects_t,
    pub block_count: usize,
    pub header_id: logos_blockchain_public_read_Hash_t,
    pub parent_id: logos_blockchain_public_read_Hash_t,
    pub slot: u64,
    pub transactions: *const logos_blockchain_public_read_Transaction_effects_t,
    pub transactions_count: usize,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_blockchain_Block_events_response_AR_Ok_t {
    pub events: *const logos_blockchain_Block_event_item_t,
    pub events_count: usize,
    pub status: *const ::std::ffi::c_char,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_blockchain_Transaction_data_t {
    pub fork_digest: [u8; 32],
    pub ops: *const logos_blockchain_Signed_op_t,
    pub ops_count: usize,
}
pub type logos_blockchain_Wallet_fund_tx_response_KIND_t = u32;
pub const LOGOS_ARM_blockchain_Wallet_fund_tx_response_CASE_Ok: logos_blockchain_Wallet_fund_tx_response_KIND_t = 0;
pub const LOGOS_ARM_blockchain_Wallet_fund_tx_response_CASE_Unavailable: logos_blockchain_Wallet_fund_tx_response_KIND_t = 1;
#[repr(C)]
#[derive(Clone, Copy)]
pub union logos_blockchain_Wallet_fund_tx_response_t_value {
    pub arm_Ok: logos_blockchain_Wallet_fund_tx_response_AR_Ok_t,
    pub arm_Unavailable: logos_blockchain_Wallet_fund_tx_response_AR_Unavailable_t,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_blockchain_Wallet_fund_tx_response_t {
    pub kind: logos_blockchain_Wallet_fund_tx_response_KIND_t,
    pub value: logos_blockchain_Wallet_fund_tx_response_t_value,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_blockchain_public_read_Chain_effects_response_AR_Ok_t {
    pub blocks: *const logos_blockchain_public_read_Block_effects_t,
    pub blocks_count: usize,
    pub lib: logos_blockchain_public_read_Hash_t,
    pub lib_slot: u64,
    pub has_next_slot: bool,
    pub next_slot: u64,
    pub status: *const ::std::ffi::c_char,
    pub tip: logos_blockchain_public_read_Hash_t,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_blockchain_Block_data_t {
    pub header: logos_blockchain_Header_t,
    pub signature: logos_blockchain_Signature_t,
    pub transactions: *const logos_blockchain_Transaction_data_t,
    pub transactions_count: usize,
    pub uncles: *const logos_blockchain_Uncle_t,
    pub uncles_count: usize,
}
pub type logos_blockchain_Block_events_response_KIND_t = u32;
pub const LOGOS_ARM_blockchain_Block_events_response_CASE_Not_found: logos_blockchain_Block_events_response_KIND_t = 0;
pub const LOGOS_ARM_blockchain_Block_events_response_CASE_Ok: logos_blockchain_Block_events_response_KIND_t = 1;
pub const LOGOS_ARM_blockchain_Block_events_response_CASE_Unavailable: logos_blockchain_Block_events_response_KIND_t = 2;
#[repr(C)]
#[derive(Clone, Copy)]
pub union logos_blockchain_Block_events_response_t_value {
    pub arm_Not_found: logos_blockchain_Block_events_response_AR_Not_found_t,
    pub arm_Ok: logos_blockchain_Block_events_response_AR_Ok_t,
    pub arm_Unavailable: logos_blockchain_Block_events_response_AR_Unavailable_t,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_blockchain_Block_events_response_t {
    pub kind: logos_blockchain_Block_events_response_KIND_t,
    pub value: logos_blockchain_Block_events_response_t_value,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_blockchain_Transaction_response_AR_Ok_t {
    pub status: *const ::std::ffi::c_char,
    pub transaction: logos_blockchain_Transaction_data_t,
}
pub type logos_blockchain_public_read_Chain_effects_response_KIND_t = u32;
pub const LOGOS_ARM_blockchain_public_read_Chain_effects_response_CASE_Not_found: logos_blockchain_public_read_Chain_effects_response_KIND_t = 0;
pub const LOGOS_ARM_blockchain_public_read_Chain_effects_response_CASE_Ok: logos_blockchain_public_read_Chain_effects_response_KIND_t = 1;
pub const LOGOS_ARM_blockchain_public_read_Chain_effects_response_CASE_Unavailable: logos_blockchain_public_read_Chain_effects_response_KIND_t = 2;
#[repr(C)]
#[derive(Clone, Copy)]
pub union logos_blockchain_public_read_Chain_effects_response_t_value {
    pub arm_Not_found: logos_blockchain_public_read_Chain_effects_response_AR_Not_found_t,
    pub arm_Ok: logos_blockchain_public_read_Chain_effects_response_AR_Ok_t,
    pub arm_Unavailable: logos_blockchain_public_read_Chain_effects_response_AR_Unavailable_t,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_blockchain_public_read_Chain_effects_response_t {
    pub kind: logos_blockchain_public_read_Chain_effects_response_KIND_t,
    pub value: logos_blockchain_public_read_Chain_effects_response_t_value,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_blockchain_Block_response_AR_Ok_t {
    pub block: logos_blockchain_Block_data_t,
    pub status: *const ::std::ffi::c_char,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_blockchain_Blocks_entry_AR_Block_t {
    pub block: logos_blockchain_Block_data_t,
    pub kind: *const ::std::ffi::c_char,
}
pub type logos_blockchain_Transaction_response_KIND_t = u32;
pub const LOGOS_ARM_blockchain_Transaction_response_CASE_Not_found: logos_blockchain_Transaction_response_KIND_t = 0;
pub const LOGOS_ARM_blockchain_Transaction_response_CASE_Ok: logos_blockchain_Transaction_response_KIND_t = 1;
pub const LOGOS_ARM_blockchain_Transaction_response_CASE_Unavailable: logos_blockchain_Transaction_response_KIND_t = 2;
#[repr(C)]
#[derive(Clone, Copy)]
pub union logos_blockchain_Transaction_response_t_value {
    pub arm_Not_found: logos_blockchain_Transaction_response_AR_Not_found_t,
    pub arm_Ok: logos_blockchain_Transaction_response_AR_Ok_t,
    pub arm_Unavailable: logos_blockchain_Transaction_response_AR_Unavailable_t,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_blockchain_Transaction_response_t {
    pub kind: logos_blockchain_Transaction_response_KIND_t,
    pub value: logos_blockchain_Transaction_response_t_value,
}
pub type logos_blockchain_Block_response_KIND_t = u32;
pub const LOGOS_ARM_blockchain_Block_response_CASE_Not_found: logos_blockchain_Block_response_KIND_t = 0;
pub const LOGOS_ARM_blockchain_Block_response_CASE_Ok: logos_blockchain_Block_response_KIND_t = 1;
pub const LOGOS_ARM_blockchain_Block_response_CASE_Unavailable: logos_blockchain_Block_response_KIND_t = 2;
#[repr(C)]
#[derive(Clone, Copy)]
pub union logos_blockchain_Block_response_t_value {
    pub arm_Not_found: logos_blockchain_Block_response_AR_Not_found_t,
    pub arm_Ok: logos_blockchain_Block_response_AR_Ok_t,
    pub arm_Unavailable: logos_blockchain_Block_response_AR_Unavailable_t,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_blockchain_Block_response_t {
    pub kind: logos_blockchain_Block_response_KIND_t,
    pub value: logos_blockchain_Block_response_t_value,
}
pub type logos_blockchain_Blocks_entry_KIND_t = u32;
pub const LOGOS_ARM_blockchain_Blocks_entry_CASE_Block: logos_blockchain_Blocks_entry_KIND_t = 0;
pub const LOGOS_ARM_blockchain_Blocks_entry_CASE_Unmapped: logos_blockchain_Blocks_entry_KIND_t = 1;
#[repr(C)]
#[derive(Clone, Copy)]
pub union logos_blockchain_Blocks_entry_t_value {
    pub arm_Block: logos_blockchain_Blocks_entry_AR_Block_t,
    pub arm_Unmapped: logos_blockchain_Blocks_entry_AR_Unmapped_t,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_blockchain_Blocks_entry_t {
    pub kind: logos_blockchain_Blocks_entry_KIND_t,
    pub value: logos_blockchain_Blocks_entry_t_value,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_blockchain_Blocks_response_AR_Ok_t {
    pub blocks: *const logos_blockchain_Blocks_entry_t,
    pub blocks_count: usize,
    pub lib_slot: u64,
    pub has_next_slot: bool,
    pub next_slot: u64,
    pub status: *const ::std::ffi::c_char,
}
pub type logos_blockchain_Blocks_response_KIND_t = u32;
pub const LOGOS_ARM_blockchain_Blocks_response_CASE_Ok: logos_blockchain_Blocks_response_KIND_t = 0;
pub const LOGOS_ARM_blockchain_Blocks_response_CASE_Unavailable: logos_blockchain_Blocks_response_KIND_t = 1;
#[repr(C)]
#[derive(Clone, Copy)]
pub union logos_blockchain_Blocks_response_t_value {
    pub arm_Ok: logos_blockchain_Blocks_response_AR_Ok_t,
    pub arm_Unavailable: logos_blockchain_Blocks_response_AR_Unavailable_t,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_blockchain_Blocks_response_t {
    pub kind: logos_blockchain_Blocks_response_KIND_t,
    pub value: logos_blockchain_Blocks_response_t_value,
}
pub type logos_blockchain_Add_placed_key_FN_t = unsafe extern "C" fn(*mut sdk__::abi::c::logos_module_context_t, *mut sdk__::abi::c::logos_response_owner_t, *const logos_blockchain_Key_type_t, logos_blockchain_Key_title_t, *mut logos_blockchain_Add_placed_key_response_t) -> sdk__::abi::c::logos_result_t;
pub type logos_blockchain_Balance_FN_t = unsafe extern "C" fn(*mut sdk__::abi::c::logos_module_context_t, *mut sdk__::abi::c::logos_response_owner_t, *const logos_blockchain_Key_t, bool, *const logos_blockchain_Header_id_t, *mut logos_blockchain_Balance_response_t) -> sdk__::abi::c::logos_result_t;
pub type logos_blockchain_Blend_info_FN_t = unsafe extern "C" fn(*mut sdk__::abi::c::logos_module_context_t, *mut sdk__::abi::c::logos_response_owner_t, *mut logos_blockchain_Blend_info_response_t) -> sdk__::abi::c::logos_result_t;
pub type logos_blockchain_Blend_join_as_core_node_FN_t = unsafe extern "C" fn(*mut sdk__::abi::c::logos_module_context_t, *mut sdk__::abi::c::logos_response_owner_t, logos_tstr_size_1_512_t, *const logos_blockchain_Request_id_t, bool, *const logos_blockchain_Note_id_t, *mut logos_blockchain_Blend_join_as_core_node_response_t) -> sdk__::abi::c::logos_result_t;
pub type logos_blockchain_Blend_requirements_FN_t = unsafe extern "C" fn(*mut sdk__::abi::c::logos_module_context_t, *mut sdk__::abi::c::logos_response_owner_t, *mut logos_blockchain_Blend_requirements_response_t) -> sdk__::abi::c::logos_result_t;
pub type logos_blockchain_Blend_rewards_FN_t = unsafe extern "C" fn(*mut sdk__::abi::c::logos_module_context_t, *mut sdk__::abi::c::logos_response_owner_t, *mut logos_blockchain_Blend_rewards_response_t) -> sdk__::abi::c::logos_result_t;
pub type logos_blockchain_Blend_status_FN_t = unsafe extern "C" fn(*mut sdk__::abi::c::logos_module_context_t, *mut sdk__::abi::c::logos_response_owner_t, *mut logos_blockchain_Blend_status_response_t) -> sdk__::abi::c::logos_result_t;
pub type logos_blockchain_Blend_withdraw_FN_t = unsafe extern "C" fn(*mut sdk__::abi::c::logos_module_context_t, *mut sdk__::abi::c::logos_response_owner_t, *const logos_blockchain_Request_id_t, *mut logos_blockchain_Blend_withdraw_response_t) -> sdk__::abi::c::logos_result_t;
pub type logos_blockchain_Block_FN_t = unsafe extern "C" fn(*mut sdk__::abi::c::logos_module_context_t, *mut sdk__::abi::c::logos_response_owner_t, *const logos_blockchain_Header_id_t, *mut logos_blockchain_Block_response_t) -> sdk__::abi::c::logos_result_t;
pub type logos_blockchain_Block_events_FN_t = unsafe extern "C" fn(*mut sdk__::abi::c::logos_module_context_t, *mut sdk__::abi::c::logos_response_owner_t, *const logos_blockchain_Header_id_t, *mut logos_blockchain_Block_events_response_t) -> sdk__::abi::c::logos_result_t;
pub type logos_blockchain_Blocks_FN_t = unsafe extern "C" fn(*mut sdk__::abi::c::logos_module_context_t, *mut sdk__::abi::c::logos_response_owner_t, u64, u64, *mut logos_blockchain_Blocks_response_t) -> sdk__::abi::c::logos_result_t;
pub type logos_blockchain_Channel_deposit_FN_t = unsafe extern "C" fn(*mut sdk__::abi::c::logos_module_context_t, *mut sdk__::abi::c::logos_response_owner_t, u64, *const logos_blockchain_Hash_t, *const logos_blockchain_Key_t, logos_bstr_size_0_1024_t, usize, *const logos_blockchain_Request_id_t, bool, *const logos_blockchain_Header_id_t, *mut logos_blockchain_Channel_deposit_response_t) -> sdk__::abi::c::logos_result_t;
pub type logos_blockchain_Channel_deposit_with_notes_FN_t = unsafe extern "C" fn(*mut sdk__::abi::c::logos_module_context_t, *mut sdk__::abi::c::logos_response_owner_t, *const logos_blockchain_Key_t, *const logos_blockchain_Hash_t, *const logos_blockchain_Key_t, usize, *const logos_blockchain_Note_id_t, usize, u64, logos_bstr_size_0_1024_t, usize, *const logos_blockchain_Request_id_t, bool, *const logos_blockchain_Header_id_t, *mut logos_blockchain_Channel_deposit_with_notes_response_t) -> sdk__::abi::c::logos_result_t;
pub type logos_blockchain_Channel_state_FN_t = unsafe extern "C" fn(*mut sdk__::abi::c::logos_module_context_t, *mut sdk__::abi::c::logos_response_owner_t, *const logos_blockchain_Hash_t, *mut logos_blockchain_Channel_state_response_t) -> sdk__::abi::c::logos_result_t;
pub type logos_blockchain_Claimable_vouchers_FN_t = unsafe extern "C" fn(*mut sdk__::abi::c::logos_module_context_t, *mut sdk__::abi::c::logos_response_owner_t, bool, *const logos_blockchain_Header_id_t, *mut logos_blockchain_Claimable_vouchers_response_t) -> sdk__::abi::c::logos_result_t;
pub type logos_blockchain_Cryptarchia_info_FN_t = unsafe extern "C" fn(*mut sdk__::abi::c::logos_module_context_t, *mut sdk__::abi::c::logos_response_owner_t, *mut logos_blockchain_Cryptarchia_info_response_t) -> sdk__::abi::c::logos_result_t;
pub type logos_blockchain_Deployment_info_FN_t = unsafe extern "C" fn(*mut sdk__::abi::c::logos_module_context_t, *mut sdk__::abi::c::logos_response_owner_t, *mut logos_blockchain_Deployment_info_response_t) -> sdk__::abi::c::logos_result_t;
pub type logos_blockchain_Fork_digest_FN_t = unsafe extern "C" fn(*mut sdk__::abi::c::logos_module_context_t, *mut sdk__::abi::c::logos_response_owner_t, *mut logos_blockchain_Fork_digest_response_t) -> sdk__::abi::c::logos_result_t;
pub type logos_blockchain_Generate_key_FN_t = unsafe extern "C" fn(*mut sdk__::abi::c::logos_module_context_t, *mut sdk__::abi::c::logos_response_owner_t, *const logos_blockchain_Key_type_t, logos_blockchain_Key_title_t, *mut logos_blockchain_Generate_key_response_t) -> sdk__::abi::c::logos_result_t;
pub type logos_blockchain_Known_addresses_FN_t = unsafe extern "C" fn(*mut sdk__::abi::c::logos_module_context_t, *mut sdk__::abi::c::logos_response_owner_t, *mut logos_blockchain_Known_addresses_response_t) -> sdk__::abi::c::logos_result_t;
pub type logos_blockchain_Leader_aged_notes_FN_t = unsafe extern "C" fn(*mut sdk__::abi::c::logos_module_context_t, *mut sdk__::abi::c::logos_response_owner_t, bool, *const logos_blockchain_Header_id_t, *mut logos_blockchain_Leader_aged_notes_response_t) -> sdk__::abi::c::logos_result_t;
pub type logos_blockchain_Leader_claim_FN_t = unsafe extern "C" fn(*mut sdk__::abi::c::logos_module_context_t, *mut sdk__::abi::c::logos_response_owner_t, *const logos_blockchain_Request_id_t, *mut logos_blockchain_Leader_claim_response_t) -> sdk__::abi::c::logos_result_t;
pub type logos_blockchain_Network_info_FN_t = unsafe extern "C" fn(*mut sdk__::abi::c::logos_module_context_t, *mut sdk__::abi::c::logos_response_owner_t, *mut logos_blockchain_Network_info_response_t) -> sdk__::abi::c::logos_result_t;
pub type logos_blockchain_Node_info_FN_t = unsafe extern "C" fn(*mut sdk__::abi::c::logos_module_context_t, *mut sdk__::abi::c::logos_response_owner_t, *mut logos_blockchain_Node_info_response_t) -> sdk__::abi::c::logos_result_t;
pub type logos_blockchain_Open_metrics_FN_t = unsafe extern "C" fn(*mut sdk__::abi::c::logos_module_context_t, *mut sdk__::abi::c::logos_response_owner_t, *mut logos_blockchain_Open_metrics_response_t) -> sdk__::abi::c::logos_result_t;
pub type logos_blockchain_Participation_data_FN_t = unsafe extern "C" fn(*mut sdk__::abi::c::logos_module_context_t, *mut sdk__::abi::c::logos_response_owner_t, *mut logos_blockchain_Participation_data_response_t) -> sdk__::abi::c::logos_result_t;
pub type logos_blockchain_Pow_claim_FN_t = unsafe extern "C" fn(*mut sdk__::abi::c::logos_module_context_t, *mut sdk__::abi::c::logos_response_owner_t, bool, *const logos_blockchain_Key_t, *const logos_blockchain_Request_id_t, *mut logos_blockchain_Pow_claim_response_t) -> sdk__::abi::c::logos_result_t;
pub type logos_blockchain_Pow_claimable_rewards_FN_t = unsafe extern "C" fn(*mut sdk__::abi::c::logos_module_context_t, *mut sdk__::abi::c::logos_response_owner_t, *mut logos_blockchain_Pow_claimable_rewards_response_t) -> sdk__::abi::c::logos_result_t;
pub type logos_blockchain_Pow_start_mining_FN_t = unsafe extern "C" fn(*mut sdk__::abi::c::logos_module_context_t, *mut sdk__::abi::c::logos_response_owner_t, *mut logos_blockchain_Pow_start_mining_response_t) -> sdk__::abi::c::logos_result_t;
pub type logos_blockchain_Pow_status_FN_t = unsafe extern "C" fn(*mut sdk__::abi::c::logos_module_context_t, *mut sdk__::abi::c::logos_response_owner_t, *mut logos_blockchain_Pow_status_response_t) -> sdk__::abi::c::logos_result_t;
pub type logos_blockchain_Pow_stop_mining_FN_t = unsafe extern "C" fn(*mut sdk__::abi::c::logos_module_context_t, *mut sdk__::abi::c::logos_response_owner_t, *mut logos_blockchain_Pow_stop_mining_response_t) -> sdk__::abi::c::logos_result_t;
pub type logos_blockchain_Spend_status_FN_t = unsafe extern "C" fn(*mut sdk__::abi::c::logos_module_context_t, *mut sdk__::abi::c::logos_response_owner_t, *const logos_blockchain_Request_id_t, *mut logos_blockchain_Spend_status_response_t) -> sdk__::abi::c::logos_result_t;
pub type logos_blockchain_Submit_signed_transaction_FN_t = unsafe extern "C" fn(*mut sdk__::abi::c::logos_module_context_t, *mut sdk__::abi::c::logos_response_owner_t, *const logos_blockchain_Transaction_data_t, *mut logos_blockchain_Submit_signed_transaction_response_t) -> sdk__::abi::c::logos_result_t;
pub type logos_blockchain_Time_info_FN_t = unsafe extern "C" fn(*mut sdk__::abi::c::logos_module_context_t, *mut sdk__::abi::c::logos_response_owner_t, *mut logos_blockchain_Time_info_response_t) -> sdk__::abi::c::logos_result_t;
pub type logos_blockchain_Transaction_FN_t = unsafe extern "C" fn(*mut sdk__::abi::c::logos_module_context_t, *mut sdk__::abi::c::logos_response_owner_t, *const logos_blockchain_Hash_t, *mut logos_blockchain_Transaction_response_t) -> sdk__::abi::c::logos_result_t;
pub type logos_blockchain_Transfer_funds_FN_t = unsafe extern "C" fn(*mut sdk__::abi::c::logos_module_context_t, *mut sdk__::abi::c::logos_response_owner_t, u64, *const logos_blockchain_Key_t, *const logos_blockchain_Key_t, usize, *const logos_blockchain_Key_t, *const logos_blockchain_Request_id_t, bool, *const logos_blockchain_Header_id_t, *mut logos_blockchain_Transfer_funds_response_t) -> sdk__::abi::c::logos_result_t;
pub type logos_blockchain_Wallet_fund_tx_FN_t = unsafe extern "C" fn(*mut sdk__::abi::c::logos_module_context_t, *mut sdk__::abi::c::logos_response_owner_t, *const logos_blockchain_Key_t, *const logos_blockchain_Key_t, usize, u64, *const logos_blockchain_Op_t, usize, bool, u64, bool, *const logos_blockchain_Header_id_t, *mut logos_blockchain_Wallet_fund_tx_response_t) -> sdk__::abi::c::logos_result_t;
pub type logos_blockchain_Wallet_notes_FN_t = unsafe extern "C" fn(*mut sdk__::abi::c::logos_module_context_t, *mut sdk__::abi::c::logos_response_owner_t, *const logos_blockchain_Key_t, bool, *const logos_blockchain_Header_id_t, *mut logos_blockchain_Wallet_notes_response_t) -> sdk__::abi::c::logos_result_t;
pub type logos_lcn_NS_metrics_source_Collect_metrics_FN_t = unsafe extern "C" fn(*mut sdk__::abi::c::logos_module_context_t, *mut sdk__::abi::c::logos_response_owner_t, *mut logos_lcn_NS_metrics_source_Collect_metrics_response_t) -> sdk__::abi::c::logos_result_t;
pub type logos_lcn_NS_metrics_source_Collect_open_metrics_text_FN_t = unsafe extern "C" fn(*mut sdk__::abi::c::logos_module_context_t, *mut sdk__::abi::c::logos_response_owner_t, *mut logos_lcn_NS_metrics_source_Collect_open_metrics_text_response_t) -> sdk__::abi::c::logos_result_t;
pub type logos_blockchain_public_send_Send_terms_FN_t = unsafe extern "C" fn(*mut sdk__::abi::c::logos_module_context_t, *mut sdk__::abi::c::logos_response_owner_t, *mut logos_blockchain_public_send_Send_terms_response_t) -> sdk__::abi::c::logos_result_t;
pub type logos_blockchain_public_send_Send_transaction_FN_t = unsafe extern "C" fn(*mut sdk__::abi::c::logos_module_context_t, *mut sdk__::abi::c::logos_response_owner_t, *const u8, usize, *mut logos_blockchain_public_send_Send_transaction_response_t) -> sdk__::abi::c::logos_result_t;
pub type logos_blockchain_public_read_Chain_effects_FN_t = unsafe extern "C" fn(*mut sdk__::abi::c::logos_module_context_t, *mut sdk__::abi::c::logos_response_owner_t, u64, bool, *const logos_blockchain_public_read_Hash_t, *mut logos_blockchain_public_read_Chain_effects_response_t) -> sdk__::abi::c::logos_result_t;
pub type logos_blockchain_public_read_Channel_view_FN_t = unsafe extern "C" fn(*mut sdk__::abi::c::logos_module_context_t, *mut sdk__::abi::c::logos_response_owner_t, *const logos_blockchain_public_read_Hash_t, *mut logos_blockchain_public_read_Channel_view_response_t) -> sdk__::abi::c::logos_result_t;
pub type logos_blockchain_public_read_Raw_transaction_FN_t = unsafe extern "C" fn(*mut sdk__::abi::c::logos_module_context_t, *mut sdk__::abi::c::logos_response_owner_t, bool, *const logos_blockchain_public_read_Hash_t, *const logos_blockchain_public_read_Hash_t, *mut logos_blockchain_public_read_Raw_transaction_response_t) -> sdk__::abi::c::logos_result_t;
pub type logos_blockchain_public_read_Transaction_terms_FN_t = unsafe extern "C" fn(*mut sdk__::abi::c::logos_module_context_t, *mut sdk__::abi::c::logos_response_owner_t, *mut logos_blockchain_public_read_Transaction_terms_response_t) -> sdk__::abi::c::logos_result_t;
}
