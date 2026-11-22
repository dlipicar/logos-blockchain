## T4 (stepN-3-plan.md §6; H4, H11): the node takes nothing from the process's
## environment. With the variables the library's binary reads set to wrong
## values and `HOME` pointing nowhere, the node binds the configured network
## port, gives blend the configured address (blend binds only with two
## members, test_ports), keeps its state in the state directory and logs at
## the configured level.

import std/[os, sequtils, strutils]
import unittest2
import support/lbtest

let module = loadModule(buildModule())
armReportStub()

func plain(s: string): string =
  ## `s` without ANSI escape sequences, each level word padded by spaces.
  var i = 0
  while i < s.len:
    if s[i] == '\e' and i + 1 < s.len and s[i + 1] == '[':
      i += 2
      while i < s.len and s[i] notin {'@' .. '~'}:
        inc i
      inc i
      result.add ' '
    else:
      result.add s[i]
      inc i
  result.add ' '

suite "T4 environment":
  test "wrong variables change nothing":
    let elsewhere = scratchDir("elsewhere")
    let wrongState = elsewhere / "state"
    let wrongCircuits = elsewhere / "circuits"
    putEnv("NET_PORT", "1")
    putEnv("STATE_PATH", wrongState)
    putEnv("LOG_LEVEL", "TRACE")
    putEnv("DEPLOYMENT", elsewhere / "deployment.yaml")
    putEnv("HTTP_HOST", "0.0.0.0:8080")
    putEnv("LOGOS_BLOCKCHAIN_CIRCUITS", wrongCircuits)
    putEnv("HOME", elsewhere / "nowhere")
    let port = freePort()
    let blendPort = freePort()
    let dir = scratchDir("environment")
    let log = dir.parentDir / "environment.stderr"
    captureStderr(log)
    let started = module.start(
      dir,
      testConfig(
        port = port,
        blendPort = blendPort,
        level = BlockchainConfigLogLevelChoiceKind.Warn,
      ),
    )
    var answered = false
    var bound: seq[Sock]
    if started.isOk:
      var inst = started.get
      answered = inst.cryptarchia().kind == BlockchainCryptarchiaInfoResponseKind.Ok
      discard waitFor(
        "the network port",
        60.0,
        proc(): bool =
          sockets().anyIt(it.port == int(port)),
      )
      bound = sockets()
      discard inst.stop()
    restoreStderr()
    let text = readFile(log)
    check started.isOk
    if started.isErr:
      echo text
      return
    check answered
    check bound.anyIt(it.port == int(port) and it.address == "127.0.0.1")
    # Blend binds only with two members (test_ports): its port is checked in
    # the configuration the library was given.
    check ("listening_address: \"/ip4/127.0.0.1/udp/" & $blendPort & "/quic-v1\"") in
      readFile(dir / "run" / "user_config.yaml")
    check bound.allIt(it.port != 1 and it.port != 8080)
    # The state is the state directory's: nothing went to the wrong places.
    check dirExists(dir / "node")
    var stored = 0
    for _ in walkDirRec(dir / "node"):
      inc stored
    check stored > 0
    check not dirExists(wrongState)
    check not dirExists(wrongCircuits)
    check not dirExists(elsewhere / "nowhere")
    # WARN: the library's INFO, DEBUG and TRACE lines are not written, and its
    # WARN and ERROR lines are (shutdown always logs some ERROR lines; which
    # warnings come first depends on the platform and the timing). The
    # module's own lines carry its prefix.
    var leveled, warned = 0
    for raw in text.splitLines:
      let line = raw.plain
      if line.startsWith("[blockchain_module]"):
        continue
      if " WARN " in line or " ERROR " in line:
        inc warned
      for word in [" INFO ", " DEBUG ", " TRACE "]:
        if word in line:
          inc leveled
          if leveled <= 5:
            echo "below WARN: ", line
    check leveled == 0
    check warned > 0
