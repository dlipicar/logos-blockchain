//! Direct pure-Rust conversions between workspace `lb-*` domain types and the
//! `blockchain_module` contract types (`bt::*`), plus `BlocksPager`.
//!
//! Replaces both `ljson.rs` and `json_map.rs`: zero JSON round-tripping on the
//! production data path.

use std::collections::BTreeMap;
use std::num::NonZero;

use ::logos_sdk::typed::{BoundedText, Encode};
use lb_blend_proofs::quota::{PROOF_OF_QUOTA_SIZE, ProofOfQuota};
use lb_blend_proofs::selection::{PROOF_OF_SELECTION_SIZE, ProofOfSelection};
use lb_blend_service::message::NetworkInfo as BlendNetworkInfo;
use lb_chain_broadcast_service::BlockInfo as LibBlockInfo;
use lb_core::{
    block::Block as CoreBlock,
    era::ForkDigest,
    events::{Event as CoreEvent, Events as CoreEvents, HeaderEvent, TxEvent, TxEventPayload},
    header::{Header as CoreHeader, HeaderId as CoreHeaderId},
    mantle::{
        Note as CoreNote, NoteId as CoreNoteId, Op as CoreOp, OpProof as CoreOpProof,
        SignedOps, Utxo as CoreUtxo,
        channel::{ChannelState as CoreChannelState, SlotTimeframe, SlotTimeout},
        gas::GasCost,
        ledger::{Inputs, Outputs, verification_mode::StandardMode},
        ops::{
            NoOpProof, OpProofRef, OpRef, ZkAndEd25519Proof,
            channel::{
                ChannelId, MsgId, VerifiedChannelKeys,
                channel_transfer::ChannelTransferOp,
                config::ChannelConfigOp,
                deposit::{DepositOp, Metadata},
                inscribe::{Inscription, InscriptionOp},
                withdraw::ChannelWithdrawOp,
            },
            leader_claim::{LeaderClaimOp, RewardsRoot, VoucherNullifier},
            pow::ClaimPowRewardOp,
            sdp::{SDPActiveOp, SDPDeclareOp, SDPWithdrawOp},
            transfer::TransferOp,
        },
        traits::{Hashable as _, MantleTx as _},
        transactions::{
            MantleTxBuilder, OpProofs, Ops,
            states::{Unverified, VerificationState},
            tx_list::common::TxList,
        },
    },
    proofs::{
        channel_multi_sig_proof::{ChannelMultiSigProof, IndexedSignatures},
        leader_claim_proof::Groth16LeaderClaimProof,
        leader_proof::LeaderProof as _,
    },
    sdp::{
        ActivityMetadata, DeclarationId, Locator, Locators, Nonce, ProviderId, ServiceType,
        blend::ActivityProof,
    },
};
use lb_groth16::{fr_from_bytes, fr_to_bytes};
use lb_http_api_common::bodies::wallet::fund::{WalletFundRequestBody, WalletFundResponseBody};
use lb_key_management_system_keys::keys::{
    Ed25519PublicKey, Ed25519Signature, UnverifiedEd25519PublicKey, ZkPublicKey, ZkSignature,
};
use lb_node::SignedOps as NodeSignedOps;
use multiaddr::PeerId;

use crate::generated::blockchain_module_types::blockchain as t;

pub const MAX_LIST_ITEMS: usize = 100_000;
pub const MAX_OPS_PER_TX: usize = 255;
pub const MAX_UNCLES: usize = 255;
pub const MAX_TRANSACTIONS: usize = 65_535;
pub const MAX_NOTES: usize = 255;
pub const MAX_LOCATOR: usize = 512;

/// [IMPL] §4.2: `blocks`' encoded blocks per answer.
pub const BLOCKS_BUDGET: usize = 8 * 1024 * 1024;
/// [IMPL] the library's bound for one `blocks` window.
pub const MAX_BLOCKS_JSON: usize = 32 * 1024 * 1024;

pub const BLOCKS_WINDOW_FIRST: u64 = 64;
pub const BLOCKS_PER_WINDOW: u64 = 4096;
pub const BLOCKS_CALLS: usize = 16;

#[derive(Clone, Debug)]
pub struct ReadError {
    pub too_large: bool,
    pub what: String,
    pub code: Option<&'static str>,
    pub reason: Option<&'static str>,
}

impl ReadError {
    pub fn unmapped(what: impl Into<String>) -> Self {
        Self {
            too_large: false,
            what: what.into(),
            code: None,
            reason: None,
        }
    }

    pub fn too_large(what: impl Into<String>) -> Self {
        Self {
            too_large: true,
            what: what.into(),
            code: None,
            reason: None,
        }
    }

    pub fn refused(
        what: impl Into<String>,
        code: &'static str,
        reason: &'static str,
    ) -> Self {
        Self {
            too_large: false,
            what: what.into(),
            code: Some(code),
            reason: Some(reason),
        }
    }
}

pub fn digest_hex(b: &[u8]) -> String {
    hex::encode(b)
}

/// [IMPL] `deployment_info`'s guard: the four fork-scoped protocol names carry `digest_hex`.
pub fn names_carry(names: &t::ProtocolNames, digest_hex: &str) -> bool {
    let scope = format!("/logos-blockchain/{digest_hex}/");
    for n in [
        names.blend.as_str(),
        names.cryptarchia.as_str(),
        names.chain_sync.as_str(),
        names.mempool.as_str(),
    ] {
        if n.len() <= scope.len() || !n.starts_with(&scope) {
            return false;
        }
    }
    true
}

pub fn open_metrics_of(s: String) -> Result<t::OpenMetricsResponse_Ok, ReadError> {
    Ok(t::OpenMetricsResponse_Ok { text: s })
}

// --- Core -> contract mappers --------------------------------------------------------

fn groth16_from_bytes(bytes: &[u8; 128]) -> t::Groth16Proof {
    let mut pi_a = [0u8; 32];
    let mut pi_b = [0u8; 64];
    let mut pi_c = [0u8; 32];
    pi_a.copy_from_slice(&bytes[..32]);
    pi_b.copy_from_slice(&bytes[32..96]);
    pi_c.copy_from_slice(&bytes[96..128]);
    t::Groth16Proof { pi_a, pi_b, pi_c }
}

fn groth16_to_bytes(p: &t::Groth16Proof) -> [u8; 128] {
    let mut out = [0u8; 128];
    out[..32].copy_from_slice(&p.pi_a);
    out[32..96].copy_from_slice(&p.pi_b);
    out[96..128].copy_from_slice(&p.pi_c);
    out
}

fn pack_nonce(n: Nonce) -> u64 {
    (u64::from(n.lifecycle_epoch().into_inner()) << 32) | u64::from(n.sequence())
}

fn map_service_type(st: ServiceType) -> Result<t::ServiceType, String> {
    match st {
        ServiceType::BlendNetwork => Ok(t::ServiceType),
    }
}

fn map_note(n: &CoreNote) -> t::Note {
    t::Note {
        public_key: t::Key(fr_to_bytes(n.pk.as_fr())),
        value: n.value,
    }
}

fn map_utxo(u: &CoreUtxo) -> t::Utxo {
    t::Utxo {
        note: map_note(&u.note),
        op_id: t::Hash(u.op_id),
        output_index: u.output_index as u64,
    }
}

fn map_header(h: &CoreHeader) -> t::Header {
    let lp = h.leader_proof();
    t::Header {
        body_root: t::Hash((*h.body_root()).into()),
        leader_proof: t::LeaderProof {
            entropy_contribution: t::Hash(fr_to_bytes(&lp.entropy())),
            leader_key: t::Key(lp.leader_key().to_bytes()),
            proof: lp.proof().to_bytes(),
            voucher_cm: t::Hash(lp.voucher_cm().to_bytes()),
        },
        parent: t::HeaderId(h.parent().into()),
        slot: u64::from(h.slot()),
    }
}

fn map_activity(meta: &ActivityMetadata) -> t::BlendActivityProof {
    match meta {
        ActivityMetadata::Blend(proof) => {
            let poq_bytes: [u8; PROOF_OF_QUOTA_SIZE] = (&proof.proof_of_quota).into();
            let mut key_nullifier = [0u8; 32];
            key_nullifier.copy_from_slice(&poq_bytes[..32]);
            let mut proof_bytes = [0u8; 128];
            proof_bytes.copy_from_slice(&poq_bytes[32..160]);
            let sel_bytes: [u8; PROOF_OF_SELECTION_SIZE] = (&proof.proof_of_selection).into();
            t::BlendActivityProof {
                epoch: proof.epoch.into(),
                key_nullifier: t::Hash(key_nullifier),
                quota_proof: groth16_from_bytes(&proof_bytes),
                selection_randomness: t::Hash(sel_bytes),
                signing_key: t::Key(*proof.signing_key.as_bytes()),
            }
        }
    }
}

fn map_op_ref(op: OpRef<'_>, what: &str) -> Result<t::Op, String> {
    match op {
        OpRef::Transfer(o) => {
            if o.inputs.len() > MAX_NOTES || o.outputs.len() > MAX_NOTES {
                return Err(format!("{what}: transfer notes past bound"));
            }
            Ok(t::Op::BlockchainTransferOp(t::TransferOp {
                inputs: o
                    .inputs
                    .iter()
                    .map(|n| t::NoteId(fr_to_bytes(n.as_fr())))
                    .collect(),
                outputs: o.outputs.iter().map(map_note).collect(),
            }))
        }
        OpRef::ChannelConfig(o) => Ok(t::Op::BlockchainChannelConfigOp(t::ChannelConfigOp {
            channel_id: t::Hash(o.channel().into()),
            configuration_threshold: o.configuration_threshold().get(),
            keys: o.keys().iter().map(|k| t::Key(*k.as_bytes())).collect(),
            parent: t::Hash(o.parent().into()),
            posting_timeframe: u32::from(o.posting_timeframe().clone()),
            posting_timeout: u32::from(o.posting_timeout().clone()),
            transfer_threshold: o.transfer_threshold().get(),
        })),
        OpRef::ChannelInscribe(o) => Ok(t::Op::BlockchainChannelInscribeOp(t::ChannelInscribeOp {
            channel_id: t::Hash(o.channel_id.into()),
            inscription: o.inscription.as_slice().to_vec(),
            parent: t::Hash(o.parent.into()),
            signer: t::Key(o.signer.to_bytes()),
        })),
        OpRef::ChannelDeposit(o) => {
            if o.inputs.len() > MAX_NOTES {
                return Err(format!("{what}: deposit inputs past bound"));
            }
            Ok(t::Op::BlockchainChannelDepositOp(t::ChannelDepositOp {
                channel_id: t::Hash(o.channel_id.into()),
                inputs: o
                    .inputs
                    .iter()
                    .map(|n| t::NoteId(fr_to_bytes(n.as_fr())))
                    .collect(),
                metadata: o.metadata.as_slice().to_vec(),
            }))
        }
        OpRef::ChannelWithdraw(o) => {
            if o.inputs.len() > MAX_NOTES {
                return Err(format!("{what}: withdraw inputs past bound"));
            }
            Ok(t::Op::BlockchainChannelWithdrawOp(t::ChannelWithdrawOp {
                channel_id: t::Hash(o.channel_id.into()),
                inputs: o
                    .inputs
                    .iter()
                    .map(|n| t::NoteId(fr_to_bytes(n.as_fr())))
                    .collect(),
            }))
        }
        OpRef::ChannelTransfer(o) => {
            if o.inputs.len() > MAX_NOTES || o.outputs.len() > MAX_NOTES {
                return Err(format!("{what}: channel transfer notes past bound"));
            }
            Ok(t::Op::BlockchainChannelTransferOp(t::ChannelTransferOp {
                channel_id: t::Hash(o.channel_id.into()),
                inputs: o
                    .inputs
                    .iter()
                    .map(|n| t::NoteId(fr_to_bytes(n.as_fr())))
                    .collect(),
                outputs: o.outputs.iter().map(map_note).collect(),
            }))
        }
        OpRef::SDPDeclare(o) => {
            let service_type = map_service_type(o.service_type)?;
            let mut locators = Vec::with_capacity(o.locators.len());
            for (i, loc) in o.locators.iter().enumerate() {
                let s = loc.to_string();
                let bt = BoundedText::<1, 512>::new(s)
                    .map_err(|_| format!("{what}.locators[{i}] out of bounds"))?;
                locators.push(bt);
            }
            if locators.is_empty() {
                return Err(format!("{what}.locators is empty"));
            }
            Ok(t::Op::BlockchainSdpDeclareOp(t::SdpDeclareOp {
                locators,
                provider_id: t::Key(*o.provider_id.as_ref()),
                service_note_id: t::NoteId(fr_to_bytes(o.service_note_id.as_fr())),
                service_type,
                zk_id: t::Key(fr_to_bytes(o.zk_id.as_fr())),
            }))
        }
        OpRef::SDPWithdraw(o) => Ok(t::Op::BlockchainSdpWithdrawOp(t::SdpWithdrawOp {
            declaration_id: t::Hash(o.declaration_id().0),
            nonce: pack_nonce(o.nonce()),
        })),
        OpRef::SDPActive(o) => Ok(t::Op::BlockchainSdpActiveOp(t::SdpActiveOp {
            activity: map_activity(&o.metadata),
            declaration_id: t::Hash(o.declaration_id.0),
            nonce: pack_nonce(o.nonce),
        })),
        OpRef::LeaderClaim(o) => Ok(t::Op::BlockchainLeaderClaimOp(t::LeaderClaimOp {
            public_key: t::Key(fr_to_bytes(o.pk.as_fr())),
            rewards_root: t::Hash(fr_to_bytes(&o.rewards_root.into())),
            voucher_nullifier: t::Hash(fr_to_bytes(&o.voucher_nullifier.into())),
        })),
        OpRef::ClaimPowReward(o) => Ok(t::Op::BlockchainPowClaimOp(t::PowClaimOp {
            block_hash: t::Hash(o.block_hash),
            epoch_nonce: t::Hash(fr_to_bytes(&o.epoch_nonce)),
            public_key: t::Key(fr_to_bytes(o.public_key.as_fr())),
        })),
    }
}

fn map_proof_ref(p: OpProofRef<'_>) -> t::OpProof {
    match p {
        OpProofRef::Ed25519Sig(s) => t::OpProof::BlockchainEd25519Proof(t::Ed25519Proof {
            signature: t::Signature(s.to_bytes()),
        }),
        OpProofRef::ZkSig(s) => t::OpProof::BlockchainZkProof(t::ZkProof {
            signature: groth16_from_bytes(&s.as_proof().to_bytes()),
        }),
        OpProofRef::ZkAndEd25519Sigs(z) => {
            t::OpProof::BlockchainZkAndEd25519Proof(t::ZkAndEd25519Proof {
                ed25519_signature: t::Signature(z.ed25519_sig.to_bytes()),
                zk_signature: groth16_from_bytes(&z.zk_sig.as_proof().to_bytes()),
            })
        }
        OpProofRef::PoC(p) => t::OpProof::BlockchainLeaderClaimProof(t::LeaderClaimProof {
            proof: p.proof().to_bytes(),
        }),
        OpProofRef::ChannelMultiSigProof(c) => {
            let signatures = c
                .signatures()
                .iter()
                .map(|(&key_index, sig)| t::ChannelSignature {
                    key_index,
                    signature: t::Signature(sig.to_bytes()),
                })
                .collect();
            t::OpProof::BlockchainChannelMultiSigProof(t::ChannelMultiSigProof { signatures })
        }
        OpProofRef::None(_) => t::OpProof::BlockchainNoProof(t::NoProof {}),
    }
}

pub fn map_transaction(
    tx: &NodeSignedOps<Unverified, StandardMode>,
) -> Result<t::TransactionData, String> {
    if tx.len() > MAX_OPS_PER_TX {
        return Err(format!("transaction has {} ops, past {MAX_OPS_PER_TX}", tx.len()));
    }
    let mut ops = Vec::with_capacity(tx.len());
    for (i, (op, proof)) in tx.op_refs_iter().zip(tx.op_proof_refs_iter()).enumerate() {
        ops.push(t::SignedOp {
            op: map_op_ref(op, &format!("transaction.ops[{i}]"))?,
            proof: map_proof_ref(proof),
        });
    }
    let fork_digest = tx
        .fork_digest()
        .ok_or_else(|| "transaction carries no fork_digest".to_owned())?;
    Ok(t::TransactionData {
        fork_digest: <[u8; 32]>::from(fork_digest),
        ops,
    })
}

pub fn map_block(
    block: &CoreBlock<NodeSignedOps<Unverified, StandardMode>>,
) -> Result<t::BlockData, String> {
    if block.uncle_headers().len() > MAX_UNCLES {
        return Err(format!(
            "block has {} uncles, past {MAX_UNCLES}",
            block.uncle_headers().len()
        ));
    }
    if block.transactions().len() > MAX_TRANSACTIONS {
        return Err(format!(
            "block has {} transactions, past {MAX_TRANSACTIONS}",
            block.transactions().len()
        ));
    }
    let uncles = block
        .uncle_headers()
        .iter()
        .map(|u| t::Uncle {
            header: map_header(u.header()),
            signature: t::Signature(u.signature().to_bytes()),
        })
        .collect();
    let mut transactions = Vec::with_capacity(block.transactions().len());
    for tx in block.transactions_iter() {
        transactions.push(map_transaction(tx)?);
    }
    Ok(t::BlockData {
        header: map_header(block.header()),
        signature: t::Signature(block.signature().to_bytes()),
        transactions,
        uncles,
    })
}

pub fn block_of(
    block: &CoreBlock<NodeSignedOps<Unverified, StandardMode>>,
) -> Result<t::BlockResponse_Ok, ReadError> {
    map_block(block)
        .map(|b| t::BlockResponse_Ok { block: b })
        .map_err(ReadError::unmapped)
}

pub fn transaction_of(
    tx: &NodeSignedOps<Unverified, StandardMode>,
) -> Result<t::TransactionResponse_Ok, ReadError> {
    map_transaction(tx)
        .map(|transaction| t::TransactionResponse_Ok { transaction })
        .map_err(ReadError::unmapped)
}

pub fn funded_of(resp: &WalletFundResponseBody) -> Result<t::WalletFundTxResponse_Ok, ReadError> {
    if resp.funded_tx.len() > MAX_OPS_PER_TX {
        return Err(ReadError::unmapped(format!(
            "funded_tx has {} ops, past {MAX_OPS_PER_TX}",
            resp.funded_tx.len()
        )));
    }
    let mut ops = Vec::with_capacity(resp.funded_tx.len());
    for (i, op) in resp.funded_tx.by_ref().into_iter().enumerate() {
        ops.push(
            map_op_ref(op, &format!("funded_tx.ops[{i}]")).map_err(ReadError::unmapped)?,
        );
    }
    let transfer_proof = resp
        .transfer_proof
        .as_ref()
        .map(|p| map_proof_ref(p.by_ref()));
    let fork_digest = resp
        .funded_tx
        .fork_digest()
        .ok_or_else(|| ReadError::unmapped("funded_tx carries no fork_digest"))?;
    Ok(t::WalletFundTxResponse_Ok {
        fork_digest: <[u8; 32]>::from(fork_digest),
        ops,
        tip: t::HeaderId(resp.tip.into()),
        transfer_proof,
    })
}

pub fn block_events_of(events: &CoreEvents) -> Result<t::BlockEventsResponse_Ok, ReadError> {
    if events.len() > MAX_LIST_ITEMS {
        return Err(ReadError::too_large(format!(
            "events: {} items, past {MAX_LIST_ITEMS}",
            events.len()
        )));
    }
    let mut out = Vec::with_capacity(events.len());
    for ev in events.iter() {
        let item = match ev {
            CoreEvent::Header(HeaderEvent::SdpNoteUnlocked {
                note_id,
                service_type,
                declaration_id,
            }) => t::BlockEventItem::BlockchainSdpNoteUnlocked(t::SdpNoteUnlocked {
                declaration_id: t::Hash(declaration_id.0),
                note_id: t::NoteId(fr_to_bytes(note_id.as_fr())),
                service_type: map_service_type(*service_type).map_err(ReadError::unmapped)?,
            }),
            CoreEvent::Header(HeaderEvent::SdpRewardDistributed { service_type, utxo }) => {
                t::BlockEventItem::BlockchainSdpRewardDistributed(t::SdpRewardDistributed {
                    service_type: map_service_type(*service_type).map_err(ReadError::unmapped)?,
                    utxo: map_utxo(utxo),
                })
            }
            CoreEvent::Tx(TxEvent {
                tx_hash,
                op_id,
                payload,
            }) => match payload {
                TxEventPayload::Deposit {
                    channel_id,
                    amount,
                    metadata,
                    notes,
                } => {
                    if notes.len() > MAX_NOTES {
                        return Err(ReadError::unmapped("deposit event notes past bound"));
                    }
                    t::BlockEventItem::BlockchainDeposit(t::Deposit {
                        amount: *amount,
                        channel_id: t::Hash((*channel_id).into()),
                        metadata: metadata.as_slice().to_vec(),
                        notes: notes
                            .iter()
                            .map(|n| t::DepositNote {
                                note_id: t::NoteId(fr_to_bytes(n.note_id.as_fr())),
                                public_key: t::Key(fr_to_bytes(n.pk.as_fr())),
                                value: n.value,
                            })
                            .collect(),
                        op_id: t::Hash(*op_id),
                        tx_hash: t::Hash(tx_hash.0),
                    })
                }
                TxEventPayload::LeaderRewardClaimed {
                    voucher_nullifier,
                    utxo,
                } => t::BlockEventItem::BlockchainLeaderRewardClaimed(t::LeaderRewardClaimed {
                    op_id: t::Hash(*op_id),
                    tx_hash: t::Hash(tx_hash.0),
                    utxo: map_utxo(utxo),
                    voucher_nullifier: t::Hash(fr_to_bytes(&(*voucher_nullifier).into())),
                }),
                TxEventPayload::PoWRewardClaimed {
                    pow_nullifier,
                    utxo,
                } => t::BlockEventItem::BlockchainPowRewardClaimed(t::PowRewardClaimed {
                    op_id: t::Hash(*op_id),
                    pow_nullifier: t::Hash(fr_to_bytes(pow_nullifier.as_fr())),
                    tx_hash: t::Hash(tx_hash.0),
                    utxo: map_utxo(utxo),
                }),
            },
        };
        out.push(item);
    }
    Ok(t::BlockEventsResponse_Ok { events: out })
}

pub fn channel_state_of(state: &CoreChannelState) -> Result<t::ChannelStateResponse_Ok, ReadError> {
    let accredited_keys: Vec<t::Key> = state
        .accredited_keys
        .iter()
        .map(|k| t::Key(k.to_bytes()))
        .collect();
    if accredited_keys.is_empty() {
        return Err(ReadError::unmapped("channel state.accredited_keys is empty"));
    }
    Ok(t::ChannelStateResponse_Ok {
        accredited_keys,
        config_tip_hash: t::Hash(state.config_tip_hash.into()),
        configuration_threshold: state.configuration_threshold,
        posting_timeframe: u32::from(state.posting_timeframe.clone()),
        posting_timeout: u32::from(state.posting_timeout.clone()),
        tip_message: t::Hash(state.tip_message.into()),
        tip_sequencer: state.tip_sequencer,
        tip_sequencer_starting_slot: u64::from(state.tip_sequencer_starting_slot),
        tip_slot: u64::from(state.tip_slot),
        transfer_threshold: state.transfer_threshold,
    })
}

fn map_peer_id(peer: &PeerId, what: &str) -> Result<t::PeerId, ReadError> {
    let s = peer.to_string();
    let bt = BoundedText::<1, 128>::new(s)
        .map_err(|_| ReadError::unmapped(format!("{what} is not valid peer id")))?;
    Ok(t::PeerId(bt))
}

pub fn blend_info_of(
    info: Option<&BlendNetworkInfo<PeerId>>,
) -> Result<t::BlendInfoResponse_Ok, ReadError> {
    let Some(info) = info else {
        return Err(ReadError::refused(
            "blend info: null",
            "library-error",
            "the node's Blend service did not answer",
        ));
    };
    let node_id = map_peer_id(&info.node_id, "blend info.node_id")?;
    let core = match &info.core_info {
        None => None,
        Some(c) => {
            if c.current_epoch_peers.len() > MAX_LIST_ITEMS {
                return Err(ReadError::too_large("blend info current_epoch_peers"));
            }
            let mut current_epoch_peers = Vec::with_capacity(c.current_epoch_peers.len());
            for (i, (peer, healthy)) in c.current_epoch_peers.iter().enumerate() {
                current_epoch_peers.push(t::BlendPeer {
                    healthy: *healthy,
                    peer_id: map_peer_id(peer, &format!("blend info.current_epoch_peers[{i}]"))?,
                });
            }
            current_epoch_peers.sort_by(|a, b| a.peer_id.0.as_str().cmp(b.peer_id.0.as_str()));
            let old_epoch_peers = match &c.old_epoch_peers {
                None => None,
                Some(old) => {
                    if old.len() > MAX_LIST_ITEMS {
                        return Err(ReadError::too_large("blend info old_epoch_peers"));
                    }
                    let mut peers = Vec::with_capacity(old.len());
                    for (i, peer) in old.iter().enumerate() {
                        peers.push(map_peer_id(peer, &format!("blend info.old_epoch_peers[{i}]"))?);
                    }
                    Some(peers)
                }
            };
            Some(t::BlendCoreInfo {
                current_epoch_peers,
                old_epoch_peers,
            })
        }
    };
    Ok(t::BlendInfoResponse_Ok { core, node_id })
}

pub fn map_processed_block<State: VerificationState>(
    ev: &lb_api_service::http::mantle::BlockWithChainState<SignedOps<State, StandardMode>>,
) -> (t::ChainProgressEvent, t::NewBlockEvent) {
    let header = ev.block.header();
    let header_id: [u8; 32] = header.id().into();
    let parent_id: [u8; 32] = header.parent().into();
    let slot = u64::from(header.slot());
    let transactions: Vec<t::Hash> = ev
        .block
        .transactions_iter()
        .map(|tx| t::Hash(tx.hash().0))
        .collect();
    let progress = t::ChainProgressEvent {
        header_id: t::HeaderId(header_id),
        lib: t::HeaderId(ev.lib.into()),
        lib_slot: u64::from(ev.lib_slot),
        parent_id: t::HeaderId(parent_id),
        slot,
        tip: t::HeaderId(ev.tip.into()),
        tip_slot: u64::from(ev.tip_slot),
        transactions: transactions.len() as u32,
    };
    let new_block = t::NewBlockEvent {
        header_id: t::HeaderId(header_id),
        parent_id: t::HeaderId(parent_id),
        slot,
        transactions,
    };
    (progress, new_block)
}

pub fn map_lib_block(info: &LibBlockInfo) -> t::LibEvent {
    t::LibEvent {
        header_id: t::HeaderId(info.header_id.into()),
        height: info.height,
    }
}

// --- Contract -> core builders (direct, zero JSON) -----------------------------------

fn parse_fr(bytes: &[u8; 32], what: &str) -> Result<lb_groth16::Fr, String> {
    fr_from_bytes(bytes).map_err(|e| format!("{what}: invalid field element: {e:?}"))
}

fn parse_zk_pk(k: &t::Key, what: &str) -> Result<ZkPublicKey, String> {
    parse_fr(&k.0, what).map(ZkPublicKey::new)
}

fn parse_note_id(n: &t::NoteId, what: &str) -> Result<CoreNoteId, String> {
    parse_fr(&n.0, what).map(CoreNoteId)
}

fn parse_ed_pk(k: &t::Key, what: &str) -> Result<Ed25519PublicKey, String> {
    Ed25519PublicKey::from_bytes(&k.0).map_err(|e| format!("{what}: invalid Ed25519 key: {e}"))
}

fn to_core_inputs(ids: &[t::NoteId], what: &str) -> Result<Inputs, String> {
    let mut out = Vec::with_capacity(ids.len());
    for (i, n) in ids.iter().enumerate() {
        out.push(parse_note_id(n, &format!("{what}[{i}]"))?);
    }
    Inputs::try_new(out).map_err(|e| format!("{what}: {e:?}"))
}

fn to_core_outputs(notes: &[t::Note], what: &str) -> Result<Outputs, String> {
    let mut out = Vec::with_capacity(notes.len());
    for (i, n) in notes.iter().enumerate() {
        out.push(CoreNote::new(
            n.value,
            parse_zk_pk(&n.public_key, &format!("{what}[{i}].pk"))?,
        ));
    }
    Outputs::try_new(out).map_err(|e| format!("{what}: {e:?}"))
}

pub fn to_core_op(op: &t::Op) -> Result<CoreOp, String> {
    match op {
        t::Op::BlockchainTransferOp(o) => Ok(CoreOp::Transfer(TransferOp {
            inputs: to_core_inputs(&o.inputs, "transfer.inputs")?,
            outputs: to_core_outputs(&o.outputs, "transfer.outputs")?,
        })),
        t::Op::BlockchainChannelConfigOp(o) => {
            let mut keys = Vec::with_capacity(o.keys.len());
            for (i, k) in o.keys.iter().enumerate() {
                keys.push(parse_ed_pk(k, &format!("channel_config.keys[{i}]"))?);
            }
            let verified_keys = VerifiedChannelKeys::try_from(keys)
                .map_err(|e| format!("channel_config.keys: {e:?}"))?;
            let cfg_thr = NonZero::new(o.configuration_threshold)
                .ok_or_else(|| "channel_config.configuration_threshold is 0".to_owned())?;
            let tx_thr = NonZero::new(o.transfer_threshold)
                .ok_or_else(|| "channel_config.transfer_threshold is 0".to_owned())?;
            let op = ChannelConfigOp::new(
                ChannelId::from(o.channel_id.0),
                MsgId::from(o.parent.0),
                verified_keys,
                SlotTimeframe::from(o.posting_timeframe),
                SlotTimeout::from(o.posting_timeout),
                cfg_thr,
                tx_thr,
            )
            .map_err(|e| format!("channel_config: {e}"))?;
            Ok(CoreOp::ChannelConfig(op))
        }
        t::Op::BlockchainChannelInscribeOp(o) => {
            let inscription = Inscription::try_new(o.inscription.clone(), u32::MAX)
                .map_err(|e| format!("channel_inscribe.inscription: {e:?}"))?;
            let signer = UnverifiedEd25519PublicKey::from_bytes(&o.signer.0)
                .map_err(|e| format!("channel_inscribe.signer: {e}"))?;
            Ok(CoreOp::ChannelInscribe(InscriptionOp {
                channel_id: ChannelId::from(o.channel_id.0),
                inscription,
                parent: MsgId::from(o.parent.0),
                signer,
            }))
        }
        t::Op::BlockchainChannelDepositOp(o) => {
            let metadata = Metadata::try_new(o.metadata.clone(), u32::MAX)
                .map_err(|e| format!("channel_deposit.metadata: {e:?}"))?;
            Ok(CoreOp::ChannelDeposit(DepositOp {
                channel_id: ChannelId::from(o.channel_id.0),
                inputs: to_core_inputs(&o.inputs, "channel_deposit.inputs")?,
                metadata,
            }))
        }
        t::Op::BlockchainChannelWithdrawOp(o) => Ok(CoreOp::ChannelWithdraw(ChannelWithdrawOp {
            channel_id: ChannelId::from(o.channel_id.0),
            inputs: to_core_inputs(&o.inputs, "channel_withdraw.inputs")?,
        })),
        t::Op::BlockchainChannelTransferOp(o) => Ok(CoreOp::ChannelTransfer(ChannelTransferOp {
            channel_id: ChannelId::from(o.channel_id.0),
            inputs: to_core_inputs(&o.inputs, "channel_transfer.inputs")?,
            outputs: to_core_outputs(&o.outputs, "channel_transfer.outputs")?,
        })),
        t::Op::BlockchainSdpDeclareOp(o) => {
            let mut loc_set = Vec::with_capacity(o.locators.len());
            for (i, l) in o.locators.iter().enumerate() {
                let loc = l
                    .as_str()
                    .parse::<Locator>()
                    .map_err(|e| format!("sdp_declare.locators[{i}]: {e}"))?;
                loc_set.push(loc);
            }
            let locators = Locators::try_from_iter(loc_set)
                .map_err(|e| format!("sdp_declare.locators: {e:?}"))?;
            Ok(CoreOp::SDPDeclare(SDPDeclareOp {
                service_type: ServiceType::BlendNetwork,
                locators,
                provider_id: ProviderId(parse_ed_pk(&o.provider_id, "sdp_declare.provider_id")?),
                zk_id: parse_zk_pk(&o.zk_id, "sdp_declare.zk_id")?,
                service_note_id: parse_note_id(&o.service_note_id, "sdp_declare.service_note_id")?,
            }))
        }
        t::Op::BlockchainSdpWithdrawOp(o) => Ok(CoreOp::SDPWithdraw(SDPWithdrawOp::new(
            DeclarationId(o.declaration_id.0),
            Nonce::from(o.nonce),
        ))),
        t::Op::BlockchainSdpActiveOp(o) => {
            let a = &o.activity;
            let mut poq_bytes = [0u8; PROOF_OF_QUOTA_SIZE];
            poq_bytes[..32].copy_from_slice(&a.key_nullifier.0);
            poq_bytes[32..160].copy_from_slice(&groth16_to_bytes(&a.quota_proof));
            let proof_of_quota = ProofOfQuota::try_from(poq_bytes)
                .map_err(|e| format!("sdp_active.proof_of_quota: {e}"))?;
            let proof_of_selection = ProofOfSelection::try_from(a.selection_randomness.0)
                .map_err(|e| format!("sdp_active.proof_of_selection: {e}"))?;
            let signing_key = parse_ed_pk(&a.signing_key, "sdp_active.signing_key")?;
            let activity_proof = ActivityProof {
                epoch: a.epoch.into(),
                signing_key,
                proof_of_quota,
                proof_of_selection,
            };
            Ok(CoreOp::SDPActive(SDPActiveOp {
                declaration_id: DeclarationId(o.declaration_id.0),
                nonce: Nonce::from(o.nonce),
                metadata: ActivityMetadata::Blend(Box::new(activity_proof)),
            }))
        }
        t::Op::BlockchainLeaderClaimOp(o) => Ok(CoreOp::LeaderClaim(LeaderClaimOp {
            rewards_root: RewardsRoot::from(parse_fr(
                &o.rewards_root.0,
                "leader_claim.rewards_root",
            )?),
            voucher_nullifier: VoucherNullifier::from(parse_fr(
                &o.voucher_nullifier.0,
                "leader_claim.voucher_nullifier",
            )?),
            pk: parse_zk_pk(&o.public_key, "leader_claim.public_key")?,
        })),
        t::Op::BlockchainPowClaimOp(o) => Ok(CoreOp::ClaimPowReward(ClaimPowRewardOp {
            epoch_nonce: parse_fr(&o.epoch_nonce.0, "pow_claim.epoch_nonce")?,
            block_hash: o.block_hash.0,
            public_key: parse_zk_pk(&o.public_key, "pow_claim.public_key")?,
        })),
    }
}

pub fn to_core_proof(p: &t::OpProof) -> Result<CoreOpProof, String> {
    match p {
        t::OpProof::BlockchainEd25519Proof(x) => Ok(CoreOpProof::Ed25519Sig(
            Ed25519Signature::from_bytes(&x.signature.0),
        )),
        t::OpProof::BlockchainZkProof(x) => Ok(CoreOpProof::ZkSig(ZkSignature::from(
            groth16_to_bytes(&x.signature),
        ))),
        t::OpProof::BlockchainZkAndEd25519Proof(z) => {
            Ok(CoreOpProof::ZkAndEd25519Sigs(ZkAndEd25519Proof::new(
                ZkSignature::from(groth16_to_bytes(&z.zk_signature)),
                Ed25519Signature::from_bytes(&z.ed25519_signature.0),
            )))
        }
        t::OpProof::BlockchainLeaderClaimProof(x) => {
            Ok(CoreOpProof::PoC(Groth16LeaderClaimProof::from(x.proof)))
        }
        t::OpProof::BlockchainChannelMultiSigProof(x) => {
            let mut map = BTreeMap::new();
            for s in &x.signatures {
                let sig = Ed25519Signature::from_bytes(&s.signature.0);
                if map.insert(s.key_index, sig).is_some() {
                    return Err(format!("duplicate channel signature index {}", s.key_index));
                }
            }
            let sigs = IndexedSignatures::try_from(map)
                .map_err(|e| format!("channel_multi_sig_proof: {e:?}"))?;
            Ok(CoreOpProof::ChannelMultiSigProof(ChannelMultiSigProof::new(
                sigs,
            )))
        }
        t::OpProof::BlockchainNoProof(_) => Ok(CoreOpProof::None(NoOpProof)),
    }
}

pub fn to_core_transaction(
    tx: &t::TransactionData,
) -> Result<NodeSignedOps<Unverified, StandardMode>, String> {
    let mut ops_vec = Vec::with_capacity(tx.ops.len());
    let mut proofs_vec = Vec::with_capacity(tx.ops.len());
    for s in &tx.ops {
        ops_vec.push(to_core_op(&s.op)?);
        proofs_vec.push(to_core_proof(&s.proof)?);
    }
    let ops_list = TxList::try_from(ops_vec).map_err(|e| format!("tx ops: {e:?}"))?;
    let proofs_list = OpProofs::try_from(proofs_vec).map_err(|e| format!("tx proofs: {e:?}"))?;
    let ops = Ops::new(ForkDigest::new(tx.fork_digest), ops_list);
    SignedOps::from_parts(ops, proofs_list).map_err(|e| format!("signed tx: {e}"))
}

pub fn to_fund_request(req: &t::WalletFundTxRequest) -> Result<WalletFundRequestBody, String> {
    let mut ops = Vec::with_capacity(req.ops.len());
    for op in &req.ops {
        ops.push(to_core_op(op)?);
    }
    let tx_builder = MantleTxBuilder::new()
        .extend_ops(ops)
        .map_err(|e| format!("tx_builder: {e}"))?;
    let change_public_key = parse_zk_pk(&req.change_public_key, "change_public_key")?;
    let mut funding_public_keys = Vec::with_capacity(req.funding_public_keys.len());
    for (i, k) in req.funding_public_keys.iter().enumerate() {
        funding_public_keys.push(parse_zk_pk(k, &format!("funding_public_keys[{i}]"))?);
    }
    Ok(WalletFundRequestBody {
        tip: req.tip.as_ref().map(|h| CoreHeaderId::from(h.0)),
        tx_builder,
        change_public_key,
        funding_public_keys,
        max_tx_fee: GasCost::new(req.max_tx_fee),
        priority_fee_percent: req.priority_fee_percent.unwrap_or(0),
    })
}

// --- `blocks` paging (§4.2) ----------------------------------------------------------

#[derive(Clone, Debug)]
pub struct WindowEntry {
    pub entry: t::BlocksEntry,
    pub slot: u64,
    pub size: usize,
    pub why: String,
}

#[derive(Clone, Debug)]
pub struct BlocksWindow {
    pub entries: Vec<WindowEntry>,
    pub total_bytes: usize,
}

pub fn blocks_window_of(
    blocks: &[CoreBlock<NodeSignedOps<Unverified, StandardMode>>],
) -> Result<BlocksWindow, ReadError> {
    if blocks.len() > MAX_LIST_ITEMS {
        return Err(ReadError::too_large(format!(
            "blocks: {} items, past {MAX_LIST_ITEMS}",
            blocks.len()
        )));
    }
    let mut entries = Vec::with_capacity(blocks.len());
    let mut prior: Option<u64> = None;
    let mut total_bytes = 0usize;
    for b in blocks {
        let (slot, entry, why) = match map_block(b) {
            Ok(blk) => {
                let s = blk.header.slot;
                (
                    s,
                    t::BlocksEntry::Block(t::BlocksEntry_Block { block: blk }),
                    String::new(),
                )
            }
            Err(err_why) => {
                let s = u64::from(b.header().slot());
                (
                    s,
                    t::BlocksEntry::Unmapped(t::BlocksEntry_Unmapped { slot: s }),
                    err_why,
                )
            }
        };
        if let Some(p) = prior {
            if slot <= p {
                return Err(ReadError::unmapped(format!(
                    "blocks: slot {slot} after {p}"
                )));
            }
        }
        prior = Some(slot);
        let mut enc = Vec::new();
        entry.encode(&mut enc);
        total_bytes += enc.len();
        entries.push(WindowEntry {
            entry,
            slot,
            size: enc.len(),
            why,
        });
    }
    Ok(BlocksWindow {
        entries,
        total_bytes,
    })
}

#[derive(Clone, Debug)]
pub struct WindowRefusal {
    pub too_large: bool,
    pub code: String,
    pub reason: String,
}

#[derive(Clone, Debug)]
pub struct BlocksPager {
    at: u64,
    last: u64,
    window: u64,
    whole: bool,
    used: usize,
    budget: usize,
    pub calls: usize,
    finished: bool,
    stopped: bool,
    pub failed: bool,
    pub fail_code: String,
    pub fail_reason: String,
    page: t::BlocksResponse_Ok,
    pub unmapped: Vec<String>,
}

impl BlocksPager {
    pub fn new(from_slot: u64, to_slot: u64, lib_slot: u64, height: u64, budget: usize) -> Self {
        let last = to_slot.min(lib_slot);
        Self {
            at: from_slot,
            last,
            window: BLOCKS_WINDOW_FIRST,
            whole: height < BLOCKS_PER_WINDOW,
            used: 0,
            budget,
            calls: 0,
            finished: from_slot > last,
            stopped: false,
            failed: false,
            fail_code: String::new(),
            fail_reason: String::new(),
            page: t::BlocksResponse_Ok {
                blocks: Vec::new(),
                lib_slot,
                next_slot: None,
            },
            unmapped: Vec::new(),
        }
    }

    pub fn pending(&self) -> bool {
        !(self.finished || self.stopped || self.failed) && self.calls < BLOCKS_CALLS
    }

    pub fn span(&self) -> (u64, u64) {
        if self.whole || self.last.saturating_sub(self.at) <= self.window - 1 {
            (self.at, self.last)
        } else {
            (self.at, self.at + (self.window - 1))
        }
    }

    pub fn feed(&mut self, w: Result<BlocksWindow, WindowRefusal>) {
        let (lo, hi) = self.span();
        self.calls += 1;
        let win = match w {
            Ok(win) => win,
            Err(refusal) => {
                if refusal.too_large && (self.whole || self.window > 1) {
                    let width = if self.whole {
                        (hi - lo).min(BLOCKS_PER_WINDOW - 1) + 1
                    } else {
                        self.window
                    };
                    self.whole = false;
                    self.window = (width / 2).max(1);
                    return;
                }
                if !self.page.blocks.is_empty() {
                    self.stopped = true;
                    return;
                }
                self.failed = true;
                self.fail_code = refusal.code;
                self.fail_reason = refusal.reason;
                return;
            }
        };
        let entry_count = win.entries.len();
        let total_bytes = win.total_bytes;
        for e in win.entries {
            if e.slot < lo || e.slot > hi {
                self.failed = true;
                self.fail_code = "unmapped".into();
                self.fail_reason = "the node answered what the module cannot represent".into();
                self.unmapped.push(format!(
                    "blocks: slot {} outside the window {lo}..{hi}",
                    e.slot
                ));
                self.page.blocks.clear();
                return;
            }
            if !self.page.blocks.is_empty() && self.used + e.size > self.budget {
                self.page.next_slot = Some(e.slot);
                self.stopped = true;
                return;
            }
            if !e.why.is_empty() {
                self.unmapped.push(e.why);
            }
            self.used += e.size;
            self.page.blocks.push(e.entry);
        }
        if hi == self.last {
            self.finished = true;
            return;
        }
        self.at = hi + 1;
        if self.whole {
            return;
        }
        if entry_count == 0 || total_bytes < BLOCKS_BUDGET / 8 {
            self.window = (self.window * 2).min(BLOCKS_PER_WINDOW);
        }
    }

    pub fn answer(mut self) -> t::BlocksResponse_Ok {
        if !self.finished && self.page.next_slot.is_none() {
            self.page.next_slot = Some(self.at);
        }
        self.page
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WalletMiss {
    Empty,
    Foreign,
}

pub fn wallet_miss(known: &[t::Key], address: &t::Key) -> WalletMiss {
    if known.iter().any(|k| k == address) {
        WalletMiss::Empty
    } else {
        WalletMiss::Foreign
    }
}
