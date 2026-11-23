## T16 (stepN-5-plan.md §7, §4.3, §4.4): the long worker. A test hook makes
## every long job sleep first (`long_slow_ms`, in the glue before the
## library's call), so a spend is running, or queued behind one, for as long
## as a case needs. Reads answer meanwhile; spends run one at a time; a full
## queue is `busy`; a cancelled spend is never abandoned; destroy waits for
## the running one, and its outcome survives the restart.

import std/[os, strutils, times]
import unittest2
import ../spends
import ../generated/blockchain_module_types
import support/[fakeinvocation, lbtest, spending]

let module = loadModule(buildModule())
armReportStub()

const slowMs = 2_000

type K = BlockchainSpendStatusResponseKind

proc invoke[Q](inst: Instance, slot: int, bare: string, req: Q): ptr FakeInvocation =
  result = prepareFake(slot, bare, encode(req).expect("a request"))
  submit(inst.module.asyncApi, inst.ctx, result)

proc transferReq(
    id, src, dst: seq[byte], amount: uint64
): BlockchainTransferFundsRequest =
  BlockchainTransferFundsRequest(
    request_id: id,
    change_public_key: src,
    funding_public_keys: @[src],
    recipient_public_key: dst,
    amount: amount,
  )

proc endedCancelled(fi: ptr FakeInvocation): bool =
  fi.settledIn(10_000) and fi.status.isErr and fi.status.error.code == ecCancelled

proc answered(fi: ptr FakeInvocation, ms: int): bool =
  fi.settledIn(ms) and fi.status.isOk

proc onDisk(dir: string, id: seq[byte]): string =
  ## The record's state in `spends.cbor` as written, read without `load`
  ## (which would mark a running record interrupted).
  let p = spendsPath(dir)
  if not fileExists(p):
    return "no file"
  let recs = decodeBook(cast[seq[byte]](readFile(p)))
  if recs.isErr:
    return "unreadable: " & recs.error
  for r in recs.get:
    if r.id == id:
      return $r.state
  "no record"

suite "T16 long calls":
  test "the long worker: reads meanwhile, one spend at a time, busy, cancellation, destroy":
    let dir = module.devnetStateDir("long")
    writeFile(dir / "lcn-test-hooks", "long_slow_ms=" & $slowMs & "\n")
    let cfg = shortConfig()
    var inst = module.start(dir, cfg).expect("a start")
    check inst.waitOnline()
    let w = inst.wallet()
    check w.empty.len >= 2
    if w.empty.len < 2:
      discard inst.stop()
      return

    # A spend running; reads answer, and its record is on disk, `running`.
    let id1 = rid()
    check inst.epochRoom(uint64(8 + slowMs div 1000)) # the hook holds it slowMs first
    let t1 =
      inst.invoke(0, "transfer_funds", transferReq(id1, w.stake, w.empty[0], 100))
    sleep(300)
    let r0 = epochTime()
    discard inst.cryptarchia()
    discard inst.notesOf(w.stake)
    let readMs = (epochTime() - r0) * 1e3
    echo "two reads during a spend: ", readMs.formatFloat(ffDecimal, 0), " ms"
    check readMs < float(slowMs) / 2
    check onDisk(dir, id1) == "ssRunning"
    check inst.statusKind(id1) == K.Running
    check t1.answered(slowMs + 10_000)
    let a1 = BlockchainTransferFundsResponse.decode(t1.responseOf).expect("a response")
    check a1.kind == BlockchainTransferFundsResponseKind.Submitted
    check t1.exactlyOnce
    clearFake(t1)
    check onDisk(dir, id1) == "ssDone"
    # The stake's one note is spent with change: the next spend from it
    # waits for this one's block.
    check inst.waitIncluded(id1)

    # Two spends at once run one after the other.
    let s0 = epochTime()
    let w1 = inst.invoke(
      1, "blend_withdraw", BlockchainBlendWithdrawRequest(request_id: rid())
    )
    let w2 = inst.invoke(
      2, "blend_withdraw", BlockchainBlendWithdrawRequest(request_id: rid())
    )
    check w1.answered(slowMs + 10_000)
    let first = (epochTime() - s0) * 1e3
    check w2.answered(slowMs + 10_000)
    let second = (epochTime() - s0) * 1e3
    echo "two spends: ",
      first.formatFloat(ffDecimal, 0), " ms, ", second.formatFloat(ffDecimal, 0), " ms"
    check second >= 2.0 * float(slowMs) - 200
    clearFake(w1)
    clearFake(w2)

    # One running and eight queued: the next is `busy`, with no record.
    var held: seq[ptr FakeInvocation]
    for k in 0 ..< 9:
      held.add inst.invoke(
        10 + k, "blend_withdraw", BlockchainBlendWithdrawRequest(request_id: rid())
      )
    sleep(300)
    let idBusy = rid()
    check inst.withdraw(idBusy).unavailableCode == "busy"
    check inst.statusKind(idBusy) == K.Unknown
    for fi in held:
      check fi.answered(10 * slowMs + 10_000)
      clearFake(fi)

    # A running spend, cancelled: CANCELLED now, and the spend still happens.
    let id2 = rid()
    check inst.epochRoom(uint64(8 + slowMs div 1000))
    let t2 =
      inst.invoke(3, "transfer_funds", transferReq(id2, w.stake, w.empty[0], 200))
    sleep(500)
    cancel(inst.module.asyncApi, inst.ctx, t2)
    check t2.endedCancelled
    check t2.exactlyOnce
    clearFake(t2)
    check waitFor(
      "the cancelled spend's outcome",
      float(slowMs) / 1e3 + 90.0,
      proc(): bool =
        inst.statusKind(id2) == K.Included,
    )

    # A queued spend, cancelled: removed, recorded `cancelled`, never spent.
    let lead = inst.invoke(
      4, "blend_withdraw", BlockchainBlendWithdrawRequest(request_id: rid())
    )
    sleep(300)
    let id3 = rid()
    let t3 =
      inst.invoke(5, "transfer_funds", transferReq(id3, w.stake, w.empty[1], 777))
    sleep(300)
    cancel(inst.module.asyncApi, inst.ctx, t3)
    check t3.endedCancelled
    clearFake(t3)
    let s3 = inst.status(id3)
    check s3.kind == K.Failed
    if s3.kind == K.Failed:
      check s3.arm_Failed.code == "cancelled"
    check lead.answered(slowMs + 10_000)
    clearFake(lead)
    sleep(2 * slowMs)
    check inst.balanceOf(w.empty[1]) == 0
    # Its id answers `cancelled` again; the spend is not retried.
    let again = inst.transfer(id3, w.stake, w.empty[1], 777)
    check again.unavailableCode == "cancelled"

    # Destroy with a spend running: it waits, and the outcome is recorded.
    let id4 = rid()
    let t4 =
      inst.invoke(6, "transfer_funds", transferReq(id4, w.stake, w.empty[0], 300))
    sleep(300)
    let ms = inst.stop()
    echo "destroy with a spend running: ", ms.formatFloat(ffDecimal, 0), " ms"
    check ms >= float(slowMs) - 500
    check t4.settledIn(1_000)
    clearFake(t4)
    check onDisk(dir, id4) == "ssDone"
    var inst2 = module.start(dir, cfg).expect("a second start")
    check inst2.statusKind(id4) in {K.Submitted, K.Included}
    check inst2.statusKind(id2) in {K.Submitted, K.Included}
    discard inst2.stop()
