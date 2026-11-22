## T8 (stepN-3-plan.md §6, §3.6): an inner node that stops by itself. A test
## hook (`lb_test_stop_services`, `-d:lcnTestHooks`) shuts Overwatch down from
## a worker at the watchdog's next tick; then every node method answers
## `unavailable` with `node-stopped` and the module's own reason, and the
## Runtime hears of it once, through `report_failure`, with the library's
## message in the reason (RUN-0688, a module duty). The test stub completes that
## call as a Runtime does, on a thread that never entered the module library and
## with a status whose message the module copies (`lbtest.stubComplete`), so the
## completion's registration with the module's Nim runtime is tested (G339).

import std/[os, strutils]
import unittest2
import support/lbtest

let module = loadModule(buildModule())
armReportStub()

suite "T8 failure":
  test "a stopped inner node answers node-stopped and reports one failure":
    let dir = scratchDir("failure")
    writeFile(dir / "lcn-test-hooks", "watchdog_ms=300\nstop_file=1\n")
    var inst = module.start(dir, testConfig()).expect("a start")
    check inst.cryptarchia().kind == BlockchainCryptarchiaInfoResponseKind.Ok
    check reportCount.load == 0
    writeFile(dir / "lcn-test-stop", "")
    check waitFor(
      "the report",
      60.0,
      proc(): bool =
        reportCount.load >= 1,
    )
    let c = inst.cryptarchia()
    check c.kind == BlockchainCryptarchiaInfoResponseKind.Unavailable
    check c.arm_Unavailable.code == "node-stopped"
    check c.arm_Unavailable.reason == "the node has stopped"
    let n = inst.network()
    check n.kind == BlockchainNetworkInfoResponseKind.Unavailable
    check n.arm_Unavailable.code == "node-stopped"
    let i = inst.nodeInfo()
    check i.kind == BlockchainNodeInfoResponseKind.Unavailable
    check i.arm_Unavailable.code == "node-stopped"
    sleep(1_500) # more watchdog ticks: still one report
    check reportCount.load == 1
    check submitCount.load == 1
    check wrongMethods.load == 0
    check waitFor(
      "the completion",
      10.0,
      proc(): bool =
        completions.load == 1,
    )
    let reason = reportedReason()
    echo "report_failure reason: ", reason
    check reason.startsWith("the blockchain node stopped by itself: ")
    check reason.len > "the blockchain node stopped by itself: ".len
    let ms = inst.stop()
    echo "destroy after the stop: ", ms.formatFloat(ffDecimal, 1), " ms"
