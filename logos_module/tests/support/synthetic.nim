## Synthetic documents of the library's JSON shapes (stepN-5-plan.md §4.2), the
## node API form: every operation and proof kind, every block event kind, a
## channel's state. test_units reads them; T13 also sets each number in them
## to 2^64-1 and renders what it read back.

import std/[sequtils, strutils]
import results
import ../../ljson

export results

const
  u64max* = "18446744073709551615"
  u64over* = "18446744073709551616"

func hx*(b: string, n = 32): string =
  ## `n` bytes of `b` (two hex digits), as the library writes them.
  b.repeat(n)

func ints*(n: int, v = 7): string =
  ## `n` bytes as an array of integers.
  "[" & newSeqWith(n, $v).join(",") & "]"

func note*(value = "5"): string =
  "{\"value\":" & value & ",\"pk\":\"" & hx("0b") & "\"}"

func zkSig*(): string =
  "{\"pi_a\":\"" & hx("a1") & "\",\"pi_b\":\"" & hx("b1", 64) & "\",\"pi_c\":\"" &
    hx("c1") & "\"}"

func op*(code: int, payload: string): string =
  "{\"opcode\":" & $code & ",\"payload\":" & payload & "}"

let
  allOps* = @[
    op(0, "{\"inputs\":[\"" & hx("01") & "\"],\"outputs\":[" & note(u64max) & "]}"),
    op(
      16,
      "{\"channel\":\"" & hx("10") & "\",\"parent\":\"" & hx("11") & "\",\"keys\":[\"" &
        hx("12") & "\"],\"posting_timeframe\":4294967295," &
        "\"posting_timeout\":0,\"configuration_threshold\":1,\"transfer_threshold\":65535}",
    ),
    op(
      17,
      "{\"channel_id\":\"" & hx("13") & "\",\"inscription\":\"cafe\",\"parent\":\"" &
        hx("14") & "\",\"signer\":\"" & hx("15") & "\"}",
    ),
    op(
      18,
      "{\"channel_id\":\"" & hx("16") & "\",\"inputs\":[],\"metadata\":" & ints(3) & "}",
    ),
    op(19, "{\"channel_id\":\"" & hx("17") & "\",\"inputs\":[\"" & hx("18") & "\"]}"),
    op(
      20,
      "{\"channel_id\":\"" & hx("19") & "\",\"inputs\":[],\"outputs\":[" & note() & "]}",
    ),
    op(
      32,
      "{\"service_type\":\"BN\",\"locators\":[\"/ip4/127.0.0.1/udp/3400/quic-v1\"]," &
        "\"provider_id\":\"" & hx("20") & "\",\"zk_id\":\"" & hx("21") &
        "\",\"service_note_id\":\"" & hx("22") & "\"}",
    ),
    op(33, "{\"declaration_id\":\"" & hx("23") & "\",\"nonce\":" & u64max & "}"),
    op(
      34,
      "{\"declaration_id\":\"" & hx("24") & "\",\"nonce\":1,\"metadata\":{\"Blend\":" &
        "{\"epoch\":9,\"signing_key\":\"" & hx("25") &
        "\",\"proof_of_quota\":{\"key_nullifier\":\"" & hx("26") &
        "\",\"proof\":{\"pi_a\":" & ints(32) & ",\"pi_b\":" & ints(64) & ",\"pi_c\":" &
        ints(32) & "}},\"proof_of_selection\":{\"selection_randomness\":\"" & hx("27") &
        "\"}}}}",
    ),
    op(
      48,
      "{\"rewards_root\":\"" & hx("30") & "\",\"voucher_nullifier\":\"" & hx("31") &
        "\",\"pk\":\"" & hx("32") & "\"}",
    ),
    op(
      64,
      "{\"epoch_nonce\":\"" & hx("40") & "\",\"block_hash\":" & ints(32, 255) &
        ",\"public_key\":\"" & hx("41") & "\"}",
    ),
  ]
  allProofs* = @[
    "{\"ZkSig\":" & zkSig() & "}",
    "{\"ChannelMultiSigProof\":{\"signatures\":{\"7\":\"" & hx("e7", 64) & "\",\"0\":\"" &
      hx("e0", 64) & "\"}}}",
    "{\"Ed25519Sig\":\"" & hx("ed", 64) & "\"}",
    "{\"ZkSig\":" & zkSig() & "}",
    "{\"ChannelMultiSigProof\":{\"signatures\":{}}}",
    "{\"ChannelMultiSigProof\":{\"signatures\":{\"65535\":\"" & hx("ff", 64) & "\"}}}",
    "{\"ZkAndEd25519Sigs\":{\"zk_sig\":" & zkSig() & ",\"ed25519_sig\":\"" & hx(
      "ee", 64
    ) & "\"}}",
    "{\"ZkSig\":" & zkSig() & "}",
    "{\"ZkSig\":" & zkSig() & "}",
    "{\"PoC\":{\"proof\":\"" & hx("9c", 128) & "\"}}",
    "{\"None\":null}",
  ]

func tx*(ops = allOps, proofs = allProofs): string =
  ## The core form the bindings' reads give (`SignedOps`): no `hash`.
  "{\"mantle_tx\":{\"fork_digest\":\"" & hx("fd") & "\",\"ops\":[" & ops.join(",") &
    "]},\"ops_proofs\":[" & proofs.join(",") & "]}"

func streamTx*(ops = allOps, proofs = allProofs, hash = hx("aa")): string =
  ## The node API's form the processed-blocks stream gives: `hash` beside.
  "{\"mantle_tx\":{\"hash\":\"" & hash & "\",\"fork_digest\":\"" & hx("fd") &
    "\",\"ops\":[" & ops.join(",") & "]},\"ops_proofs\":[" & proofs.join(",") & "]}"

func headerMembers(slot, parent: string): string =
  "\"parent_block\":\"" & parent & "\",\"slot\":" & slot & ",\"body_root\":\"" & hx(
    "03"
  ) & "\",\"proof_of_leadership\":{\"proof\":\"" & hx("04", 128) &
    "\",\"entropy_contribution\":\"" & hx("05") & "\",\"leader_key\":\"" & hx("06") &
    "\",\"voucher_cm\":\"" & hx("07") & "\"}"

func header*(slot = "7", parent = hx("02")): string =
  ## The core header (`Header`): no `id`.
  "{" & headerMembers(slot, parent) & "}"

func streamHeader*(id = hx("01"), slot = "7"): string =
  ## The node API's header the stream gives: `id` first.
  "{\"id\":\"" & id & "\"," & headerMembers(slot, hx("02")) & "}"

func coreBlock*(txs: seq[string], h = header()): string =
  ## A block as the bindings' reads give it (`Block`): the signature beside
  ## the header, the uncles' headers without ids.
  "{\"header\":" & h & ",\"signature\":\"" & hx("5f", 64) &
    "\",\"uncle_headers\":[{\"header\":" & header("6", hx("09")) & ",\"signature\":\"" &
    hx("5e", 64) & "\"}],\"transactions\":[" & txs.join(",") & "]}"

func streamBlock*(txs: seq[string], h = streamHeader()): string =
  ## The processed-blocks stream's block (`ApiBlock`): ids and hashes, no
  ## signature.
  "{\"header\":" & h & ",\"uncle_headers\":[{\"header\":" & streamHeader(hx("09"), "6") &
    ",\"signature\":\"" & hx("5e", 64) & "\"}],\"transactions\":[" & txs.join(",") & "]}"

proc parsed*(s: string): JNode =
  let n = parseStrict(s)
  doAssert n.isOk, n.error
  n.get

func blockEventsDoc*(): string =
  ## Every block event kind, a `u64` at 2^64-1 in each that has one.
  let utxo =
    "{\"op_id\":" & ints(32, 1) & ",\"output_index\":" & u64max & ",\"note\":" & note() &
    "}"
  let ev =
    "[{\"Header\":{\"SdpNoteUnlocked\":{\"note_id\":\"" & hx("50") &
    "\",\"service_type\":\"BN\",\"declaration_id\":\"" & hx("51") & "\"}}}," &
    "{\"Header\":{\"SdpRewardDistributed\":{\"service_type\":\"BN\",\"utxo\":" & utxo &
    "}}}," & "{\"Tx\":{\"tx_hash\":\"" & hx("52") & "\",\"op_id\":" & ints(32, 2) &
    ",\"payload\":{\"Deposit\":{\"channel_id\":\"" & hx("53") & "\",\"amount\":" & u64max &
    ",\"metadata\":[],\"notes\":[{\"note_id\":\"" & hx("54") & "\",\"value\":1,\"pk\":\"" &
    hx("55") & "\"}]}}}}," & "{\"Tx\":{\"tx_hash\":\"" & hx("56") & "\",\"op_id\":" &
    ints(32, 3) & ",\"payload\":{\"LeaderRewardClaimed\":{\"voucher_nullifier\":\"" &
    hx("57") & "\",\"utxo\":" & utxo & "}}}}," & "{\"Tx\":{\"tx_hash\":\"" & hx("58") &
    "\",\"op_id\":" & ints(32, 4) &
    ",\"payload\":{\"PoWRewardClaimed\":{\"pow_nullifier\":\"" & hx("59") &
    "\",\"utxo\":" & utxo & "}}}}]"
  ev

func channelStateDoc*(): string =
  let cs =
    "{\"accredited_keys\":[\"" & hx("60") & "\"],\"configuration_threshold\":1," &
    "\"tip_message\":\"" & hx("61") & "\",\"config_tip_hash\":\"" & hx("62") &
    "\",\"tip_slot\":" & u64max & ",\"tip_sequencer\":0,\"tip_sequencer_starting_slot\":" &
    u64max & ",\"posting_timeframe\":0,\"posting_timeout\":0,\"transfer_threshold\":1}"
  cs
