## T14 (stepN-5-plan.md §7, §4.9; DECISIONS G470): v2's events on the single-node
## devnet. Every processed block gives `new_block_event` beside v1's
## `chain_progress_event`, unchanged (the same header, parent, slot and
## transaction count, in the same order), and the node knows each block it
## names; the LIB gives `lib_event`, heights rising. The glue's test hooks
## end each stream once, as the library's NULL would, and turn one payload
## into a malformed one: the module subscribes again, counted, the events go
## on, and the malformed payload is dropped and counted, never published.

import std/[os, strutils]
import unittest2
import support/lbtest

let module = loadModule(buildModule())
armReportStub()

proc moduleCounter(dir, name: string): int =
  let p = dir / "lcn-test-hooks.module"
  if fileExists(p):
    readFile(p).strip.counter(name)
  else:
    -1

suite "T14 events v2":
  test "new_block_event and lib_event, beside v1's event; stream ends and a malformed payload":
    let dir = module.devnetStateDir("events-v2")
    # The 3rd processed block is malformed, the 6th ends its stream; the 1st
    # LIB block ends its stream.
    writeFile(
      dir / "lcn-test-hooks", "block_stream_faults=6,3\nlib_stream_faults=1,0\n"
    )
    clearEvents()
    var inst = module.start(dir, testConfig()).expect("a start")
    check waitFor(
      "twelve blocks",
      180.0,
      proc(): bool =
        newBlocksSeen() >= 12 and eventsSeen() >= 12,
    )
    check waitFor(
      "two LIB events after the LIB stream's end",
      300.0,
      proc(): bool =
        libEventsSeen() >= 2,
    )
    # The node knows each block an event names.
    let named = newBlockEvent(newBlocksSeen() - 1)
    let r = inst.typed(
      "block_events",
      BlockchainBlockEventsRequest(header_id: named.header_id),
      BlockchainBlockEventsResponse,
    )
    check r.kind == BlockchainBlockEventsResponseKind.Ok
    discard inst.stop()
    check eventsRefused() == 0
    # One for one with v1's event, in order: both dropped together for the
    # malformed payload, both lost with the faked end.
    check eventsSeen() == newBlocksSeen()
    var last = 0'u64
    for i in 0 ..< min(eventsSeen(), newBlocksSeen()):
      let p = event(i)
      let b = newBlockEvent(i)
      checkpoint "block " & $i
      check b.header_id == p.header_id
      check b.parent_id == p.parent_id
      check b.slot == p.slot
      check uint32(b.transactions.len) == p.transactions
      for h in b.transactions:
        check h.len == 32
      if i > 0:
        check b.slot > last
      last = b.slot
    var height = 0'u64
    for i in 0 ..< libEventsSeen():
      let l = libEvent(i)
      check l.header_id.len == 32
      if i > 0:
        check l.height > height
      height = l.height
    echo newBlocksSeen(),
      " new_block_event, ",
      eventsSeen(),
      " chain_progress_event, ",
      libEventsSeen(),
      " lib_event"
    check moduleCounter(dir, "resubscribes") == 2
    check moduleCounter(dir, "events_dropped") == 1
    echo "module: ", readFile(dir / "lcn-test-hooks.module").strip
