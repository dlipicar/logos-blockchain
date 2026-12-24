//! Unit tests of the two public interfaces: `public.rs` and `sending.rs`, on
//! the built-in deployment's rules and with real signatures.

use std::cell::RefCell;
use std::sync::LazyLock;
use std::time::{Duration, Instant};

use lb_binary_codec::canonical::{BinaryDecode as _, BinaryEncode as _};
use lb_core::proofs::leader_claim_proof::Groth16LeaderClaimProof;
use lb_core::{
    events::{DepositNote, Event, Events, HeaderEvent, TxEvent, TxEventPayload},
    header::HeaderId,
    mantle::{
        Note, NoteId, Op, OpProof, SignedOps, Utxo,
        ledger::{
            Inputs, Outputs,
            verification_mode::{GenesisMode, StandardMode},
        },
        ops::{
            NoOpProof, OpId as _, OpRef,
            channel::deposit::{DepositOp, Metadata},
            leader_claim::LeaderClaimOp,
            pow::ClaimPowRewardOp,
            transfer::TransferOp,
        },
        traits::{GenesisTx as _, Hashable as _, MantleTx as _},
        transactions::{OpProofs, Ops, TxDecodeContext, TxHash, TxList, states::Unverified},
    },
};
use lb_cryptarchia_engine::{Slot, UncleSlots};
use lb_groth16::Fr;
use lb_key_management_system_keys::keys::ZkKey;
use lb_ledger::{
    LedgerState,
    config::{EraScheduledConfig, config_for_slot},
};
use lb_node::config::{DeploymentSettings, cryptarchia::ServiceConfig};
use lb_services_utils::overwatch::RecoveryData;

use crate::generated::blockchain_module_types::blockchain_public_read as r;
use crate::generated::blockchain_module_types::blockchain_public_send as s;
use crate::node;
use crate::public::{
    self, EffectsPage, OPERATION_KINDS, block_effects, encoded_size, kind_of, operation_gas,
};
use crate::sending::{
    self, Desk, MAX_SEND_SIZE, NoJudgement, Refusal, SendAnswer, SendLimits, Verdict,
};

type SignedTx = SignedOps<Unverified, StandardMode>;

const VALUE: u64 = 1_000_000_000_000;
const FEE: u64 = 1_000_000_000;

static DEPLOYMENT: LazyLock<DeploymentSettings> = LazyLock::new(DeploymentSettings::default);

/// The rules of the deployment's last era, for all of its eras.
static RULES: LazyLock<EraScheduledConfig> = LazyLock::new(|| {
    let user = serde_json::from_value(serde_json::json!({
        "leader": { "wallet": { "funding_pk": key(1).to_public_key() } }
    }))
    .expect("the chain's settings");
    let (_, leader) = ServiceConfig { user }.into_cryptarchia_services_settings(
        DEPLOYMENT.era_schedule(),
        DEPLOYMENT.genesis_block(),
        &RecoveryData::default(),
    );
    let last = leader
        .era_schedule
        .iter()
        .next_back()
        .expect("an era")
        .parameters
        .clone();
    leader.era_schedule.map(|_| last.clone())
});

fn key(n: u64) -> ZkKey {
    ZkKey::new(Fr::from(n))
}

fn utxo(n: u8, owner: &ZkKey) -> Utxo {
    Utxo::new([n; 32], 0, Note::new(VALUE, owner.to_public_key()))
}

fn ledger(utxos: &[Utxo]) -> LedgerState {
    LedgerState::from_utxos(
        utxos.iter().copied(),
        config_for_slot(&RULES, 0.into()),
        0,
        &DEPLOYMENT
            .genesis_block()
            .genesis_tx()
            .genesis_parameters()
            .consensus_excluded_keys,
    )
}

fn fork_digest() -> Option<lb_core::era::ForkDigest> {
    DEPLOYMENT
        .era_schedule()
        .iter()
        .next_back()
        .expect("an era")
        .parameters
        .tx_fork_digest()
}

fn payments(
    digest: Option<lb_core::era::ForkDigest>,
    parts: &[(&[NoteId], &[Note])],
    signer: &ZkKey,
) -> SignedTx {
    let ops: Vec<Op> = parts
        .iter()
        .map(|(inputs, outputs)| {
            Op::Transfer(TransferOp::new(
                Inputs::try_new(inputs.to_vec()).expect("inputs"),
                Outputs::try_new(outputs.to_vec()).expect("outputs"),
            ))
        })
        .collect();
    let count = ops.len();
    let ops = Ops::new(digest, TxList::try_from(ops).expect("operations"));
    let hash = ops.hash().to_fr();
    let proofs = (0..count)
        .map(|_| {
            OpProof::ZkSig(ZkKey::multi_sign(std::slice::from_ref(signer), &hash).expect("sign"))
        })
        .collect::<Vec<_>>();
    SignedOps::from_parts(ops, OpProofs::try_from(proofs).expect("proofs")).expect("a transaction")
}

/// A payment of the whole note to key `to`, less `fee`.
fn payment(from: &Utxo, owner: &ZkKey, to: u64, fee: u64) -> SignedTx {
    payments(
        fork_digest(),
        &[(
            &[from.id()],
            &[Note::new(VALUE - fee, key(to).to_public_key())],
        )],
        owner,
    )
}

fn limits() -> SendLimits {
    SendLimits {
        kinds: vec!["transfer"],
        max_size: 10_000,
        max_operations: 2,
        max_waiting: 10,
        proofs_per_second: 100,
    }
}

fn desk_at(tip: u8, ledger: LedgerState) -> Desk {
    let mut desk = Desk::default();
    desk.move_to(HeaderId::from([tip; 32]), ledger, &RULES, |_| true);
    desk
}

fn check(desk: &mut Desk, limits: &SendLimits, bytes: &[u8], now: Instant) -> Verdict {
    desk.check(limits, &RULES, bytes, now, |why| {
        println!("refused by {why}")
    })
}

fn answer(desk: &mut Desk, limits: &SendLimits, bytes: &[u8]) -> SendAnswer {
    match check(desk, limits, bytes, Instant::now()) {
        Verdict::Answer(a) => a,
        Verdict::Pass(_) => panic!("the transaction passed"),
        Verdict::Again(_) => panic!("the transaction is handed on again"),
    }
}

fn pass(desk: &mut Desk, limits: &SendLimits, tx: &SignedTx) {
    match check(desk, limits, &tx.encode_to_vec(), Instant::now()) {
        Verdict::Pass(p) => {
            assert_eq!(p.hash, tx.hash());
            desk.keep(*p, Instant::now());
        }
        Verdict::Again(_) => panic!("the transaction is held"),
        Verdict::Answer(a) => panic!("the transaction did not pass: {a:?}"),
    }
}

const fn refused(why: Refusal) -> SendAnswer {
    SendAnswer::Refused(why)
}

// --- The operator's settings ---------------------------------------------------------

#[test]
fn send_settings_have_no_default_and_are_bounded() {
    let make = |kinds: &[&str], size, ops, waiting, proofs| {
        SendLimits::new(kinds.iter().copied(), size, ops, waiting, proofs)
    };
    let made = make(&["transfer", "pow-claim"], 100_000, 16, 100, 10)
        .expect("valid")
        .expect("offered");
    assert_eq!(made.kinds, ["transfer", "pow-claim"]);
    assert_eq!(
        make(&OPERATION_KINDS, 1, 1, 1, 1).unwrap().unwrap().kinds,
        OPERATION_KINDS
    );
    // No kinds: nothing is offered, though the rest must still be sound.
    assert_eq!(make(&[], 1, 1, 1, 1), Ok(None));
    for (what, bad) in [
        ("an unknown kind", make(&["service-reward"], 1, 1, 1, 1)),
        ("a kind twice", make(&["transfer", "transfer"], 1, 1, 1, 1)),
        ("no bytes", make(&["transfer"], 0, 1, 1, 1)),
        (
            "too many bytes",
            make(&["transfer"], MAX_SEND_SIZE + 1, 1, 1, 1),
        ),
        ("no operations", make(&["transfer"], 1, 0, 1, 1)),
        ("too many operations", make(&["transfer"], 1, 256, 1, 1)),
        ("none waiting", make(&["transfer"], 1, 1, 0, 1)),
        ("too many waiting", make(&["transfer"], 1, 1, 4097, 1)),
        ("no proofs", make(&["transfer"], 1, 1, 1, 0)),
        ("too many proofs", make(&["transfer"], 1, 1, 1, 1001)),
        (
            "too much memory",
            make(&["transfer"], MAX_SEND_SIZE, 1, 129, 1),
        ),
        ("unsound without kinds", make(&[], 0, 1, 1, 1)),
    ] {
        assert!(bad.is_err(), "{what}");
    }
    assert!(make(&["transfer"], MAX_SEND_SIZE, 255, 128, 1000).is_ok());
}

#[test]
fn send_terms_without_an_offer_are_empty() {
    let s::SendTermsResponse::Ok(none) = sending::terms_of(None) else {
        panic!("terms always answer");
    };
    assert!(none.kinds.is_empty());
    let s::SendTermsResponse::Ok(some) = sending::terms_of(Some(&limits())) else {
        panic!("terms always answer");
    };
    assert_eq!(some.kinds.len(), 1);
    assert_eq!(some.kinds[0].0.as_str(), "transfer");
    assert_eq!((some.max_size, some.max_operations), (10_000, 2));
}

// --- What is taken -------------------------------------------------------------------

#[test]
fn a_payment_passes_and_is_taken_once() {
    let owner = key(7);
    let note = utxo(1, &owner);
    let mut desk = desk_at(1, ledger(&[note]));
    let tx = payment(&note, &owner, 8, FEE);
    let hash = tx.hash().0;
    pass(&mut desk, &limits(), &tx);
    assert_eq!(desk.waiting(), [tx.hash()]);

    // The same bytes again: taken, and nothing to pass on.
    let bytes = tx.encode_to_vec();
    assert_eq!(
        answer(&mut desk, &limits(), &bytes),
        SendAnswer::Submitted(hash)
    );
    // They cost no proof and no place either.
    let mut tight = limits();
    tight.max_waiting = 1;
    assert_eq!(
        answer(&mut desk, &tight, &bytes),
        SendAnswer::Submitted(hash)
    );

    // The same operations with another signature: checked, not passed on.
    let again = payment(&note, &owner, 8, FEE);
    assert_eq!(again.hash(), tx.hash());
    assert_ne!(
        again.encode_to_vec(),
        bytes,
        "the signature is not made at random"
    );
    // It takes no place, so a full queue does not turn it away.
    assert_eq!(
        answer(&mut desk, &tight, &again.encode_to_vec()),
        SendAnswer::Submitted(hash)
    );
    assert_eq!(desk.waiting().len(), 1);
    // With a signature that does not hold: refused, though the hash is held.
    let forged = payment(&note, &key(9), 8, FEE);
    assert_eq!(forged.hash(), tx.hash());
    assert_eq!(
        answer(&mut desk, &limits(), &forged.encode_to_vec()),
        refused(Refusal::BadSignature)
    );
}

#[test]
fn a_transaction_that_breaks_a_rule_is_refused_by_name() {
    let owner = key(7);
    let (a, b) = (utxo(1, &owner), utxo(2, &owner));
    let mut desk = desk_at(1, ledger(&[a, b]));
    let good = payment(&a, &owner, 8, FEE).encode_to_vec();
    let to = |v| Note::new(v, key(8).to_public_key());
    let l = limits();

    let mut longer = good.clone();
    longer.push(0);
    for bytes in [&[][..], &good[..good.len() - 1], &longer, &[0xff; 200]] {
        assert_eq!(answer(&mut desk, &l, bytes), refused(Refusal::Malformed));
    }

    let elsewhere = payments(
        Some([9u8; 32].into()),
        &[(&[a.id()], &[to(VALUE - FEE)])],
        &owner,
    );
    let unknown = payment(&utxo(3, &owner), &owner, 8, FEE);
    let free = payment(&a, &owner, 8, 0);
    let forged = payment(&a, &key(9), 8, FEE);
    let twice = payments(
        fork_digest(),
        &[(&[a.id()], &[to(VALUE - FEE)]), (&[a.id()], &[to(VALUE)])],
        &owner,
    );
    let three = payments(
        fork_digest(),
        &[
            (&[a.id()], &[to(VALUE - FEE)]),
            (&[b.id()], &[to(1)]),
            (&[utxo(3, &owner).id()], &[to(1)]),
        ],
        &owner,
    );
    for (what, tx, want) in [
        ("another fork", &elsewhere, Refusal::WrongFork),
        ("a note that is not there", &unknown, Refusal::UnknownNote),
        ("no fee", &free, Refusal::FeeTooLow),
        ("another's signature", &forged, Refusal::BadSignature),
        ("a note spent twice", &twice, Refusal::UnknownNote),
        ("three operations", &three, Refusal::TooLarge),
    ] {
        assert_eq!(
            answer(&mut desk, &l, &tx.encode_to_vec()),
            refused(want),
            "{what}"
        );
    }

    let mut small = limits();
    small.max_size = u32::try_from(good.len()).unwrap() - 1;
    assert_eq!(answer(&mut desk, &small, &good), refused(Refusal::TooLarge));
    small.max_size += 1;
    small.kinds = vec!["channel-inscribe"];
    assert_eq!(
        answer(&mut desk, &small, &good),
        refused(Refusal::KindRefused)
    );
    assert!(desk.waiting().is_empty(), "a refused transaction is kept");
}

#[test]
fn a_second_payment_of_a_waiting_note_is_a_conflict() {
    let owner = key(7);
    let (a, b) = (utxo(1, &owner), utxo(2, &owner));
    let mut desk = desk_at(1, ledger(&[a, b]));
    pass(&mut desk, &limits(), &payment(&a, &owner, 8, FEE));
    assert_eq!(
        answer(
            &mut desk,
            &limits(),
            &payment(&a, &owner, 9, FEE).encode_to_vec()
        ),
        refused(Refusal::Conflict)
    );
    pass(&mut desk, &limits(), &payment(&b, &owner, 8, FEE));
}

#[test]
fn a_note_made_by_a_waiting_payment_is_not_there_yet() {
    let owner = key(7);
    let a = utxo(1, &owner);
    let mut desk = desk_at(1, ledger(&[a]));
    let first = payment(&a, &owner, 7, FEE);
    pass(&mut desk, &limits(), &first);
    let made = first
        .op_refs_iter()
        .find_map(|op| match op {
            OpRef::Transfer(t) => t.utxos().next(),
            _ => None,
        })
        .expect("a note");
    let second = payments(
        fork_digest(),
        &[(&[made.id()], &[Note::new(1, key(8).to_public_key())])],
        &owner,
    );
    assert_eq!(
        answer(&mut desk, &limits(), &second.encode_to_vec()),
        refused(Refusal::UnknownNote)
    );
}

#[test]
fn the_provider_holds_no_more_and_checks_no_faster_than_it_says() {
    let owner = key(7);
    let (a, b) = (utxo(1, &owner), utxo(2, &owner));
    let mut desk = desk_at(1, ledger(&[a, b]));
    let mut l = limits();
    l.proofs_per_second = 1;
    let start = Instant::now();
    let forged = payment(&a, &key(9), 8, FEE).encode_to_vec();
    let good = payment(&a, &owner, 8, FEE).encode_to_vec();
    assert!(matches!(
        check(&mut desk, &l, &forged, start),
        Verdict::Answer(SendAnswer::Refused(Refusal::BadSignature))
    ));
    let soon = start + Duration::from_millis(500);
    assert!(matches!(
        check(&mut desk, &l, &good, soon),
        Verdict::Answer(SendAnswer::Unavailable(NoJudgement::Busy))
    ));
    let later = start + Duration::from_millis(1100);
    let Verdict::Pass(p) = check(&mut desk, &l, &good, later) else {
        panic!("a second later there is room for a proof");
    };
    desk.keep(*p, later);

    l.proofs_per_second = 100;
    l.max_waiting = 1;
    let next = payment(&b, &owner, 8, FEE).encode_to_vec();
    assert_eq!(
        answer(&mut desk, &l, &next),
        SendAnswer::Unavailable(NoJudgement::QueueFull)
    );
}

/// The node's list would refuse it too, but only after the proofs.
#[test]
fn a_transaction_no_block_has_room_for_is_refused_before_its_proofs() {
    let owner = key(7);
    let a = utxo(1, &owner);
    let mut desk = desk_at(1, ledger(&[a]));
    let bytes = payment(&a, &owner, 8, FEE).encode_to_vec();
    let small = |most: usize| {
        RULES.map(|era| {
            let mut c = era.parameters.clone();
            c.max_transactions_size = u32::try_from(most).expect("a size");
            c
        })
    };
    let now = Instant::now();
    let verdict = desk.check(&limits(), &small(bytes.len() - 1), &bytes, now, |_| ());
    assert!(matches!(
        verdict,
        Verdict::Answer(SendAnswer::Refused(Refusal::NotValid))
    ));
    // What is no transaction keeps its own code, whatever its size.
    let more = [bytes.as_slice(), &[0]].concat();
    let verdict = desk.check(&limits(), &small(bytes.len() - 1), &more, now, |_| ());
    assert!(matches!(
        verdict,
        Verdict::Answer(SendAnswer::Refused(Refusal::Malformed))
    ));
    let verdict = desk.check(&limits(), &small(bytes.len()), &bytes, now, |_| ());
    assert!(matches!(verdict, Verdict::Pass(_)));
}

/// Whatever bytes a stranger chooses, there is an answer. A panic would end
/// this test. Every byte is changed in two ways and every length is cut; what
/// still decodes goes on to the static checks and the ledger, and as far as
/// the number of proofs allows to those.
#[test]
fn damaged_bytes_get_an_answer() {
    let owner = key(7);
    let (a, b) = (utxo(1, &owner), utxo(2, &owner));
    let mut desk = desk_at(1, ledger(&[a, b]));
    let mut l = limits();
    l.kinds = OPERATION_KINDS.to_vec();
    l.proofs_per_second = 20;
    let good = payment(&a, &owner, 8, FEE).encode_to_vec();
    let mut seen = std::collections::BTreeMap::new();
    let mut try_one = |bytes: &[u8]| {
        let code = match desk.check(&l, &RULES, bytes, Instant::now(), |_| ()) {
            Verdict::Answer(SendAnswer::Refused(why)) => why.code(),
            Verdict::Answer(SendAnswer::Unavailable(why)) => why.code(),
            Verdict::Answer(SendAnswer::Submitted(_)) | Verdict::Again(_) => "held",
            // Only a change of the operations' own meaning could pass, and
            // the signature covers that.
            Verdict::Pass(_) => panic!("damaged bytes passed"),
        };
        *seen.entry(code).or_insert(0) += 1;
    };
    for i in 0..good.len() {
        try_one(&good[..i]);
        for change in [0x01, 0xff] {
            let mut bad = good.clone();
            bad[i] ^= change;
            try_one(&bad);
        }
    }
    println!("damaged bytes: {seen:?}");
    assert!(seen.contains_key("malformed") && seen.contains_key("wrong-fork"));
}

/// The number is of proofs, not of transactions: a payment of two parts has
/// two, so the next waits until time has made up for both.
#[test]
fn a_transaction_counts_for_each_of_its_proofs() {
    let owner = key(7);
    let (a, b, c) = (utxo(1, &owner), utxo(2, &owner), utxo(3, &owner));
    let mut desk = desk_at(1, ledger(&[a, b, c]));
    let mut l = limits();
    l.proofs_per_second = 1;
    let start = Instant::now();
    let to = |v: u64| Note::new(v, key(8).to_public_key());
    let two = payments(
        fork_digest(),
        &[
            (&[a.id()], &[to(VALUE - FEE)]),
            (&[b.id()], &[to(VALUE - FEE)]),
        ],
        &owner,
    )
    .encode_to_vec();
    let Verdict::Pass(p) = check(&mut desk, &l, &two, start) else {
        panic!("the first may go over the number");
    };
    desk.keep(*p, start);
    let one = payment(&c, &owner, 8, FEE).encode_to_vec();
    assert!(matches!(
        check(&mut desk, &l, &one, start + Duration::from_millis(1500)),
        Verdict::Answer(SendAnswer::Unavailable(NoJudgement::Busy))
    ));
    assert!(matches!(
        check(&mut desk, &l, &one, start + Duration::from_millis(2100)),
        Verdict::Pass(_)
    ));
}

/// The library verifies a leader's claim among the static checks. So the
/// number has to hold before those, or one call has the node check as many
/// proofs as a transaction has operations.
#[test]
fn a_leaders_claim_counts_before_its_proof_is_checked() {
    let owner = key(7);
    let a = utxo(1, &owner);
    let mut desk = desk_at(1, ledger(&[a]));
    let mut l = limits();
    l.kinds.push("leader-claim");
    l.proofs_per_second = 1;
    let (_, proof) = Groth16LeaderClaimProof::decode(&[0; 128], &()).expect("a proof's bytes");
    let ops = Ops::new(
        fork_digest(),
        TxList::try_from(vec![Op::LeaderClaim(LeaderClaimOp {
            rewards_root: Fr::from(1u64).into(),
            voucher_nullifier: Fr::from(2u64).into(),
            pk: owner.to_public_key(),
        })])
        .expect("operations"),
    );
    let claim: SignedTx = SignedOps::from_parts(
        ops,
        OpProofs::try_from(vec![OpProof::PoC(proof)]).expect("proofs"),
    )
    .expect("a transaction");
    let claim = claim.encode_to_vec();
    let start = Instant::now();
    assert!(matches!(
        check(&mut desk, &l, &claim, start),
        Verdict::Answer(SendAnswer::Refused(Refusal::BadSignature))
    ));
    // It counted twice, as often as the library checks it.
    let not_yet = start + Duration::from_millis(1500);
    assert!(matches!(
        check(&mut desk, &l, &claim, not_yet),
        Verdict::Answer(SendAnswer::Unavailable(NoJudgement::Busy))
    ));
}

/// The node's list sends a transaction to the network when it is handed in.
/// So the same bytes after a while go to the node again, once in that time.
#[test]
fn the_same_bytes_are_handed_on_again_after_a_while() {
    let owner = key(7);
    let a = utxo(1, &owner);
    let mut desk = desk_at(1, ledger(&[a]));
    let tx = payment(&a, &owner, 8, FEE);
    let bytes = tx.encode_to_vec();
    let start = Instant::now();
    let Verdict::Pass(p) = check(&mut desk, &limits(), &bytes, start) else {
        panic!("it passes");
    };
    desk.keep(*p, start);
    let submitted =
        |v: &Verdict| matches!(v, Verdict::Answer(SendAnswer::Submitted(h)) if *h == tx.hash().0);
    let later = start + sending::HAND_ON_AGAIN;
    assert!(submitted(&check(
        &mut desk,
        &limits(),
        &bytes,
        later - Duration::from_millis(1)
    )));
    let Verdict::Again(again) = check(&mut desk, &limits(), &bytes, later) else {
        panic!("after a while it is handed on again");
    };
    assert_eq!(
        (again.0, again.1.encode_to_vec()),
        (tx.hash(), bytes.clone())
    );
    // A try that did not reach the node is not counted.
    assert!(matches!(
        check(&mut desk, &limits(), &bytes, later),
        Verdict::Again(_)
    ));
    desk.handed_again(&tx.hash(), later);
    // The next time after twice as long, and so on: each may cost a line in
    // the log.
    let next = later + 2 * sending::HAND_ON_AGAIN;
    assert!(submitted(&check(
        &mut desk,
        &limits(),
        &bytes,
        next - Duration::from_millis(1)
    )));
    let nine_hours = start + Duration::from_secs(9 * 3600);
    let mut at = next;
    let mut times = 1;
    while at < nine_hours {
        if matches!(check(&mut desk, &limits(), &bytes, at), Verdict::Again(_)) {
            desk.handed_again(&tx.hash(), at);
            times += 1;
        }
        at += Duration::from_secs(10);
    }
    assert_eq!(times, 9);
}

/// The node refuses one it took before: it is not held any more, and what
/// spends the same note is no conflict.
#[test]
fn one_the_node_refuses_later_is_let_go() {
    let owner = key(7);
    let a = utxo(1, &owner);
    let mut desk = desk_at(1, ledger(&[a]));
    let first = payment(&a, &owner, 8, FEE);
    pass(&mut desk, &limits(), &first);
    let tip = HeaderId::from([1; 32]);
    assert!(desk.is_at(tip));
    desk.let_go(&first.hash());
    assert!(desk.waiting().is_empty());
    assert!(!desk.is_at(tip), "the ledger is built again");
    // Until then nothing is judged: the old one still has the payment applied.
    let second = payment(&a, &owner, 9, FEE);
    assert_eq!(
        answer(&mut desk, &limits(), &second.encode_to_vec()),
        SendAnswer::Unavailable(NoJudgement::NotOnline)
    );
    desk.move_to(tip, ledger(&[a]), &RULES, |_| true);
    pass(&mut desk, &limits(), &second);
}

/// Two eras with the same rules, so that a transaction applies in both.
fn two_eras() -> EraScheduledConfig {
    let rules = config_for_slot(&RULES, 0.into());
    DeploymentSettings::testnet()
        .era_schedule()
        .map(|_| rules.clone())
}

/// Under other rules nothing is known of a proof that was checked, so the first
/// tip of another era drops what is held, also what would still apply there.
#[test]
fn the_first_tip_of_another_era_drops_what_is_held() {
    let owner = key(7);
    let a = utxo(1, &owner);
    let eras = two_eras();
    let second = eras.iter().nth(1).expect("a second era").first_slot;
    let bytes = payment(&a, &owner, 8, FEE).encode_to_vec();
    let zero = Fr::from(0u64);
    for (slot, stays) in [(Slot::from(u64::from(second) - 1), true), (second, false)] {
        let now = Instant::now();
        let mut desk = Desk::default();
        desk.move_to(HeaderId::from([1; 32]), ledger(&[a]), &eras, |_| true);
        let Verdict::Pass(p) = desk.check(&limits(), &eras, &bytes, now, |_| ()) else {
            panic!("it passes");
        };
        desk.keep(*p, now);
        let (next, _) = ledger(&[a])
            .try_apply_header::<HeaderId>(slot, &zero, zero.into(), &UncleSlots::default(), &eras)
            .expect("a block");
        desk.move_to(HeaderId::from([2; 32]), next, &eras, |_| true);
        assert_eq!(desk.waiting().len(), usize::from(stays));
        // Handed in again it is held, or checked in full.
        let verdict = desk.check(&limits(), &eras, &bytes, now, |_| ());
        assert_eq!(matches!(verdict, Verdict::Pass(_)), !stays);
    }
}

#[test]
fn a_fork_is_pending_until_a_block_has_its_rules() {
    let eras = two_eras();
    let second = eras.iter().nth(1).expect("a second era").first_slot;
    let before = Slot::from(u64::from(second) - 1);
    assert!(!sending::fork_pending(&eras, before, before));
    assert!(sending::fork_pending(&eras, before, second));
    assert!(!sending::fork_pending(&eras, second, second));
}

#[test]
fn a_new_tip_drops_what_no_longer_waits_or_fits() {
    let owner = key(7);
    let (a, b, c) = (utxo(1, &owner), utxo(2, &owner), utxo(3, &owner));
    let mut desk = desk_at(1, ledger(&[a, b, c]));
    let txs = [&a, &b, &c].map(|note| payment(note, &owner, 8, FEE));
    for tx in &txs {
        pass(&mut desk, &limits(), tx);
    }
    // At the next tip note a is spent, and the node no longer holds b's.
    let gone = txs[1].hash();
    let tip = HeaderId::from([2; 32]);
    assert!(!desk.is_at(tip));
    desk.move_to(tip, ledger(&[b, c]), &RULES, |hash| *hash != gone);
    assert!(desk.is_at(tip));
    assert_eq!(desk.waiting(), [txs[2].hash()]);
    // So b can be spent again, and c still cannot.
    assert_eq!(
        answer(
            &mut desk,
            &limits(),
            &payment(&c, &owner, 9, FEE).encode_to_vec()
        ),
        refused(Refusal::Conflict)
    );
    pass(&mut desk, &limits(), &payment(&b, &owner, 9, FEE));
}

#[test]
fn a_desk_without_a_tip_judges_nothing() {
    assert_eq!(
        answer(&mut Desk::default(), &limits(), &[]),
        SendAnswer::Unavailable(NoJudgement::NotOnline)
    );
}

#[test]
fn a_refusal_tells_none_of_the_librarys_words() {
    let owner = key(7);
    let words = RefCell::new(Vec::new());
    let mut desk = desk_at(1, ledger(&[]));
    let tx = payment(&utxo(3, &owner), &owner, 8, FEE).encode_to_vec();
    let Verdict::Answer(a) = desk.check(&limits(), &RULES, &tx, Instant::now(), |why| {
        words.borrow_mut().push(why.to_owned());
    }) else {
        panic!("an unknown note passed");
    };
    assert_eq!(words.borrow().len(), 1, "the log gets the library's words");
    let s::SendTransactionResponse::Refused(refusal) = sending::answer_of(a) else {
        panic!("not refused");
    };
    assert_eq!(refusal.code.0.as_str(), "unknown-note");
    assert_eq!(refusal.reason.0.as_str(), Refusal::UnknownNote.reason());
}

// --- Reading -------------------------------------------------------------------------

#[test]
fn a_payments_effects_are_its_notes() {
    let owner = key(7);
    let note = utxo(1, &owner);
    let tx = payment(&note, &owner, 8, FEE);
    let made = block_effects(
        [1; 32],
        [0; 32],
        5,
        std::iter::once((tx.hash().0, &tx)),
        &Events::new(),
    )
    .expect("effects");
    assert_eq!(
        (made.slot, made.header_id.0, made.parent_id.0),
        (5, [1; 32], [0; 32])
    );
    assert!(made.block.is_empty());
    let [t] = made.transactions.as_slice() else {
        panic!("one transaction");
    };
    assert_eq!(t.tx_hash.0, tx.hash().0);
    let [op] = t.operations.as_slice() else {
        panic!("one operation");
    };
    assert_eq!(op.kind.0.as_str(), "transfer");
    assert_eq!(op.spent.len(), 1);
    assert_eq!(op.made.len(), 1);
    assert_eq!(op.made[0].value, VALUE - FEE);
    // The note's id can be worked out from what the answer gives.
    let of = Utxo::new(
        op.op_id.as_ref().expect("an op_id").0,
        usize::try_from(op.made[0].output_index).unwrap(),
        Note::new(op.made[0].value, key(8).to_public_key()),
    );
    let there = tx
        .op_refs_iter()
        .find_map(|op| match op {
            OpRef::Transfer(t) => t.utxos().next(),
            _ => None,
        })
        .expect("a note");
    assert_eq!(of.id(), there.id());
}

#[test]
fn an_event_the_block_does_not_account_for_is_an_error() {
    let owner = key(7);
    let tx = payment(&utxo(1, &owner), &owner, 8, FEE);
    let stray: Events = std::iter::once(Event::from(TxEvent::new(
        tx.hash(),
        [3; 32],
        lb_core::events::TxEventPayload::PoWRewardClaimed {
            pow_nullifier: Fr::from(1u64).into(),
            utxo: utxo(4, &owner),
        },
    )))
    .collect();
    let got = block_effects(
        [1; 32],
        [0; 32],
        5,
        std::iter::once((tx.hash().0, &tx)),
        &stray,
    );
    assert!(got.is_err());
}

#[test]
fn rewards_and_unlocks_stand_with_the_block() {
    let owner = key(7);
    let service = serde_json::from_value(serde_json::json!("BN")).expect("a service");
    let reward = |n: u8, index| {
        HeaderEvent::SdpRewardDistributed {
            service_type: service,
            utxo: Utxo::new([n; 32], index, Note::new(5, owner.to_public_key())),
        }
        .into()
    };
    let events: Events = [reward(1, 0), reward(1, 1), reward(2, 0)]
        .into_iter()
        .collect::<Events>();
    let none: [([u8; 32], &SignedTx); 0] = [];
    let got = block_effects([1; 32], [0; 32], 5, none.into_iter(), &events).expect("effects");
    let sizes: Vec<_> = got
        .block
        .iter()
        .map(|e| (e.made.len(), e.op_id.as_ref().unwrap().0))
        .collect();
    assert_eq!(sizes, [(2, [1; 32]), (1, [2; 32])]);
    assert!(
        got.block
            .iter()
            .all(|e| e.kind.0.as_str() == "service-reward")
    );
}

#[test]
fn the_first_block_is_given_and_its_transaction_decodes() {
    // The testnet's first block pays out notes, the built-in deployment's none.
    let paid = [
        (&*DEPLOYMENT, false),
        (&DeploymentSettings::testnet(), true),
    ]
    .map(|(deployment, pays)| {
        let tx = deployment.genesis_block().genesis_tx();
        let made = block_effects(
            [1; 32],
            [0; 32],
            0,
            std::iter::once((tx.hash().0, tx)),
            &Events::new(),
        )
        .expect("effects");
        let ops = &made.transactions[0].operations;
        assert_eq!(ops.len(), tx.op_refs_iter().count());
        assert_eq!(ops[0].kind.0.as_str(), "transfer");
        assert!(ops[0].spent.is_empty());
        let Some(OpRef::Transfer(transfer)) = tx.op_refs_iter().next() else {
            panic!("the first operation is no transfer");
        };
        let outputs: Vec<u64> = transfer.utxos().map(|u| u.note.value).collect();
        let values: Vec<u64> = ops[0].made.iter().map(|n| n.value).collect();
        assert_eq!(values, outputs);
        assert_eq!(!values.is_empty(), pays);

        let bytes = node::public::genesis_bytes(tx).expect("bytes");
        let context = [
            TxDecodeContext::UNBOUNDED,
            TxDecodeContext::UNBOUNDED_LEGACY,
        ];
        let same = context.iter().any(|c| {
            SignedOps::<Unverified, GenesisMode>::decode(&bytes, c)
                .is_ok_and(|(rest, back)| rest.is_empty() && back.hash() == tx.hash())
        });
        assert!(same, "the bytes are not the first block's transaction");
        values.len()
    });
    println!("notes paid out by the first blocks: {paid:?}");
}

#[test]
fn an_answer_stops_at_its_budget_and_says_where_to_go_on() {
    let owner = key(7);
    let tx = payment(&utxo(1, &owner), &owner, 8, FEE);
    let block = |slot| {
        block_effects(
            [1; 32],
            [0; 32],
            slot,
            std::iter::once((tx.hash().0, &tx)),
            &Events::new(),
        )
        .expect("effects")
    };
    let one = encoded_size(&block(5));
    let mut page = EffectsPage::new(one * 2);
    assert!(page.push(block(5)) && page.push(block(6)));
    assert!(!page.push(block(9)));
    assert_eq!((page.blocks.len(), page.next_slot), (2, Some(9)));
    // A block larger than the budget is still given, alone.
    let mut small = EffectsPage::new(1);
    assert!(small.push(block(5)));
    assert!(!small.push(block(6)));
}

/// The answer for a block full of one transaction, over and over. A block's
/// transactions take at most `max_transactions_size` bytes; the frame an answer
/// travels in holds 16 MiB. `payload` gives one operation's id and event.
fn full_block(
    name: &str,
    tx: &SignedTx,
    payload: impl Fn(&OpRef<'_>) -> Option<([u8; 32], TxEventPayload)>,
) {
    let room = config_for_slot(&RULES, 0.into()).max_transactions_size as usize;
    let count = room / tx.encode_to_vec().len();
    // Told apart by their hashes, as in a real block.
    let hash = |i: usize| {
        let mut h = [0; 32];
        h[..8].copy_from_slice(&i.to_le_bytes());
        h
    };
    let events: Events = (0..count)
        .flat_map(|i| {
            tx.op_refs_iter()
                .filter_map(|op| payload(&op))
                .map(move |(id, p)| Event::Tx(TxEvent::new(TxHash(hash(i)), id, p)))
                .collect::<Vec<_>>()
        })
        .collect();
    let block = block_effects(
        [1; 32],
        [0; 32],
        u64::MAX,
        (0..count).map(|i| (hash(i), tx)),
        &events,
    )
    .expect("effects");
    let size = encoded_size(&block);
    let growth = size as f64 / (count * tx.encode_to_vec().len()) as f64;
    println!(
        "{name}: {count} transactions in {room} bytes, an answer of {size} ({growth:.2} times)"
    );
    assert!(growth < public::EFFECTS_GROWTH as f64);
    assert!(public::largest_block_fits(room as u64));
}

/// What grows most from the chain's encoding to an answer's: a deposit, whose
/// every input is told as spent and as made again; notes made; and mining
/// claims, which carry no proof.
#[test]
fn a_full_blocks_effects_fit_an_answer() {
    let owner = key(7);
    let notes = vec![Note::new(u64::MAX / 256, owner.to_public_key()); 255];
    let tx = payments(fork_digest(), &[(&[utxo(1, &owner).id()], &notes)], &owner);
    full_block("payments", &tx, |_| None);

    let inputs: Vec<NoteId> = (0..255).map(|i| utxo(i, &owner).id()).collect();
    let deposit = Op::ChannelDeposit(DepositOp {
        channel_id: [9; 32].into(),
        inputs: Inputs::try_new(inputs.clone()).expect("inputs"),
        metadata: Metadata::new_unchecked(Vec::new()),
    });
    let ops = Ops::new(
        fork_digest(),
        TxList::try_from(vec![deposit]).expect("operations"),
    );
    let sig = ZkKey::multi_sign(std::slice::from_ref(&owner), &ops.hash().to_fr()).expect("sign");
    let proofs = OpProofs::try_from(vec![OpProof::ZkSig(sig)]).expect("proofs");
    let tx: SignedTx = SignedOps::from_parts(ops, proofs).expect("a transaction");
    full_block("deposits", &tx, |op| {
        let OpRef::ChannelDeposit(deposit) = op else {
            return None;
        };
        let notes: Vec<DepositNote> = inputs
            .iter()
            .map(|id| DepositNote {
                note_id: *id,
                value: u64::MAX / 256,
                pk: owner.to_public_key(),
            })
            .collect();
        let event = TxEventPayload::Deposit {
            channel_id: [9; 32].into(),
            amount: u64::MAX / 2,
            metadata: Metadata::new_unchecked(Vec::new()),
            notes: notes.try_into().expect("255 notes"),
        };
        Some((deposit.op_id(), event))
    });

    let claims: Vec<Op> = (0..255)
        .map(|i| {
            Op::ClaimPowReward(ClaimPowRewardOp {
                epoch_nonce: Fr::from(1u64),
                block_hash: [i; 32],
                public_key: owner.to_public_key(),
            })
        })
        .collect();
    let ops = Ops::new(fork_digest(), TxList::try_from(claims).expect("operations"));
    let proofs = vec![OpProof::None(NoOpProof); 255];
    let tx = SignedOps::from_parts(ops, OpProofs::try_from(proofs).expect("proofs"))
        .expect("a transaction");
    full_block("mining claims", &tx, |op| {
        let OpRef::ClaimPowReward(claim) = op else {
            return None;
        };
        let event = TxEventPayload::PoWRewardClaimed {
            pow_nullifier: Fr::from(1u64).into(),
            utxo: utxo(1, &owner),
        };
        Some((claim.op_id(), event))
    });
}

#[test]
fn every_kind_has_its_gas_and_its_name() {
    let gas = operation_gas(&config_for_slot(&RULES, 0.into()).gas_profile);
    let names: Vec<_> = gas.iter().map(|g| g.kind.0.as_str()).collect();
    assert_eq!(names, OPERATION_KINDS);
    let owner = key(7);
    let tx = payment(&utxo(1, &owner), &owner, 8, FEE);
    assert!(
        tx.op_refs_iter()
            .all(|op| OPERATION_KINDS.contains(&kind_of(&op)))
    );
}

#[test]
fn a_public_answer_has_only_the_interfaces_codes() {
    for (code, reason, want) in [
        ("busy", "the module is busy", ("busy", "the module is busy")),
        ("node-stopped", "", ("node-stopped", "")),
        (
            "library-error",
            "/data/x: no such file",
            ("library-error", "the node could not answer"),
        ),
        (
            "unmapped",
            "anything",
            ("library-error", "the node could not answer"),
        ),
    ] {
        assert_eq!(public::public_code(code, reason), want);
    }
    let (code, _): (r::Code, r::Reason) = public::read_refusal("unmapped", "");
    assert_eq!(code.0.as_str(), "library-error");
}

#[test]
fn the_ledgers_rules_accept_the_digest_the_terms_name() {
    let digests: Vec<_> = DEPLOYMENT
        .era_schedule()
        .iter()
        .map(|e| e.parameters.tx_fork_digest())
        .collect();
    let last = config_for_slot(&RULES, 0.into());
    assert!(
        last.accepted_fork_digests
            .accepts(digests.last().unwrap().as_ref())
    );
}
