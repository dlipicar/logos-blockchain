## T6 (stepN-3-plan.md §6): the single-node devnet. The standalone deployment
## and the devnet keystore placed in the state directory (0600) before the
## first start, with a 5 s bootstrap period: blocks are produced, the module's
## one line about the lowered period is on standard error, the events arrive
## with rising slots and a consistent tip and LIB, `cryptarchia_info.height`
## rises, and the first processed block as the library serialized it maps to
## the event the module published.

import std/[os, strutils]
import unittest2
import support/lbtest
import ../events

let module = loadModule(buildModule())
armReportStub()

suite "T6 devnet":
  test "blocks, events and the bootstrap line":
    let dir = module.devnetStateDir("devnet")
    check fileMode(dir / "keystore.yaml") == 0o600
    clearEvents()
    let log = dir.parentDir / "devnet.stderr"
    captureStderr(log)
    var started = module.start(dir, testConfig())
    var inst: Instance
    if started.isOk:
      inst = started.get
      discard waitFor(
        "ten events",
        120.0,
        proc(): bool =
          eventsSeen() >= 10,
      )
    restoreStderr()
    check started.isOk
    if started.isErr:
      echo readFile(log)
      return
    let text = readFile(log)
    var lowered = 0
    for line in text.splitLines:
      if "[blockchain_module] cryptarchia.prolonged_bootstrap_period is 5 s, in place of" in
          line:
        inc lowered
    check lowered == 1
    let h1 = inst.cryptarchia().arm_Ok.height
    check waitFor(
      "a higher block",
      30.0,
      proc(): bool =
        inst.cryptarchia().arm_Ok.height > h1,
    )
    let info = inst.cryptarchia()
    check info.arm_Ok.mode.kind ==
      BlockchainCryptarchiaInfoResponseAROkModeChoiceKind.Online
    check eventsSeen() >= 10
    check eventsRefused() == 0
    var last = event(0)
    for i in 1 ..< eventsSeen():
      let e = event(i)
      check e.slot > last.slot
      check e.tip_slot >= e.lib_slot
      check e.slot <= e.tip_slot
      check e.header_id.len == 32 and e.tip.len == 32 and e.lib.len == 32
      last = e
    # The library's own JSON for the first block maps to the first event.
    let golden = dir / "lcn-test-hooks.first-block.json"
    check fileExists(golden)
    if fileExists(golden):
      let mapped = parseProcessedBlock(readFile(golden))
      check mapped.isOk
      if mapped.isOk:
        check mapped.get == event(0)
    echo "height ", inst.cryptarchia().arm_Ok.height, ", ", eventsSeen(), " events"
    discard inst.stop()
