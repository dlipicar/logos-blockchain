## T18 (stepN-5-plan.md §7, §4.6): new nodes on the short-epoch devnet join
## Blend as core nodes. One node per process (G111), so each new node runs in
## a child: this binary again, started with `LBM_NODE2` set, driven over its
## standard input and output one line at a time (`call <method> <hex CBOR>`,
## `sockets`, `stop`; each answer one line after `@@ `). Its standard error
## goes to `node<n>.log` beside its state directory.
##
## Three nodes, not two: the deployment's genesis time is fixed (about 198
## days back on 2026-11-22), so the first block skips some 1.4 million short
## epochs, and the genesis declaration (node 1's provider id) is outside the
## active set from then on (Blend logs `members=0`). Node 1 cannot declare
## again (`DuplicateProviderId`), and the era's `minimum_network_size` is 2,
## so two new declarations are what makes Blend start. Nodes 2 and 3 sync
## from node 1 (`initial_peers`); node 1 funds each one's Blend ZK key with
## the minimum stake and its SDP funding key with a fee; each joins Blend as
## a core node, and both bind their blend ports once both declarations are
## active. Node 2's withdrawal answers the library's refusal (ISSUES.md 217).

import std/[os, osproc, posix, streams, strutils, times]
import unittest2
import generated/blockchain_module_types
import support/[lbtest, spending]

const tag = "@@ "

func hexOf(b: openArray[byte]): string =
  for x in b:
    result.add toHex(x).toLowerAscii

func bytesOf(s: string): seq[byte] =
  for i in countup(0, s.len - 2, 2):
    result.add byte(parseHexInt(s[i .. i + 1]))

# The child ------------------------------------------------------------------------

proc say(s: string) =
  stdout.write(tag & s & "\n")
  stdout.flushFile

proc node2Main() =
  let dir = getEnv("LBM_NODE2_DIR")
  let fd = posix.open(
    cstring(dir.parentDir / getEnv("LBM_NODE2_LOG")),
    O_WRONLY or O_CREAT or O_TRUNC,
    0o600,
  )
  if fd >= 0:
    discard dup2(fd, 2)
  let m = loadModule(getEnv("LBM_NODE2_LIB"))
  armReportStub()
  let cfg = BlockchainConfigRoot.decode(bytesOf(getEnv("LBM_NODE2_CONFIG"))).expect(
      "node 2's configuration"
    )
  let started = m.start(dir, cfg)
  if started.isErr:
    say "err start"
    exitnow(1)
  var inst = started.get
  say "ready"
  while true:
    var line: string
    if not stdin.readLine(line):
      line = "stop"
    let f = line.splitWhitespace
    if f.len == 0:
      continue
    case f[0]
    of "call":
      let c = call(
        m.dispatch,
        m.free,
        inst.ctx,
        f[1],
        (if f.len > 2: bytesOf(f[2]) else: diag("{}")),
      )
      if c.status.isOk:
        say "ok " & hexOf(c.response)
      else:
        say "err " & $c.code
    of "sockets":
      var parts: seq[string]
      for s in sockets():
        parts.add s.proto & ":" & $s.port
      say "sockets " & parts.join(",")
    else:
      let ms = inst.stop()
      say "stopped " & $int(ms)
      exitnow(0)

if existsEnv("LBM_NODE2"):
  node2Main()

# The parent -----------------------------------------------------------------------

let lib = buildModule()
let module = loadModule(lib)
armReportStub()

type Node2 = object
  p: Process
  name: string ## "node 2", "node 3"

proc answer(n: Node2): string =
  let o = n.p.outputStream
  while true:
    let l = o.readLine
    if l.startsWith(tag):
      return l[tag.len .. ^1]

proc ask(n: Node2, line: string): string =
  n.p.inputStream.writeLine(line)
  n.p.inputStream.flush
  n.answer

proc typed2[Q](n: Node2, bare: string, req: Q, A: typedesc): A =
  let r = n.ask("call " & bare & " " & hexOf(encode(req).expect("a request")))
  doAssert r.startsWith("ok "), bare & ": " & r
  A.decode(bytesOf(r[3 .. ^1])).expect("a response")

proc startNode2(n: int, dir: string, cfg: BlockchainConfigRoot): Node2 =
  ## Node `n` in a child; its log is `node<n>.log` beside `dir`.
  putEnv("LBM_NODE2", "1")
  putEnv("LBM_NODE2_LIB", lib)
  putEnv("LBM_NODE2_DIR", dir)
  putEnv("LBM_NODE2_LOG", "node" & $n & ".log")
  putEnv("LBM_NODE2_CONFIG", hexOf(encode(cfg).expect("the child's configuration")))
  result.p = startProcess(getAppFilename(), options = {poStdErrToStdOut})
  result.name = "node " & $n
  for k in [
    "LBM_NODE2", "LBM_NODE2_LIB", "LBM_NODE2_DIR", "LBM_NODE2_LOG", "LBM_NODE2_CONFIG"
  ]:
    delEnv(k)
  doAssert result.answer == "ready",
    result.name & " did not start; see node" & $n & ".log"

proc info2(n: Node2): BlockchainCryptarchiaInfoResponse =
  n.typed2(
    "cryptarchia_info",
    BlockchainCryptarchiaInfoRequest(),
    BlockchainCryptarchiaInfoResponse,
  )

proc notes2(n: Node2, key: seq[byte]): seq[BlockchainWalletNote] =
  let r = n.typed2(
    "wallet_notes",
    BlockchainWalletNotesRequest(address: key),
    BlockchainWalletNotesResponse,
  )
  if r.kind == BlockchainWalletNotesResponseKind.Ok:
    return r.arm_Ok.notes

proc blendState(r: BlockchainBlendStatusResponse): string =
  if r.kind == BlockchainBlendStatusResponseKind.Ok:
    $r.arm_Ok.declaration_state.kind
  else:
    $r.kind

proc blendStatus2(n: Node2): BlockchainBlendStatusResponse =
  n.typed2(
    "blend_status", BlockchainBlendStatusRequest(), BlockchainBlendStatusResponse
  )

proc hasUdp(n: Node2, port: int): bool =
  ("udp:" & $port) in n.ask("sockets").split({' ', ','})

suite "T18 two nodes":
  test "two new nodes sync, are funded, join Blend as core nodes and bind their blend ports":
    let dir1 = module.devnetStateDir("two-1")
    let cfg1 = shortConfig()
    var n1 = module.start(dir1, cfg1).expect("node 1")
    check n1.waitOnline()
    let w = n1.wallet()

    # Nodes 2 and 3: each its own keystore (the library's, made at its first
    # start), the same deployment, node 1 as its one peer.
    let peer = @["/ip4/127.0.0.1/udp/" & $cfg1.network.port & "/quic-v1"]
    var cfgs: seq[BlockchainConfigRoot]
    var dirs: seq[string]
    var kids: seq[Node2]
    for n in 2 .. 3:
      var c = shortConfig()
      c.network.initial_peers = Opt.some(peer)
      let d = scratchDir("two-" & $n)
      cfgs.add c
      dirs.add d
      kids.add startNode2(n, d, c)
    for k in kids:
      let kid = k
      check waitFor(
        kid.name & " online and level with node 1",
        180.0,
        proc(): bool =
          let a = n1.cryptarchia()
          let b = kid.info2()
          a.kind == BlockchainCryptarchiaInfoResponseKind.Ok and
            b.kind == BlockchainCryptarchiaInfoResponseKind.Ok and
            b.arm_Ok.mode.kind ==
            BlockchainCryptarchiaInfoResponseAROkModeChoiceKind.Online and
            b.arm_Ok.height + 2 >= a.arm_Ok.height and b.arm_Ok.height > 0,
      )

    # Funds for each: the minimum stake on its Blend ZK key, a fee on its SDP
    # funding key; all from node 1's stake, one transfer at a time, each
    # with room in the epoch (`epochRoom`, ISSUES.md 220: one sent near the
    # change was removed by the next epoch's first block, Mac orc-release).
    # The declarations too: the library funds them the same way.
    let req = n1.typed(
      "blend_requirements",
      BlockchainBlendRequirementsRequest(),
      BlockchainBlendRequirementsResponse,
    )
    check req.kind == BlockchainBlendRequirementsResponseKind.Ok
    let stake =
      if req.kind == BlockchainBlendRequirementsResponseKind.Ok:
        req.arm_Ok.minimum_stake
      else:
        1'u64
    echo "minimum stake: ", stake
    if req.kind == BlockchainBlendRequirementsResponseKind.Ok:
      echo "activation delay (epochs): ", req.arm_Ok.declaration_activation_delay_epochs
    for i, k in kids:
      let zk = keystoreKey(dirs[i], "BlendZk")
      let sdp = keystoreKey(dirs[i], "SdpFunding")
      let f1 = rid()
      check n1.epochRoom()
      check n1.transfer(f1, w.stake, zk, stake).kind ==
        BlockchainTransferFundsResponseKind.Submitted
      check n1.waitIncluded(f1, 120.0)
      let f2 = rid()
      check n1.epochRoom()
      check n1.transfer(f2, w.stake, sdp, 1_000_000).kind ==
        BlockchainTransferFundsResponseKind.Submitted
      check n1.waitIncluded(f2, 120.0)
      let kid = k
      check waitFor(
        kid.name & "'s wallet",
        120.0,
        proc(): bool =
          kid.notes2(zk).len == 1 and kid.notes2(sdp).len == 1,
      )

    # The joins: declared, and the records say so.
    var ports: seq[int]
    for i, k in kids:
      let port = int(cfgs[i].blend.port)
      ports.add port
      let jid = rid()
      # One clock (node 1's time_info); the child's wallet funds the
      # declaration, so its tip.
      let kid = k
      check n1.epochRoom(
        tipOf = proc(): uint64 =
          let c = kid.info2
          if c.kind == BlockchainCryptarchiaInfoResponseKind.Ok: c.arm_Ok.slot else: 0
      )
      let j = k.typed2(
        "blend_join_as_core_node",
        BlockchainBlendJoinAsCoreNodeRequest(
          request_id: jid, locator: "/ip4/127.0.0.1/udp/" & $port & "/quic-v1"
        ),
        BlockchainBlendJoinAsCoreNodeResponse,
      )
      check j.kind == BlockchainBlendJoinAsCoreNodeResponseKind.Declared
      if j.kind != BlockchainBlendJoinAsCoreNodeResponseKind.Declared:
        echo k.name,
          "'s blend_join_as_core_node: ", j.unavailableCode, " ",
          j.arm_Unavailable.reason
      let js = k.typed2(
        "spend_status",
        BlockchainSpendStatusRequest(request_id: jid),
        BlockchainSpendStatusResponse,
      )
      check js.kind == BlockchainSpendStatusResponseKind.Declared

    # Blend starts once its membership reaches the era's minimum network
    # size: both declarations active, after the activation delay. Each change
    # of a declaration state and of the nodes' sockets is echoed, with the
    # seconds since the last join and node 1's height.
    let t0 = epochTime()
    var last = newSeq[string](kids.len * 2)
    check waitFor(
      "nodes 2 and 3's blend ports",
      240.0,
      proc(): bool =
        let at = $int(epochTime() - t0) & " s, height " & $n1.height & ": "
        var bound = true
        for i, k in kids:
          let st = k.blendStatus2.blendState
          let so = k.ask("sockets")
          if st != last[2 * i]:
            echo at, k.name, "'s declaration ", st
            last[2 * i] = st
          if so != last[2 * i + 1]:
            echo at, k.name, "'s ", so, " (blend port ", ports[i], ")"
            last[2 * i + 1] = so
          if ("udp:" & $ports[i]) notin so.split({' ', ','}):
            bound = false
        bound,
    )
    var mine: seq[string]
    for k in sockets():
      mine.add k.proto & ":" & $k.port
    echo "node 1's sockets ",
      mine.join(","), " (its blend port ", cfg1.blend.port, ", not a member)"

    # The withdrawal: the library's entry fails at 0.4.0 (445493b01; ISSUES.md 217).
    let wid = rid()
    let wd = kids[0].typed2(
      "blend_withdraw",
      BlockchainBlendWithdrawRequest(request_id: wid),
      BlockchainBlendWithdrawResponse,
    )
    check wd.unavailableCode == "library-error"
    if wd.unavailableCode != "library-error":
      tripwire(
        "217",
        "blend_withdraw answered " & $wd.kind & ", not unavailable library-error.",
      )

    for k in kids:
      check k.ask("stop").startsWith("stopped")
      check k.p.waitForExit(30_000) == 0
      k.p.close
    discard n1.stop()
