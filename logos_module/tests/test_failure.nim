## T8 (stepN-3-plan.md §6, §3.6): an inner node that stops by itself. The
## test sends its own process SIGINT, which the library's `SystemSig` service
## took at the start (the owner's (b) of 2026-11-22; T3): a real library
## shutdown, no hook. The node is this process's first, so its `SystemSig` is
## the one holding SIGINT (async-ctrlc takes it once per process; README,
## "Signals"). At the watchdog's next tick every node method answers
## `unavailable` with `node-stopped` and the module's own reason, and the
## Runtime hears of it once, through `report_failure`, with the library's
## message in the reason (RUN-0688, a module duty). The test stub completes that
## call as a Runtime does, on a thread that never entered the module library and
## with a status whose message the module copies (`lbtest.stubComplete`), so the
## completion's registration with the module's Nim runtime is tested (G339).

import std/[os, posix, strutils]
import unittest2
import support/lbtest

proc cSigaction(
  sig: cint, act, old: ptr Sigaction
): cint {.importc: "sigaction", header: "<signal.h>".}

proc sigintHandler(): pointer =
  var old: Sigaction
  doAssert cSigaction(SIGINT, nil, addr old) == 0
  cast[pointer](old.sa_handler)

let module = loadModule(buildModule())
armReportStub()

suite "T8 failure":
  test "a stopped inner node answers node-stopped and reports one failure":
    let dir = scratchDir("failure")
    writeFile(dir / "lcn-test-hooks", "watchdog_ms=300\n")
    let before = sigintHandler()
    var inst = module.start(dir, testConfig()).expect("a start")
    check inst.cryptarchia().kind == BlockchainCryptarchiaInfoResponseKind.Ok
    check reportCount.load == 0
    # Only with SystemSig's handler in place: SIGINT's default would end the test.
    let taken = sigintHandler()
    check taken != before
    check taken notin [cast[pointer](SIG_DFL), cast[pointer](SIG_IGN)]
    if taken == before or taken in [cast[pointer](SIG_DFL), cast[pointer](SIG_IGN)]:
      discard inst.stop()
      return
    # [IMPL] deployment_info's kept answer, served once the node stopped.
    let deployed = inst.typed(
      "deployment_info",
      BlockchainDeploymentInfoRequest(),
      BlockchainDeploymentInfoResponse,
    )
    check deployed.kind == BlockchainDeploymentInfoResponseKind.Ok
    check posix.kill(getpid(), SIGINT) == 0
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
    let still = inst.typed(
      "deployment_info",
      BlockchainDeploymentInfoRequest(),
      BlockchainDeploymentInfoResponse,
    )
    check still.kind == BlockchainDeploymentInfoResponseKind.Ok
    if still.kind == BlockchainDeploymentInfoResponseKind.Ok and
        deployed.kind == BlockchainDeploymentInfoResponseKind.Ok:
      check still.arm_Ok.protocol_names == deployed.arm_Ok.protocol_names
    let digestAfter = inst.typed(
      "fork_digest", BlockchainForkDigestRequest(), BlockchainForkDigestResponse
    )
    check digestAfter.kind == BlockchainForkDigestResponseKind.Unavailable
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
