## T3 (stepN-3-plan.md §6; H8, G340): the module leaves the host's signal
## dispositions alone, but for SIGINT. The sigaction of each other signal, read
## in the test host before `_init`, after the node started and after
## `_destroy`, is unchanged. SIGINT is the documented exception (the owner's
## (b) of 2026-11-22; README, "Signals"): the stock start runs the library's
## `SystemSig` service, whose handler (async-ctrlc, SIGINT only) takes the
## process's SIGINT at the start and keeps it after `_destroy`.

import std/posix
import unittest2
import support/lbtest

let module = loadModule(buildModule())
armReportStub()

let watched = [
  ("SIGTERM", SIGTERM),
  ("SIGHUP", SIGHUP),
  ("SIGPIPE", SIGPIPE),
  ("SIGCHLD", SIGCHLD),
  ("SIGSEGV", SIGSEGV),
  ("SIGBUS", SIGBUS),
  ("SIGUSR1", SIGUSR1),
  ("SIGUSR2", SIGUSR2),
]

proc cSigaction(
  sig: cint, act, old: ptr Sigaction
): cint {.importc: "sigaction", header: "<signal.h>".}

type Disposition = object
  handler: pointer
  flags: cint

proc disposition(sig: cint): Disposition =
  var old: Sigaction
  doAssert cSigaction(sig, nil, addr old) == 0
  Disposition(handler: cast[pointer](old.sa_handler), flags: old.sa_flags)

proc dispositions(): seq[Disposition] =
  for (_, sig) in watched:
    result.add disposition(sig)

proc same(stage: string, a, b: seq[Disposition]): bool =
  result = true
  for i, (name, _) in watched:
    if a[i] != b[i]:
      echo name, " changed ", stage, ": ", repr(a[i]), " -> ", repr(b[i])
      result = false

suite "T3 signals":
  test "the dispositions before, during and after the node":
    let before = dispositions()
    let intBefore = disposition(SIGINT)
    let dir = scratchDir("signals")
    var inst = module.start(dir, testConfig()).expect("a start")
    check inst.cryptarchia().kind == BlockchainCryptarchiaInfoResponseKind.Ok
    check same("by the start", before, dispositions())
    let intRunning = disposition(SIGINT)
    discard inst.stop()
    check same("by the destroy", before, dispositions())
    # SystemSig's handler: taken at the start, kept after the destroy.
    check intRunning != intBefore
    check intRunning.handler notin [cast[pointer](SIG_DFL), cast[pointer](SIG_IGN)]
    check disposition(SIGINT) == intRunning
