//! Unit tests for `logos-blockchain-module` (porting `test_units.nim` and the unit
//! portion of `test_reads.nim` directly into Cargo `#[cfg(test)]`).

use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

use ::logos_sdk::typed::BoundedText;

use crate::blake3::Blake3Hasher;
use crate::convert::{
    self, BlocksPager, BlocksWindow, WindowEntry, WindowRefusal, BLOCKS_BUDGET,
};
use crate::deployment;
use crate::generated::blockchain_module_types::blockchain as bt;
use crate::generated::blockchain_module_types::configuration::blockchain_config as cfg;
use crate::keys;
use crate::keystore;
use crate::libenv;
use crate::module;
use crate::node::{CoreBlendInfo, CoreBlockEvents, CoreBlockUnverified};
use crate::participation;
use crate::spends::{
    self, Lookup, SpendBook, SpendOutcome, SpendState, INSUFFICIENT_FUNDS, REPLY_LOST,
};
use crate::sys;
use crate::userconfig;

static TMP_SEQ: AtomicU64 = AtomicU64::new(1);

fn temp_dir(label: &str) -> PathBuf {
    let n = TMP_SEQ.fetch_add(1, Ordering::Relaxed);
    let dir = std::env::temp_dir().join(format!(
        "lbm-unit-{}-{}-{n}",
        std::process::id(),
        label
    ));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).expect("create temp dir");
    dir
}

fn manifest_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

fn golden_dir() -> PathBuf {
    manifest_dir().join("..").join("tests").join("golden")
}

fn repo_root() -> PathBuf {
    manifest_dir().join("..").join("..")
}

fn minimal_config() -> cfg::Root {
    cfg::Root {
        blend: cfg::Blend { port: 3001 },
        cryptarchia: None,
        deployment: cfg::Root_Deployment::Arm1,
        log: None,
        metrics: None,
        network: cfg::Network {
            external_address: Some(
                BoundedText::<1, 256>::new("/ip4/127.0.0.1/udp/3000/quic-v1").unwrap(),
            ),
            initial_peers: None,
            listen_host: BoundedText::<1, 64>::new("127.0.0.1").unwrap(),
            nat: cfg::Network_Nat::Arm0,
            port: 3000,
        },
        pow: None,
        public_send: None,
        time: cfg::Time {
            ntp_server: BoundedText::<1, 255>::new("127.0.0.1:9").unwrap(),
            update_interval: None,
        },
    }
}

// --- BLAKE3 official test vectors ----------------------------------------------------

#[test]
fn blake3_official_vectors() {
    // Official BLAKE3 test vectors from the BLAKE3 test_vectors.json (input = i % 251).
    let pattern = |len: usize| -> Vec<u8> { (0..len).map(|i| (i % 251) as u8).collect() };
    let cases: &[(usize, &str)] = &[
        (
            0,
            "af1349b9f5f9a1a6a0404dea36dcc9499bcb25c9adc112b7cc9a93cae41f3262",
        ),
        (
            1,
            "2d3adedff11b61f14c886e35afa036736dcd87a74d27b5c1510225d0f592e213",
        ),
        (
            64,
            "4eed7141ea4a5cd4b788606bd23f46e212af9cacebacdc7d1f4c6dc7f2511b98",
        ),
        (
            65,
            "de1e5fa0be70df6d2be8fffd0e99ceaa8eb6e8c93a63f2d8d1c30ecb6b263dee",
        ),
        (
            1024,
            "42214739f095a406f3fc83deb889744ac00df831c10daa55189b5d121c855af7",
        ),
        (
            1025,
            "d00278ae47eb27b34faecf67b4fe263f82d5412916c1ffd97c8cb7fb814b8444",
        ),
        (
            2048,
            "e776b6028c7cd22a4d0ba182a8bf62205d2ef576467e838ed6f2529b85fba24a",
        ),
        (
            2049,
            "5f4d72f40d7a5f82b15ca2b2e44b1de3c2ef86c426c95c1af0b6879522563030",
        ),
    ];
    for &(len, expected) in cases {
        let input = pattern(len);
        let mut h0 = Blake3Hasher::new();
        h0.update(&input);
        let got = h0.finalize();
        assert_eq!(hex::encode(got), expected, "BLAKE3 mismatch at len={len}");
        // Also test chunked streaming update.
        let mut h = Blake3Hasher::new();
        for chunk in input.chunks(17) {
            h.update(chunk);
        }
        assert_eq!(hex::encode(h.finalize()), expected, "chunked len={len}");
    }
}

// --- Clip UTF-8 boundary -------------------------------------------------------------

#[test]
fn clip_respects_utf8_boundaries() {
    assert_eq!(module::clip("hello", 10), "hello");
    assert_eq!(module::clip("hello", 3), "hel");
    // "é" is 2 bytes (0xC3, 0xA9); clipping at 1 must not split it.
    assert_eq!(module::clip("éa", 1), "");
    assert_eq!(module::clip("éa", 2), "é");
    assert_eq!(module::clip("éa", 3), "éa");
}

// --- Library environment list & source pin (I133) ------------------------------------

#[test]
fn libenv_list_sorted_and_matches_node_config_source() {
    assert_eq!(libenv::LIBRARY_ENV_NAMES.len(), 24);
    for w in libenv::LIBRARY_ENV_NAMES.windows(2) {
        assert!(w[0] < w[1], "not sorted: {} vs {}", w[0], w[1]);
    }
    assert!(libenv::library_env_refusal("LB_FOO").contains("LB_FOO"));

    // Source-pin check matching test_units.nim: verify every `env = "..."` in
    // nodes/node/binary/src/config/ is listed in LIBRARY_ENV_NAMES.
    let cfg_dir = repo_root().join("nodes/node/binary/src/config");
    if cfg_dir.is_dir() {
        let mut found = Vec::new();
        fn walk(dir: &Path, out: &mut Vec<String>) {
            let Ok(rd) = fs::read_dir(dir) else { return };
            for entry in rd.flatten() {
                let p = entry.path();
                if p.is_dir() {
                    walk(&p, out);
                } else if p.extension().and_then(|s| s.to_str()) == Some("rs") {
                    if let Ok(text) = fs::read_to_string(&p) {
                        for line in text.lines() {
                            if let Some(pos) = line.find("env = \"") {
                                let rest = &line[pos + 7..];
                                if let Some(end) = rest.find('"') {
                                    out.push(rest[..end].to_owned());
                                }
                            }
                        }
                    }
                }
            }
        }
        walk(&cfg_dir, &mut found);
        for name in &found {
            assert!(
                libenv::LIBRARY_ENV_NAMES.contains(&name.as_str()),
                "nodes/node/binary/src/config env var {name} missing from LIBRARY_ENV_NAMES"
            );
        }
    }
}

// --- Deployment checks ---------------------------------------------------------------

#[test]
fn deployment_self_contained_and_sha256() {
    let good = "chain:\n  name: test\n  network_id: 1\n";
    assert!(deployment::self_contained(good.as_bytes()).is_ok());

    for bad in [
        b"include: !include other.yaml\n".as_slice(),
        b"%YAML 1.2\n".as_slice(),
        b"tag: !<tag:yaml.org,2002:str> x\n".as_slice(),
        b"nul: \x00\n".as_slice(),
        b"\xef\xbb\xbfbom: 1\n".as_slice(),
        b"utf16: \xff\xfe\n".as_slice(),
    ] {
        assert!(
            deployment::self_contained(bad).is_err(),
            "should reject non-self-contained deployment: {bad:?}"
        );
    }

    // Known SHA-256 of "abc"
    assert_eq!(
        hex::encode(deployment::sha256(b"abc")),
        "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
    );

    let dir = temp_dir("deploy");
    let file = dir.join("dep.yaml");
    fs::write(&file, good).unwrap();
    let got = sys::read_bounded_regular(&file, 1024).unwrap();
    assert_eq!(got, good.as_bytes());
    assert!(sys::read_bounded_regular(&file, 4).is_err());
    assert!(sys::read_bounded_regular(&dir, 1024).is_err());
    let _ = fs::remove_dir_all(&dir);
}

// --- Keystore & sys durability helpers -----------------------------------------------

#[test]
fn keystore_layout_private_write_and_bound_log() {
    let dir = temp_dir("keystore");
    keystore::lay_out(&dir).unwrap();
    assert_eq!(
        fs::metadata(keystore::node_dir(&dir))
            .unwrap()
            .permissions()
            .mode()
            & 0o777,
        0o700
    );
    assert_eq!(
        fs::metadata(keystore::prover_dir(&dir))
            .unwrap()
            .permissions()
            .mode()
            & 0o777,
        0o700
    );

    let cfg_file = keystore::user_config_path(&dir);
    sys::write_private(&cfg_file, b"version: 2\n").unwrap();
    assert_eq!(
        fs::metadata(&cfg_file).unwrap().permissions().mode() & 0o777,
        0o600
    );

    let dur = dir.join("durable.bin");
    sys::write_durable(&dur, b"payload-1").unwrap();
    assert_eq!(fs::read(&dur).unwrap(), b"payload-1");
    assert_eq!(
        fs::metadata(&dur).unwrap().permissions().mode() & 0o777,
        0o600
    );
    sys::write_durable(&dur, b"payload-2").unwrap();
    assert_eq!(fs::read(&dur).unwrap(), b"payload-2");

    let log_p = keystore::prover_log_path(&dir);
    assert!(!sys::bound_log(&log_p, 16).unwrap());
    fs::write(&log_p, "1234567890").unwrap();
    assert!(!sys::bound_log(&log_p, 16).unwrap());
    fs::write(&log_p, "12345678901234567890").unwrap();
    assert!(sys::bound_log(&log_p, 16).unwrap());
    assert_eq!(fs::metadata(&log_p).unwrap().len(), 0);

    let kg = sys::make_keygen_dir(&dir).unwrap();
    fs::write(kg.join(keystore::GENERATED_CONFIG), "version: 3\nfoo: bar\n").unwrap();
    assert_eq!(keystore::config_version(&kg).unwrap(), "3");
    keystore::remove_keygen_dir(&kg);
    assert!(!kg.exists());

    let _ = fs::remove_dir_all(&dir);
}

// --- Keys parsing --------------------------------------------------------------------

#[test]
fn keys_title_and_public_section_parsing() {
    assert!(keys::valid_title("alice_1-ok"));
    assert!(!keys::valid_title(""));
    assert!(!keys::valid_title("bad space"));
    assert!(!keys::valid_title("bad/slash"));
    assert!(!keys::valid_title(&"a".repeat(65)));
    assert!(keys::valid_title(&"a".repeat(64)));

    let ks_yaml = "\
keys:
  funding: !Ed25519 0102030405060708090a0b0c0d0e0f101112131415161718191a1b1c1d1e1f20
public_keys:
  funding: aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa
  alias: aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa
  solo: bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb
";
    let sec = keys::extract_public_section(ks_yaml).unwrap();
    assert!(keys::section_has(&sec, "funding"));
    assert!(!keys::section_has(&sec, "missing"));
    let parsed = keys::parse_public_section(&sec);
    assert_eq!(
        keys::id_of(&parsed, "funding"),
        Some("aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa")
    );
    assert_eq!(
        keys::titles_holding(
            &parsed,
            "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa"
        ),
        2
    );
    assert_eq!(
        keys::titles_holding(
            &parsed,
            "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb"
        ),
        1
    );
    let bytes = keys::hex_key("00112233445566778899aabbccddeeff00112233445566778899aabbccddeeff")
        .unwrap();
    assert_eq!(bytes[0], 0x00);
    assert_eq!(bytes[1], 0x11);
    assert!(keys::hex_key("short").is_none());
}

// --- Userconfig check & render -------------------------------------------------------

#[test]
fn userconfig_check_and_render() {
    let cfg = minimal_config();
    assert!(userconfig::check(&cfg).is_ok());
    let rendered = userconfig::render(&cfg, "/tmp/lbm-state-test", "2");
    assert!(rendered.yaml.contains("version: \"2\"") || rendered.yaml.contains("version: 2"));
    assert!(rendered.yaml.contains("/tmp/lbm-state-test/keystore.yaml"));
    assert!(rendered.yaml.contains("tracing:\n"));
    assert!(rendered.bootstrap_period.is_none());

    let mut bad_port = minimal_config();
    bad_port.network.port = 0;
    assert!(userconfig::check(&bad_port).is_err());

    let mut bad_nat = minimal_config();
    bad_nat.network.nat = cfg::Network_Nat::Arm0; // "static" requires external_address
    bad_nat.network.external_address = None;
    assert!(userconfig::check(&bad_nat).is_err());
    bad_nat.network.external_address = Some(
        BoundedText::<1, 256>::new("/ip4/127.0.0.1/udp/3000/quic-v1").unwrap(),
    );
    assert!(userconfig::check(&bad_nat).is_ok());
}

// --- Participation YAML mapping ------------------------------------------------------

#[test]
fn participation_yaml_mapping() {
    let k1 = "11".repeat(32);
    let k2 = "22".repeat(32);
    let k3 = "33".repeat(32);
    let k4 = "44".repeat(32);
    let k5 = "55".repeat(32);
    let k6 = "66".repeat(32);
    let yaml_plain = format!(
        "stakeholder_identities:\n  - {k1}\n  - {k2}\n  - {k3}\n"
    );
    let ok1 = participation::map_participation(&yaml_plain).unwrap();
    assert_eq!(ok1.stake_key.0, [0x11u8; 32]);
    assert_eq!(ok1.leader_funding_key.0, [0x22u8; 32]);
    assert_eq!(ok1.sdp_funding_key.0, [0x33u8; 32]);
    assert!(ok1.blend.is_none());

    let yaml_blend = format!(
        "stakeholder_identities:\n  - {k1}\n  - {k2}\n  - {k3}\n  - {k6}\nblend:\n  \
         declaration_id: {k4}\n  service_type: BN\n  provider_id: {k5}\n  \
         zk_id: {k6}\n  locators:\n    - /ip4/127.0.0.1/udp/3001/quic-v1\n"
    );
    let ok2 = participation::map_participation(&yaml_blend).unwrap();
    let b = ok2.blend.expect("blend present");
    assert_eq!(b.declaration_id.0, [0x44u8; 32]);
    assert_eq!(b.provider_id.0, [0x55u8; 32]);
    assert_eq!(b.zk_id.0, [0x66u8; 32]);
    assert_eq!(b.locators.len(), 1);
    assert_eq!(b.locators[0].as_str(), "/ip4/127.0.0.1/udp/3001/quic-v1");

    assert!(participation::map_participation("unknown: 1\n").is_err());
}

// --- SpendBook & INSUFFICIENT_FUNDS source pin ---------------------------------------

#[test]
fn spends_book_incremental_cbor_eviction_and_source_pin() {
    // Source-pin check against wallet/src/error.rs and c-bindings/src/api/wallet.rs.
    let wallet_err = repo_root().join("wallet/src/error.rs");
    if let Ok(text) = fs::read_to_string(&wallet_err) {
        assert!(
            text.contains(INSUFFICIENT_FUNDS[0]),
            "wallet/src/error.rs no longer contains {:?}",
            INSUFFICIENT_FUNDS[0]
        );
    }
    let node_rs = manifest_dir().join("src/node.rs");
    if let Ok(text) = fs::read_to_string(&node_rs) {
        assert!(
            text.contains(INSUFFICIENT_FUNDS[1]),
            "src/node.rs no longer contains {:?}",
            INSUFFICIENT_FUNDS[1]
        );
    }
    assert!(spends::refused_for_funds("Wallet does not have enough funds: 0 < 5"));
    assert!(!spends::refused_for_funds("network timeout"));

    // Request digest strips request_id and distinguishes method names.
    let req1 = bt::LeaderClaimRequest {
        request_id: bt::RequestId([1u8; 16]),
    };
    let req2 = bt::LeaderClaimRequest {
        request_id: bt::RequestId([2u8; 16]),
    };
    assert_eq!(
        spends::digest_of("leader_claim", &req1),
        spends::digest_of("leader_claim", &req2)
    );
    assert_ne!(
        spends::digest_of("leader_claim", &req1),
        spends::digest_of("blend_withdraw", &req1)
    );

    let dir = temp_dir("spends");
    let mut book = SpendBook::new(spends::spends_path(&dir), 1000, 4);
    let id1 = [1u8; 16];
    let d1 = [0xAAu8; 32];
    book.begin(id1, d1).unwrap();
    assert_eq!(book.lookup(&id1, &d1), (Lookup::Running, Some(0)));
    assert_eq!(book.lookup(&id1, &[0xBBu8; 32]), (Lookup::Reused, Some(0)));
    assert_eq!(book.encode_book(), book.full_encode());

    // Save with running record -> reload must convert Running -> Interrupted!
    book.save().unwrap();
    let (mut reloaded, interrupted) = SpendBook::load(&dir, 1000).unwrap();
    assert_eq!(interrupted, 1);
    assert_eq!(reloaded.records()[0].state, SpendState::Interrupted);
    assert_eq!(reloaded.encode_book(), reloaded.full_encode());

    // Finish done, mark included, verify incremental encoding matches full_encode.
    let id2 = [2u8; 16];
    let d2 = [0xCCu8; 32];
    reloaded.begin(id2, d2).unwrap();
    let idx = reloaded.find(&id2).unwrap();
    let tx_h = [0x55u8; 32];
    reloaded.finish_done(idx, SpendOutcome::Submitted, tx_h, 0);
    assert_eq!(reloaded.encode_book(), reloaded.full_encode());
    assert!(reloaded.mark_included(&tx_h, &[0x77u8; 32], 42));
    assert_eq!(reloaded.encode_book(), reloaded.full_encode());

    // Decode round-trip
    let decoded = spends::decode_book(&reloaded.encode_book()).unwrap();
    assert_eq!(decoded.len(), 2);
    assert!(decoded[1].included);
    assert_eq!(decoded[1].slot, 42);

    // A spend that ended with its outcome unknown is written as `interrupted`, and
    // a reload finds nothing `running` to turn.
    let id3 = [3u8; 16];
    reloaded.begin(id3, d2).unwrap();
    let idx3 = reloaded.find(&id3).unwrap();
    reloaded.finish_interrupted(idx3);
    assert_eq!(reloaded.lookup(&id3, &d2), (Lookup::Interrupted, Some(idx3)));
    assert_eq!(reloaded.encode_book(), reloaded.full_encode());
    reloaded.save().unwrap();
    let (again, cut) = SpendBook::load(&dir, 1000).unwrap();
    assert_eq!(cut, 0);
    assert_eq!(again.records()[idx3].state, SpendState::Interrupted);

    // Invalid CBOR rejected
    assert!(spends::decode_book(&[0xFF]).is_err());

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn a_lost_reply_is_told_from_a_refusal() {
    use lb_chain_leader_service::api::ApiError as LeaderError;
    use lb_sdp_service::{api::Error as SdpError, mempool::MempoolAdapterError};

    // Each text, where the library (or node.rs) gives it. "channel closed" is
    // tokio's: the errors below carry the real one.
    for (text, file) in [
        (REPLY_LOST[0], "services/api/src/http/mempool.rs"),
        (REPLY_LOST[1], "services/chain/chain-leader/src/api.rs"),
        (REPLY_LOST[1], "services/pow/src/api.rs"),
        (REPLY_LOST[1], "services/blend/src/api.rs"),
        (REPLY_LOST[3], "services/sdp/src/mempool.rs"),
        (REPLY_LOST[4], "logos_module/rust/src/node.rs"),
    ] {
        let source = fs::read_to_string(repo_root().join(file)).expect(file);
        assert!(source.contains(text), "{file} no longer contains {text:?}");
    }

    let lost = || {
        let (sender, receiver) = tokio::sync::oneshot::channel::<()>();
        drop(sender);
        receiver.blocking_recv().unwrap_err()
    };
    assert_eq!(lost().to_string(), REPLY_LOST[2]);
    let in_sdp = MempoolAdapterError::ChannelRecv(lost()).to_string();
    assert!(in_sdp.starts_with(REPLY_LOST[3]), "{in_sdp}");
    let claim = LeaderError::CommsFailure(format!("{} while receiving Claim response", lost()));
    for message in [
        "Failed to add transaction to mempool: Failed to add tx".to_owned(),
        format!("Failed to claim leader rewards: {claim}"),
        format!("Chain leader service error: Mempool error: {}", lost()),
        format!("Failed to join blend network: {}", lost()),
        format!("Failed to join blend network: {}", SdpError::RelayReceive(lost())),
        format!("Failed to join blend network: {in_sdp}"),
        format!("Failed to withdraw: {in_sdp}"),
        format!("Failed to receive from the SDP service: {}", lost()),
    ] {
        assert!(spends::reply_lost(&message), "{message}");
    }

    // The refusals before the post that a caller meets: each stays `failed`.
    for message in [
        // an unfunded wallet, and a deposit's own check
        "Failed to transfer funds: Wallet does not have enough funds, available=0",
        "Insufficient funds to cover deposit amount.",
        "Unknown funding address.",
        "tx_fee(9) exceeds max_tx_fee(1)",
        // the mempool's own: expired, over the era's bound, another era's digest
        "Failed to add transaction to mempool: Item can no longer be included in a block",
        "Failed to add transaction to mempool: Item is too large: 9 bytes exceeds maximum 1 bytes",
        "Failed to add transaction to mempool: The era in force does not accept the fork digest 00",
        // no rewards, no declaration, no service note
        "No PoW rewards available to claim.",
        "Failed to claim leader rewards: Chain leader service error: Wallet API error: No claimable voucher found",
        "The node has no live Blend declaration to withdraw.",
        "Failed to join blend network: wallet does not hold blend ZK key 00",
        // ISSUES.md 217, `blend_withdraw` at this library
        "Failed to get the epoch state at slot Slot(7): Ledger error: Invalid block slot Slot(7) for parent slot Slot(7)",
        "The node is not online yet.",
        // `node-stopped`, given before the library is asked (`runtime_handle`, `execute_job`)
        "The node is no longer running, most likely because one of its services panicked.",
        "the node is not running",
    ] {
        assert!(!spends::reply_lost(message), "{message}");
    }
}

// --- Direct core->contract conversions & golden fixtures -----------------------------

#[test]
fn golden_fixtures_convert_cleanly() {
    let gdir = golden_dir();
    if !gdir.is_dir() {
        return;
    }
    let read = |name: &str| fs::read_to_string(gdir.join(name)).expect(name);

    let blk: CoreBlockUnverified = serde_json::from_str(&read("block.json")).unwrap();
    let mapped_blk = convert::block_of(&blk).unwrap();
    assert_eq!(mapped_blk.block.header.slot, u64::from(blk.header().slot()));

    let processed = lb_api_service::http::mantle::BlockWithChainState {
        block: blk.clone(),
        tip: blk.header().id(),
        tip_slot: blk.header().slot(),
        lib: blk.header().parent(),
        lib_slot: blk.header().slot(),
    };
    let (prog, nb) = convert::map_processed_block(&processed);
    assert_eq!(nb.header_id, prog.header_id);
    assert_eq!(nb.parent_id, prog.parent_id);
    assert_eq!(nb.slot, prog.slot);

    let lib_raw: lb_chain_broadcast_service::BlockInfo =
        serde_json::from_str(&read("lib_event.json")).unwrap();
    let lib_ev = convert::map_lib_block(&lib_raw);
    assert_ne!(lib_ev.header_id.0, [0u8; 32]);

    let fd_text = read("fork_digest.json");
    let fd_bytes: [u8; 32] = hex::decode(fd_text.trim()).unwrap().try_into().unwrap();
    assert_eq!(convert::digest_hex(&fd_bytes), fd_text.trim());

    let om_text = read("open_metrics.json");
    let om = convert::open_metrics_of(om_text.clone()).unwrap();
    assert_eq!(om.text, om_text);

    let bi_raw: CoreBlendInfo = serde_json::from_str(&read("blend_info.json")).unwrap();
    let bi = convert::blend_info_of(Some(&bi_raw)).unwrap();
    assert!(!bi.node_id.0.as_str().is_empty());
    let null_bi = convert::blend_info_of(None);
    assert!(null_bi.is_err());
    assert_eq!(null_bi.unwrap_err().code.as_deref(), Some("library-error"));

    let be_raw: CoreBlockEvents = serde_json::from_str(&read("block_events.json")).unwrap();
    let _be = convert::block_events_of(&be_raw).unwrap();

    let blks_raw: Vec<CoreBlockUnverified> = serde_json::from_str(&read("blocks.json")).unwrap();
    let win = convert::blocks_window_of(&blks_raw).unwrap();
    assert!(!win.entries.is_empty());
}

#[test]
fn transaction_round_trip_and_blocks_pager() {
    // BN254 Fr modulus starts with 0x30644e72... in big-endian, so little-endian byte 31 < 0x30
    // guarantees canonical field elements for NoteId and ZkPublicKey.
    let tx = bt::TransactionData {
        fork_digest: [0x11u8; 32],
        ops: vec![bt::SignedOp {
            op: bt::Op::BlockchainTransferOp(bt::TransferOp {
                inputs: vec![bt::NoteId([0x11u8; 32])],
                outputs: vec![bt::Note {
                    public_key: bt::Key([0x22u8; 32]),
                    value: u64::MAX,
                }],
            }),
            proof: bt::OpProof::BlockchainZkProof(bt::ZkProof {
                signature: bt::Groth16Proof {
                    pi_a: [0x14u8; 32],
                    pi_b: [0x15u8; 64],
                    pi_c: [0x16u8; 32],
                },
            }),
        }],
    };
    let core_tx = convert::to_core_transaction(&tx).unwrap();
    let parsed = convert::transaction_of(&core_tx).unwrap().transaction;
    assert_eq!(parsed, tx);

    // BlocksPager: basic window, budget cut, halving on too-large.
    let mut pager = BlocksPager::new(0, 100, 10, 10, BLOCKS_BUDGET);
    assert!(pager.pending());
    assert_eq!(pager.span(), (0, 10));
    pager.feed(Err(WindowRefusal {
        too_large: true,
        code: "too-large".into(),
        reason: "over".into(),
    }));
    assert!(pager.pending());
    let (lo, hi) = pager.span();
    assert_eq!(lo, 0);
    assert!(hi < 10);

    // Feed a big entry that fills the 8 MiB budget + a second entry -> stops with next_slot=3.
    let e1 = WindowEntry {
        slot: 2,
        entry: bt::BlocksEntry::Unmapped(bt::BlocksEntry_Unmapped { slot: 2 }),
        size: BLOCKS_BUDGET + 1,
        why: "synthetic".into(),
    };
    let e2 = WindowEntry {
        slot: 3,
        entry: bt::BlocksEntry::Unmapped(bt::BlocksEntry_Unmapped { slot: 3 }),
        size: 100,
        why: String::new(),
    };
    pager.feed(Ok(BlocksWindow {
        entries: vec![e1, e2],
        total_bytes: 100,
    }));
    assert!(!pager.pending());
    assert_eq!(pager.unmapped.len(), 1);
    let ans = pager.answer();
    assert_eq!(ans.blocks.len(), 1);
    assert_eq!(ans.next_slot, Some(3));
}

#[test]
fn userconfig_metrics_open_metrics_flag() {
    let mut c = minimal_config();
    let default_yaml = userconfig::render(&c, "/state", "0.4.4").yaml;
    assert!(!default_yaml.contains("open_metrics:"));

    c.metrics = Some(cfg::Metrics {
        open_metrics: Some(true),
    });
    let on_yaml = userconfig::render(&c, "/state", "0.4.4").yaml;
    assert!(!on_yaml.contains("open_metrics:"));

    c.metrics = Some(cfg::Metrics {
        open_metrics: Some(false),
    });
    let off_yaml = userconfig::render(&c, "/state", "0.4.4").yaml;
    assert!(off_yaml.contains("metrics:\n    open_metrics:\n      enabled: false\n"));
}
