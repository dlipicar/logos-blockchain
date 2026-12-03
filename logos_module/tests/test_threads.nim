## T7 (stepN-3-plan.md §6, §3.5, §3.6): the glue's workers under load and
## cancellation, and destroy with a job running, the spec's way (INTERFACE
## l.1955, l.2114-2115; spike F11). A test hook makes `network_info` slow
## (`network_slow_ms`, in the glue before the library's call); the counters
## are the glue's own, written at destroy by the test-hook build. `panic_job`
## makes a job panic on its worker: the call is answered, the worker goes on and
## destroy returns (G4 of the review of 2026-12-02).

import std/[os, posix, strutils, sysrand, times, typedthreads]
import unittest2
import generated/blockchain_module_types
import support/[fakeinvocation, lbtest, spendfile, spending]

let module = loadModule(buildModule())
armReportStub()

const
  slowMs = 3_000
  callers = 16

type Caller = object ## What a calling thread needs, without GC'd memory.
  dispatch: DispatchFn
  free: FreeFn
  ctx: ptr LogosModuleContext
  bare: array[32, char]
  ok: bool
  ms: float

var slots: array[callers, Caller]

proc caller(c: ptr Caller) {.thread.} =
  let t0 = epochTime()
  let r = call(c.dispatch, c.free, c.ctx, $cast[cstring](addr c.bare[0]), diag("{}"))
  c.ok = r.status.isOk
  c.ms = (epochTime() - t0) * 1e3

proc arm(i: int, inst: Instance, bare: string) =
  slots[i] =
    Caller(dispatch: inst.module.dispatch, free: inst.module.free, ctx: inst.ctx)
  for k, ch in bare:
    slots[i].bare[k] = ch

proc invoke(i: int, inst: Instance, bare: string): ptr FakeInvocation =
  result = prepareFake(i, bare, diag("{}"))
  submit(inst.module.asyncApi, inst.ctx, result)

proc mustSettle(fi: ptr FakeInvocation, what: string) =
  ## `fi` settles, or the process ends here: with a call that never ends,
  ## `destroy` waits for it for ever.
  if not fi.settledIn(30_000):
    echo what, " was never answered"
    flushFile(stdout)
    exitnow(1)

proc endedCancelled(fi: ptr FakeInvocation): bool =
  fi.settledIn(10_000) and fi.status.isErr and fi.status.error.code == ecCancelled

suite "T7 threads":
  test "load, cancellation and destroy with a job running":
    let dir = module.devnetStateDir("threads")
    writeFile(dir / "lcn-test-hooks", "network_slow_ms=" & $slowMs & "\n")
    clearEvents()
    var inst = module.start(dir, testConfig()).expect("a start")
    check waitFor(
      "events",
      120.0,
      proc(): bool =
        eventsSeen() >= 3,
    )

    # 16 threads at once; the one slow call holds a single worker.
    var threads: array[callers, Thread[ptr Caller]]
    arm(0, inst, "network_info")
    for i in 1 ..< callers:
      arm(i, inst, "cryptarchia_info")
    let eventsBefore = eventsSeen()
    for i in 0 ..< callers:
      createThread(threads[i], caller, addr slots[i])
    joinThreads(threads)
    let eventsDuring = eventsSeen() - eventsBefore
    var slowest = 0.0
    for i in 0 ..< callers:
      check slots[i].ok
      if i > 0:
        slowest = max(slowest, slots[i].ms)
    echo "slow call ",
      slots[0].ms.formatFloat(ffDecimal, 0),
      " ms; slowest other ",
      slowest.formatFloat(ffDecimal, 0),
      " ms; ",
      eventsDuring,
      " events meanwhile"
    check slots[0].ms >= float(slowMs)
    check slowest < float(slowMs)
    check eventsDuring > 0 # events keep flowing during calls

    # A queued call, cancelled: every worker holds a slow call.
    var busy: array[4, Thread[ptr Caller]]
    for i in 0 ..< 4:
      arm(i, inst, "network_info")
      createThread(busy[i], caller, addr slots[i])
    sleep(500)
    let queued = invoke(0, inst, "network_info")
    sleep(100)
    let t0 = epochTime()
    cancel(inst.module.asyncApi, inst.ctx, queued)
    check queued.endedCancelled
    check (epochTime() - t0) * 1e3 < float(slowMs) / 2
    check queued.exactlyOnce
    clearFake(queued)
    joinThreads(busy)
    for i in 0 ..< 4:
      check slots[i].ok

    # A running call, cancelled: it answers at once, its worker frees the result.
    let running = invoke(1, inst, "network_info")
    sleep(500)
    cancel(inst.module.asyncApi, inst.ctx, running)
    check running.endedCancelled
    check running.exactlyOnce
    clearFake(running)
    sleep(slowMs) # its worker returns from the slow call

    # Destroy with a job running: the invocation has ended, the job has not.
    let held = invoke(2, inst, "network_info")
    sleep(300)
    cancel(inst.module.asyncApi, inst.ctx, held)
    check held.endedCancelled
    clearFake(held)
    let ms = inst.stop()
    echo "destroy with a job running: ", ms.formatFloat(ffDecimal, 0), " ms"
    check ms >= float(slowMs) - 1_000
    let report = readReport(dir)
    echo "glue: ", report
    # The held job, and the watchdog's if a tick was in flight; each freed
    # once by its worker, as the earlier running cancel's was.
    let abandoned = report.counter("abandoned")
    check abandoned in 1 .. 2
    check report.counter("wait_ms") >= slowMs - 1_000
    check report.counter("abandoned_freed") == 1 + abandoned
    check report.counter("queued_cancelled") >= 1
    check report.counter("jobs_made") == report.counter("jobs_freed")
    check report.counter("copies_made") == report.counter("copies_freed")
    check report.counter("callbacks_after_close") >= 0
    check held.exactlyOnce
    # After destroy, a late post stops at the closed mark.
    check waitFor(
      "the late probe",
      5.0,
      proc(): bool =
        fileExists(dir / "lcn-test-hooks.late"),
    )
    check readFile(dir / "lcn-test-hooks.late").strip == "take=-1 take_event=-1"

  test "destroy with a long job running waits for it and abandons nothing (N-5.2)":
    # §4.3: a spend is never abandoned. `long_slow_ms` holds the long worker
    # in the glue before the library's call; destroy waits it out.
    let dir = module.devnetStateDir("threads-long")
    writeFile(dir / "lcn-test-hooks", "long_slow_ms=" & $slowMs & "\n")
    var inst = module.start(dir, testConfig()).expect("a start")
    let req = BlockchainBlendWithdrawRequest(request_id: urandom(16))
    let fi = prepareFake(3, "blend_withdraw", encode(req).expect("a request"))
    submit(inst.module.asyncApi, inst.ctx, fi)
    sleep(300)
    let ms = inst.stop()
    echo "destroy with a long job running: ", ms.formatFloat(ffDecimal, 0), " ms"
    check ms >= float(slowMs) - 500
    check fi.settledIn(1_000)
    check fi.exactlyOnce
    clearFake(fi)
    let report = readReport(dir)
    echo "glue: ", report
    check report.counter("abandoned") <= 1 # the watchdog's tick, if one was in flight
    check report.counter("jobs_made") == report.counter("jobs_freed")
    check spendReport(dir).callTimes("blend_withdraw").len == 1

  test "[G4] a job that panics is answered library-error; its worker goes on and destroy returns":
    let dir = module.devnetStateDir("threads-panic")
    writeFile(dir / "lcn-test-hooks", "panic_job=network\n")
    var inst = module.start(dir, testConfig()).expect("a start")
    # One after the other, more than there are short workers (4): a worker that
    # ended with its job would leave the fifth call queued.
    const panics = 6
    for i in 0 ..< panics:
      let fi = invoke(10 + i, inst, "network_info")
      fi.mustSettle("network_info " & $i)
      check fi.exactlyOnce
      check fi.status.isOk
      let r = BlockchainNetworkInfoResponse.decode(fi.responseOf)
      check r.isOk
      if r.isOk:
        check r.get.kind == BlockchainNetworkInfoResponseKind.Unavailable
        if r.get.kind == BlockchainNetworkInfoResponseKind.Unavailable:
          check r.get.arm_Unavailable.code == "library-error"
      clearFake(fi)
    # The other calls still answer, the node still runs.
    check inst.cryptarchia().kind == BlockchainCryptarchiaInfoResponseKind.Ok
    discard inst.stop()
    let report = readReport(dir)
    echo "glue: ", report
    check report.counter("jobs_made") == report.counter("jobs_freed")
    check report.counter("abandoned") <= 1 # the watchdog's tick, if one was in flight

  test "[G4] a spend whose job panics is recorded interrupted, and destroy returns":
    let dir = module.devnetStateDir("threads-panic-long")
    writeFile(dir / "lcn-test-hooks", "panic_job=long\n")
    var inst = module.start(dir, testConfig()).expect("a start")
    let id = urandom(16)
    # The long worker is one, and takes the second after the first's panic. The
    # third is the first again: its recorded answer, with no call made.
    for i, req in [id, urandom(16), id]:
      let fi = prepareFake(
        20 + i,
        "blend_withdraw",
        encode(BlockchainBlendWithdrawRequest(request_id: req)).expect("a request"),
      )
      submit(inst.module.asyncApi, inst.ctx, fi)
      fi.mustSettle("blend_withdraw " & $i)
      check fi.exactlyOnce
      check fi.status.isOk
      let r = BlockchainBlendWithdrawResponse.decode(fi.responseOf)
      check r.isOk
      if r.isOk:
        check r.get.kind == BlockchainBlendWithdrawResponseKind.Unavailable
        if r.get.kind == BlockchainBlendWithdrawResponseKind.Unavailable:
          # A panic may come after the post: never `failed`, "nothing was spent".
          check r.get.arm_Unavailable.code == "request-interrupted"
      clearFake(fi)
    check inst.statusKind(id) == BlockchainSpendStatusResponseKind.Interrupted
    discard inst.stop()
    check spendReport(dir).callTimes("blend_withdraw").len == 2
    let loaded = load(dir).expect("the records")
    check loaded[1] == 0 # written as interrupted, none left `running`
    check loaded[0].records.len == 2
    for r in loaded[0].records:
      check r.state == ssInterrupted
    let report = readReport(dir)
    echo "glue: ", report
    check report.counter("jobs_made") == report.counter("jobs_freed")
