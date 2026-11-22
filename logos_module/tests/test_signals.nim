## T3 (stepN-3-plan.md §6; H8, G340): the module leaves the host's signal
## dispositions alone. The sigaction of each signal, read in the test host
## before `_init`, after the node started and after `_destroy`, is unchanged.

import std/posix
import unittest2
import support/lbtest

let module = loadModule(buildModule())
armReportStub()

let watched = [
  ("SIGINT", SIGINT),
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

proc dispositions(): seq[Disposition] =
  for (_, sig) in watched:
    var old: Sigaction
    doAssert cSigaction(sig, nil, addr old) == 0
    result.add Disposition(handler: cast[pointer](old.sa_handler), flags: old.sa_flags)

proc same(stage: string, a, b: seq[Disposition]): bool =
  result = true
  for i, (name, _) in watched:
    if a[i] != b[i]:
      echo name, " changed ", stage, ": ", repr(a[i]), " -> ", repr(b[i])
      result = false

suite "T3 signals":
  test "the dispositions before, during and after the node":
    let before = dispositions()
    let dir = scratchDir("signals")
    var inst = module.start(dir, testConfig()).expect("a start")
    check inst.cryptarchia().kind == BlockchainCryptarchiaInfoResponseKind.Ok
    check same("by the start", before, dispositions())
    discard inst.stop()
    check same("by the destroy", before, dispositions())
