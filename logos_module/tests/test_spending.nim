## T15 (stepN-5-plan.md §7, §4.4, §4.7): the spends on a one-node devnet with
## 12-slot epochs and PoW mining, so leader rewards and PoW tickets come
## within a minute; `spend_status` through every outcome; the records across
## a restart and after a kill; the ten-minute minimum, shortened by a test
## hook. Each spend's library call time and the record's writes come from
## the test-hook report (`lcn-test-hooks.spends`): Q4's figures. Last,
## `blend_withdraw`'s success path from a stock result fed to the glue
## (G479), since the library's entry fails (ISSUES.md 217), and a record the
## store worker cannot write (§4.4).

import std/[os, sequtils, strutils, sysrand, tables]
import unittest2
import ../spends
import ../generated/blockchain_module_types
import support/[lbtest, spending]

let module = loadModule(buildModule())
armReportStub()

type K = BlockchainSpendStatusResponseKind

proc vouchers(inst: Instance): int =
  let v = inst.typed(
    "claimable_vouchers",
    BlockchainClaimableVouchersRequest(),
    BlockchainClaimableVouchersResponse,
  )
  if v.kind == BlockchainClaimableVouchersResponseKind.Ok:
    return v.arm_Ok.vouchers.len

proc freshTickets(inst: Instance, margin = 6'u64): bool =
  ## Claimable tickets, each `margin` slots or more from leaving the claim
  ## window. `pow_claim` claims every ready ticket in one transaction, and
  ## the ledger removes the whole claim when one ticket's anchor block is out
  ## of the window by the claim's block.
  let r = inst.typed(
    "pow_claimable_rewards",
    BlockchainPowClaimableRewardsRequest(),
    BlockchainPowClaimableRewardsResponse,
  )
  r.kind == BlockchainPowClaimableRewardsResponseKind.Ok and
    r.arm_Ok.slots_until_expiry.len > 0 and min(r.arm_Ok.slots_until_expiry) >= margin

proc figures(dir: string) =
  let r = spendReport(dir)
  echo "spend record writes (ms): ", r.writeTimes.summary
  for k, v in r:
    if k.startsWith("call:"):
      echo "  ", k[5 ..^ 1], " ms: ", v

suite "T15 spending":
  test "every spend on the short-epoch devnet, and spend_status through its outcomes":
    let dir = module.devnetStateDir("spending")
    let cfg = shortConfig(mining = true)
    var inst = module.start(dir, cfg).expect("a start")
    check inst.waitOnline()
    let w = inst.wallet()
    check w.empty.len >= 1
    if w.empty.len < 1:
      discard inst.stop()
      return
    let dst = w.empty[0]

    # A transfer: submitted, then included; `transaction` finds it, and the
    # balance moves.
    let id1 = rid()
    check inst.epochRoom()
    let t1 = inst.transfer(id1, w.stake, dst, 1000)
    check t1.kind == BlockchainTransferFundsResponseKind.Submitted
    let hash1 = t1.arm_Submitted.tx_hash
    check inst.statusKind(id1) in {K.Submitted, K.Included}
    check inst.waitIncluded(id1)
    let s1 = inst.status(id1)
    if s1.kind == K.Included:
      check s1.arm_Included.tx_hash == hash1
      check s1.arm_Included.header_id.len == 32
    let tx = inst.typed(
      "transaction",
      BlockchainTransactionRequest(hash: hash1),
      BlockchainTransactionResponse,
    )
    check tx.kind == BlockchainTransactionResponseKind.Ok
    check waitFor(
      "the balance",
      30.0,
      proc(): bool =
        inst.balanceOf(dst) == 1000,
    )

    # The same id with the same request: the recorded answer, no second
    # spend. With another request: refused.
    let again = inst.transfer(id1, w.stake, dst, 1000)
    check again.kind == BlockchainTransferFundsResponseKind.Submitted
    if again.kind == BlockchainTransferFundsResponseKind.Submitted:
      check again.arm_Submitted.tx_hash == hash1
    check inst.transfer(id1, w.stake, dst, 2000).unavailableCode == "request-id-reused"
    sleep(4_000)
    check inst.balanceOf(dst) == 1000

    # A second transfer from a one-note key before the first is in a block:
    # the wallet reserved the note. A failed id stays failed. (`SdpFunding`:
    # this suite declares nothing; `LeaderFunding` pays the leader claim.)
    let one = w.sdp
    let idA = rid()
    let idB = rid()
    let a = inst.transfer(idA, one, dst, 1)
    check a.kind == BlockchainTransferFundsResponseKind.Submitted
    let b = inst.transfer(idB, one, dst, 1)
    check b.unavailableCode == "spend-refused"
    let sb = inst.status(idB)
    check sb.kind == K.Failed
    if sb.kind == K.Failed:
      check sb.arm_Failed.code == "spend-refused"
    check inst.transfer(idB, one, dst, 1).unavailableCode == "spend-refused"

    # A deposit by amount: refused before anything (G479 (b′), ISSUES.md
    # 218), with no record, so its id stays free (the withdrawal below
    # takes it).
    let idC = rid()
    let d = inst.typed(
      "channel_deposit",
      BlockchainChannelDepositRequest(
        request_id: idC,
        channel_id: urandom(32),
        funding_public_key: w.stake,
        amount: 5,
        metadata: @[1'u8, 2, 3],
      ),
      BlockchainChannelDepositResponse,
    )
    check d.unavailableCode == "unsupported"
    if d.kind == BlockchainChannelDepositResponseKind.Unavailable:
      check "channel_deposit_with_notes" in d.arm_Unavailable.reason
    check inst.statusKind(idC) == K.Unknown

    # A deposit with notes into a channel the node does not know: refused
    # before the library is called, with no record.
    let idN = rid()
    let n = inst.typed(
      "channel_deposit_with_notes",
      BlockchainChannelDepositWithNotesRequest(
        request_id: idN,
        channel_id: urandom(32),
        input_note_ids: @[urandom(32)],
        metadata: @[7'u8],
        change_public_key: w.stake,
        funding_public_keys: @[w.stake],
        max_tx_fee: 10_000_000,
      ),
      BlockchainChannelDepositWithNotesResponse,
    )
    check n.unavailableCode == "channel-unknown"
    check inst.statusKind(idN) == K.Unknown

    # A leader claim; `blend_withdraw` under its id is another request (the
    # method is in the digest).
    check waitFor(
      "claimable vouchers",
      180.0,
      proc(): bool =
        inst.vouchers > 0,
    )
    echo "claimable vouchers: ", inst.vouchers
    let idL = rid()
    let l = inst.typed(
      "leader_claim",
      BlockchainLeaderClaimRequest(request_id: idL),
      BlockchainLeaderClaimResponse,
    )
    check l.kind == BlockchainLeaderClaimResponseKind.Submitted
    check inst.withdraw(idL).unavailableCode == "request-id-reused"
    check inst.waitIncluded(idL)

    # PoW: mining from the start (the configuration), auto-claim off, then
    # a claim. The ledger can still refuse a submitted claim when the next
    # leader applies it: with the deployment's 300-slot window most tickets
    # carried a stale epoch nonce (the short-epoch deployment's comment), and
    # in the 12-slot one a ticket found late leaves it before the claim's
    # block (the first claim of all three Mac runs, the tickets pruned as
    # expired right after). So the claim waits until every ready ticket has
    # six slots left (`freshTickets`). The record of a refused claim stays
    # `submitted` (README: `submitted` is not inclusion), and its tickets
    # are gone. So up to three claims, each with a new id.
    var idP: seq[byte]
    var claims = 0
    for attempt in 1 .. 3:
      check waitFor(
        "fresh PoW tickets",
        240.0,
        proc(): bool =
          inst.freshTickets,
      )
      idP = rid()
      let p = inst.typed(
        "pow_claim",
        # Auto-claim off: the library has no target of its own, so the claim
        # names one.
        BlockchainPowClaimRequest(request_id: idP, claim_address: Opt.some(w.powClaim)),
        BlockchainPowClaimResponse,
      )
      check p.kind == BlockchainPowClaimResponseKind.Submitted
      inc claims
      if inst.waitIncluded(idP, 45.0):
        break
      echo "pow_claim ",
        attempt, " is ", inst.statusKind(idP), ", in no block 45 s on: claiming again"
    check inst.statusKind(idP) == K.Included

    # `blend_withdraw`: the library's entry refuses at e0d79cc25 (ISSUES.md
    # 217), and the record says so.
    let idW = idC # the id the refused deposit left free
    let wd = inst.withdraw(idW)
    check wd.unavailableCode == "library-error"
    if wd.unavailableCode != "library-error":
      tripwire(
        "217",
        "blend_withdraw answered " & $wd.kind & ", not unavailable library-error.",
      )
    let sw = inst.status(idW)
    check sw.kind == K.Failed
    if sw.kind == K.Failed:
      check sw.arm_Failed.code == "library-error"
    discard inst.stop()
    figures(dir)
    let r = spendReport(dir)
    check r.callTimes("transfer_funds").len >= 2
    check r.callTimes("leader_claim").len == 1
    check r.callTimes("pow_claim").len == claims
    check r.callTimes("channel_deposit").len == 0 # the guards answered
    check r.callTimes("channel_deposit_with_notes").len == 0
    check parseInt(r.getOrDefault("writes", "0")) >= 10

    # The outcomes, kept across a restart.
    var again2 = module.start(dir, cfg).expect("a second start")
    check again2.statusKind(id1) == K.Included
    check again2.statusKind(idL) == K.Included
    check again2.statusKind(idP) == K.Included
    check again2.statusKind(idB) == K.Failed
    check again2.statusKind(idC) == K.Failed # the withdrawal's, under the freed id
    check again2.statusKind(idN) == K.Unknown
    discard again2.stop()

  test "a record a kill left running answers interrupted after the next start":
    # The state a process killed mid-spend leaves: the record `running`,
    # written as the module writes it before the job is submitted.
    let dir = module.devnetStateDir("interrupted")
    let id = rid()
    var b = SpendBook(path: spendsPath(dir), cap: spendCap, keepMs: spendKeepMs)
    check b.begin(
      id,
      digestOf("blend_withdraw", BlockchainBlendWithdrawRequest(request_id: id).toCbor),
    ).isOk
    check b.save().isOk
    var inst = module.start(dir, testConfig()).expect("a start")
    check inst.statusKind(id) == K.Interrupted
    check inst.withdraw(id).unavailableCode == "request-interrupted"
    check inst.statusKind(id) == K.Interrupted
    discard inst.stop()
    let loaded = load(dir).expect("the records")
    check loaded[0].records.len == 1 and loaded[0].records[0].state == ssInterrupted

  test "the ten-minute minimum, shortened: young records stay, a full table is busy, an interrupted one never goes":
    let dir = module.devnetStateDir("keep")
    let old = rid()
    var b = SpendBook(path: spendsPath(dir), cap: spendCap, keepMs: spendKeepMs)
    check b.begin(old, newSeqWith(32, 1'u8)).isOk
    check b.save().isOk
    writeFile(dir / "lcn-test-hooks", "spend_keep_ms=4000\nspend_cap=3\n")
    var inst = module.start(dir, testConfig()).expect("a start")
    check inst.waitOnline()
    let r1 = rid()
    let r2 = rid()
    let r3 = rid()
    check inst.withdraw(r1).unavailableCode == "library-error"
    check inst.withdraw(r2).unavailableCode == "library-error"
    # Three records, all younger than the minimum or interrupted.
    check inst.withdraw(r3).unavailableCode == "busy"
    check inst.statusKind(r3) == K.Unknown
    sleep(4_500)
    check inst.withdraw(r3).unavailableCode == "library-error"
    check inst.statusKind(r1) == K.Unknown # evicted: the oldest finished one
    check inst.statusKind(r2) == K.Failed
    check inst.statusKind(old) == K.Interrupted
    sleep(4_500)
    check inst.withdraw(rid()).unavailableCode == "library-error"
    check inst.statusKind(r2) == K.Unknown
    check inst.statusKind(old) == K.Interrupted
    discard inst.stop()
    figures(dir)

  test "blend_withdraw's success path, from a stock result fed to the glue (G479)":
    # The library's entry fails at e0d79cc25 (ISSUES.md 217), so the
    # `withdrawn` arm is tested without it: the `withdraw_stub` hook gives
    # the glue a stock successful `BlendWithdrawal`, laid out as the
    # library's header has it, in place of the call.
    let dir = module.devnetStateDir("withdrawn")
    let hash = urandom(32)
    var hex = ""
    for x in hash:
      hex.add toHex(x).toLowerAscii
    writeFile(dir / "lcn-test-hooks", "withdraw_stub=" & hex & ":7\n")
    var inst = module.start(dir, testConfig()).expect("a start")
    check inst.waitOnline()
    let id = rid()
    let a = inst.withdraw(id)
    check a.kind == BlockchainBlendWithdrawResponseKind.Withdrawn
    if a.kind == BlockchainBlendWithdrawResponseKind.Withdrawn:
      check a.arm_Withdrawn.tx_hash == hash
      check a.arm_Withdrawn.unlocks_at_epoch == 7
    let s = inst.status(id)
    check s.kind == K.Withdrawn
    if s.kind == K.Withdrawn:
      check s.arm_Withdrawn.tx_hash == hash
      check s.arm_Withdrawn.unlocks_at_epoch == 7
    # The same id again: the recorded answer; the library is not called again.
    let again = inst.withdraw(id)
    check again.kind == BlockchainBlendWithdrawResponseKind.Withdrawn
    if again.kind == BlockchainBlendWithdrawResponseKind.Withdrawn:
      check again.arm_Withdrawn.tx_hash == hash
    discard inst.stop()
    check spendReport(dir).callTimes("blend_withdraw").len == 1
    let loaded = load(dir).expect("the records")
    check loaded[0].records.len == 1
    if loaded[0].records.len == 1:
      let r = loaded[0].records[0]
      check r.state == ssDone and r.outcome == soWithdrawn
      check r.hash == hash and r.unlocksAtEpoch == 7
    # Kept across a restart, with the hook gone.
    removeFile(dir / "lcn-test-hooks")
    var inst2 = module.start(dir, testConfig()).expect("a second start")
    check inst2.statusKind(id) == K.Withdrawn
    discard inst2.stop()

  test "a record that cannot be written: refused before the library, the id free again":
    # The record's new file cannot be made: a directory holds its name
    # (`spends.cbor.tmp-<pid>`; the node runs in this process). The store
    # worker's write fails, the spend is refused `spend-record-failed` before
    # the library is called, and its id stays free: once the name is free,
    # the same id runs.
    let dir = module.devnetStateDir("unwritable")
    var inst = module.start(dir, testConfig()).expect("a start")
    check inst.waitOnline()
    let blocker = spendsPath(dir) & ".tmp-" & $getCurrentProcessId()
    createDir(blocker)
    let id = rid()
    check inst.withdraw(id).unavailableCode == "spend-record-failed"
    check inst.statusKind(id) == K.Unknown
    removeDir(blocker)
    check inst.withdraw(id).unavailableCode == "library-error"
    check inst.statusKind(id) == K.Failed
    discard inst.stop()
    check spendReport(dir).callTimes("blend_withdraw").len == 1
    let loaded = load(dir).expect("the records")
    check loaded[0].records.len == 1 and loaded[0].records[0].state == ssFailed
