## T4 (stepN-3-plan.md §6; H4, H11; stepN-5-plan.md §7): the node takes
## nothing from the process's environment. The library reads its own names
## through clap (libenv.nim), and `_init` refuses each of them, empty or not,
## naming it, before any library call (I133). With other variables set to
## wrong values (the circuits directory, `HOME` pointing nowhere), the node
## binds the configured network port and no TCP port, gives blend the
## configured address (blend binds only with two members, test_ports), keeps
## its state in the state directory and logs at the configured level. v2:
## `participation_data` under the same environment, typed, its private
## directory gone after; `deployment_info` under it, describing the started
## node's chain; and `pow` (G474, Q3 (a)): `auto_claim: false` leaves
## auto-claim unarmed from the first read, `mining: true` mines, a failed
## `pow_start_mining` (a test hook) fails `_init`, and a toggle lasts until the
## next start (O4).

import std/[os, sequtils, strutils]
import unittest2
import support/[lbtest, testhelpers]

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
  test "[I133] each of the library's names, even empty, refuses _init and names it":
    let dir = scratchDir("refused")
    for i, name in libraryEnvNames:
      putEnv(name, if i mod 2 == 0: "" else: "1")
      let r = module.start(dir, testConfig())
      delEnv(name)
      check r.isErr
      if r.isErr:
        check ("the environment sets " & name & ",") in r.error.message.get("")
      else:
        var inst = r.get
        discard inst.stop()
    # Nothing was laid out: the refusal came first.
    check not dirExists(dir / "run")

  test "other variables change nothing":
    let elsewhere = scratchDir("elsewhere")
    let wrongCircuits = elsewhere / "circuits"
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
    var participation: BlockchainParticipationDataResponse
    var deployment: BlockchainDeploymentInfoResponse
    var node: BlockchainNodeInfoResponse
    if started.isOk:
      var inst = started.get
      answered = inst.cryptarchia().kind == BlockchainCryptarchiaInfoResponseKind.Ok
      participation = inst.typed(
        "participation_data",
        BlockchainParticipationDataRequest(),
        BlockchainParticipationDataResponse,
      )
      deployment = inst.typed(
        "deployment_info",
        BlockchainDeploymentInfoRequest(),
        BlockchainDeploymentInfoResponse,
      )
      node = inst.nodeInfo()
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
    # The library's HTTP API is not started (the owner's O5): no TCP listener.
    check tcpListeners(bound).len == 0
    # participation_data: typed, from the module's own configuration and keys,
    # and its private directory removed.
    check participation.kind == BlockchainParticipationDataResponseKind.Ok
    if participation.kind == BlockchainParticipationDataResponseKind.Ok:
      let p = participation.arm_Ok
      check p.stake_key.len == 32 and p.leader_funding_key.len == 32
      check p.blend.isSome
      if p.blend.isSome:
        check p.blend.get.locators == @["/ip4/127.0.0.1/udp/" & $blendPort & "/quic-v1"]
    else:
      echo "participation_data: ",
        participation.arm_Unavailable.code, " ", participation.arm_Unavailable.reason
    check toSeq(walkDir(dir)).filterIt("participation-" in it.path).len == 0
    # deployment_info: the deployment the node started with.
    check deployment.kind == BlockchainDeploymentInfoResponseKind.Ok
    check node.kind == BlockchainNodeInfoResponseKind.Ok
    if deployment.kind == BlockchainDeploymentInfoResponseKind.Ok and
        node.kind == BlockchainNodeInfoResponseKind.Ok:
      check deployment.arm_Ok.chain_id == node.arm_Ok.chain_id
    elif deployment.kind != BlockchainDeploymentInfoResponseKind.Ok:
      echo "deployment_info: ",
        deployment.arm_Unavailable.code, " ", deployment.arm_Unavailable.reason
    # The state is the state directory's: nothing went to the wrong places.
    check dirExists(dir / "node")
    var stored = 0
    for _ in walkDirRec(dir / "node"):
      inc stored
    check stored > 0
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

  test "[G474] auto_claim false: never armed, from the first read":
    var c = testConfig()
    c.pow = Opt.some(BlockchainConfigPow(auto_claim: Opt.some(false)))
    let dir = scratchDir("unarmed")
    var inst = module.start(dir, c).expect("a start")
    check "    targets: []" in readFile(dir / "run" / "user_config.yaml").splitLines
    let s = inst.typed(
      "pow_status", BlockchainPowStatusRequest(), BlockchainPowStatusResponse
    )
    check s.kind == BlockchainPowStatusResponseKind.Ok
    if s.kind == BlockchainPowStatusResponseKind.Ok:
      check not s.arm_Ok.auto_claim.armed
      check s.arm_Ok.auto_claim.targets.len == 0
      check not s.arm_Ok.mining
    discard inst.stop()

  test "[G474] mining: true mines; a failed pow_start_mining fails _init":
    var c = testConfig()
    c.pow = Opt.some(
      BlockchainConfigPow(mining: Opt.some(true), max_threads: Opt.some(1'u16))
    )
    let dir = scratchDir("mining")
    var inst = module.start(dir, c).expect("a start")
    let s = inst.typed(
      "pow_status", BlockchainPowStatusRequest(), BlockchainPowStatusResponse
    )
    check s.kind == BlockchainPowStatusResponseKind.Ok
    if s.kind == BlockchainPowStatusResponseKind.Ok:
      check s.arm_Ok.mining
    discard inst.stop()
    let failing = scratchDir("mining-fails")
    writeFile(failing / "lcn-test-hooks", "fail_start_mining=1\n")
    let r = module.start(failing, c)
    check r.isErr
    if r.isErr:
      echo "refused: ", r.error

  test "[O4] pow_start_mining and pow_stop_mining last until the next start and change no configuration":
    proc mining(inst: Instance): bool =
      let s = inst.typed(
        "pow_status", BlockchainPowStatusRequest(), BlockchainPowStatusResponse
      )
      doAssert s.kind == BlockchainPowStatusResponseKind.Ok, "pow_status"
      s.arm_Ok.mining

    for configured in [false, true]:
      var c = testConfig()
      # No auto-claim, so the library never stops mining by itself.
      c.pow = Opt.some(
        BlockchainConfigPow(
          mining: Opt.some(configured),
          max_threads: Opt.some(1'u16),
          auto_claim: Opt.some(false),
        )
      )
      let dir = scratchDir("toggle-" & $configured)
      let rendered = dir / "run" / "user_config.yaml"
      var inst = module.start(dir, c).expect("a start")
      let before = readFile(rendered)
      check inst.mining == configured
      if configured:
        check inst.typed(
          "pow_stop_mining",
          BlockchainPowStopMiningRequest(),
          BlockchainPowStopMiningResponse,
        ).kind == BlockchainPowStopMiningResponseKind.Ok
      else:
        check inst.typed(
          "pow_start_mining",
          BlockchainPowStartMiningRequest(),
          BlockchainPowStartMiningResponse,
        ).kind == BlockchainPowStartMiningResponseKind.Ok
      check inst.mining != configured
      check readFile(rendered) == before
      discard inst.stop()
      # The next start takes the configuration's value again.
      inst = module.start(dir, c).expect("a second start")
      check readFile(rendered) == before
      check inst.mining == configured
      discard inst.stop()
