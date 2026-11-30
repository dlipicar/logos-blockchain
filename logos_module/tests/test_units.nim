## The module's pure parts, with no node (stepN-3-plan.md §3.2's mapping, §3.3,
## §3.4): `check` and `render`, the processed-block mapping, the keystore's
## file helpers; v2's (stepN-5-plan.md §4.2, §4.9): the strict JSON reader,
## the JSON mappings on synthetic values of the library's shapes, and the
## participation file's reader; I133's list of the library's environment names
## against the pinned source; N-5.2's (stepN-5-plan.md §4.4): the spend
## records, their digest and file, the wallet's refusal texts against the
## source, and the JSON the module writes for `wallet_fund_tx` and
## `submit_signed_transaction`, read back by `jreads`; N-5.3's (§4.5): the
## title rule and the keystore's `public_keys:` lines.

import
  std/[
    algorithm, exitprocs, monotimes, os, osproc, posix, random, sequtils, sets,
    strutils, times,
  ]
import unittest2
import logos_sdk_common/testing/lockcheck
import logos_sdk_common/cbor
import
  ../[
    deployment, digest, events, jmaps, jreads, jwrite, keys, keystore, libenv, ljson,
    participation, spends, userconfig,
  ]
import ../generated/blockchain_module_types
import ../fixtures/flatten
import ../generated/blockchain_module_configuration_types
import ./support/[loopback, synthetic]

# [IMPL] The run's own directory under TMPDIR: every case's files go in it, and
# it goes when the run ends, with whatever a case left (two never removed
# theirs, and a case that raises skips its own removal).
let unitsTmp = getTempDir() / ("lbm-units-" & $getCurrentProcessId())
addExitProc(
  proc() =
    try:
      removeDir(unitsTmp)
    except OSError:
      discard
)

func cfg(): BlockchainConfigRoot =
  ## Static NAT on loopback, as every suite's configuration (loopback.nim).
  BlockchainConfigRoot(
    deployment: BlockchainConfigRootDeploymentChoice(
      kind: BlockchainConfigRootDeploymentChoiceKind.Built_in
    ),
    network: BlockchainConfigNetwork(
      listen_host: "127.0.0.1",
      port: 3000,
      nat: BlockchainConfigNetworkNatChoice(
        kind: BlockchainConfigNetworkNatChoiceKind.Static
      ),
      external_address: Opt.some("/ip4/127.0.0.1/udp/3000/quic-v1"),
    ),
    blend: BlockchainConfigBlend(port: 3400),
    time: BlockchainConfigTime(ntp_server: "127.0.0.1:9"),
  )

template refused(c: BlockchainConfigRoot, words: string) =
  let r = check(c)
  check r.isErr
  if r.isErr:
    check words in r.error

suite "check":
  test "the base configuration passes":
    check check(cfg()).isOk

  test "listen_host must be IPv4":
    for bad in ["::1", "localhost", "127.0.0.01", "256.1.1.1", "1.2.3", ""]:
      var c = cfg()
      c.network.listen_host = bad
      refused(c, "IPv4")

  test "ports":
    var c = cfg()
    c.network.port = 0
    refused(c, "network.port")
    c = cfg()
    c.blend.port = 0
    refused(c, "blend.port")
    c = cfg()
    c.blend.port = c.network.port
    refused(c, "differ")

  test "initial peers":
    var c = cfg()
    c.network.initial_peers = Opt.some(@["not a multiaddr"])
    refused(c, "multiaddr")
    var many: seq[string]
    for i in 0 .. maxInitialPeers:
      many.add "/ip4/127.0.0.1/udp/" & $(4000 + i) & "/quic-v1"
    c.network.initial_peers = Opt.some(many)
    refused(c, "more than")

  test "nat and external_address go together":
    var c = cfg()
    c.network.external_address = Opt.none(string)
    refused(c, "needs network.external_address")
    c.network.external_address = Opt.some("/ip4/1.2.3.4/udp/3000/quic-v1")
    check check(c).isOk
    c = cfg()
    c.network.nat = BlockchainConfigNetworkNatChoice(
      kind: BlockchainConfigNetworkNatChoiceKind.Traversal
    )
    refused(c, "only taken")

  test "time":
    var c = cfg()
    for bad in ["127.0.0.1", "host:0", "host:65536", "a b:1", ":9"]:
      c.time.ntp_server = bad
      refused(c, "host:port")
    for good in ["127.0.0.1:9", "pool.example:123", "[::1]:123"]:
      c.time.ntp_server = good
      check check(c).isOk
    c = cfg()
    c.time.update_interval = Opt.some(0'u32)
    refused(c, "update_interval")
    c.time.update_interval = Opt.some(maxUpdateInterval + 1)
    refused(c, "update_interval")

  test "bootstrap period, log filter, threads, deployment":
    var c = cfg()
    c.cryptarchia = Opt.some(
      BlockchainConfigCryptarchia(prolonged_bootstrap_period: maxBootstrapPeriod + 1)
    )
    refused(c, "prolonged_bootstrap_period")
    c = cfg()
    c.log = Opt.some(
      BlockchainConfigLog(
        level:
          BlockchainConfigLogLevelChoice(kind: BlockchainConfigLogLevelChoiceKind.Info),
        filter: Opt.some("libp2p=loud"),
      )
    )
    refused(c, "invalid level")
    c = cfg()
    c.deployment = BlockchainConfigRootDeploymentChoice(
      kind: BlockchainConfigRootDeploymentChoiceKind.blockchain_config_Deployment_file,
      arm_blockchain_config_Deployment_file:
        BlockchainConfigDeploymentFile(file: "relative.yaml"),
    )
    refused(c, "absolute")

  test "[G474] pow bounds":
    var c = cfg()
    for bad in [
      BlockchainConfigPow(max_threads: Opt.some(0'u16)),
      BlockchainConfigPow(max_threads: Opt.some(65'u16)),
      BlockchainConfigPow(max_tickets_per_block: Opt.some(0'u16)),
      BlockchainConfigPow(max_tickets_per_block: Opt.some(65'u16)),
      BlockchainConfigPow(claim_tick_seconds: Opt.some(0'u32)),
      BlockchainConfigPow(claim_tick_seconds: Opt.some(86401'u32)),
    ]:
      c.pow = Opt.some(bad)
      refused(c, "pow.")
    c.pow = Opt.some(
      BlockchainConfigPow(
        max_threads: Opt.some(64'u16),
        max_tickets_per_block: Opt.some(1'u16),
        claim_tick_seconds: Opt.some(86400'u32),
      )
    )
    check check(c).isOk

suite "render":
  test "version first, the state directory's paths, standard error only":
    var c = cfg()
    c.network.initial_peers = Opt.some(
      @["/ip4/10.0.0.1/udp/3000/quic-v1/p2p/12D3KooWPeer", "/dns4/x/udp/1/quic-v1"]
    )
    c.cryptarchia = Opt.some(BlockchainConfigCryptarchia(prolonged_bootstrap_period: 5))
    c.time.update_interval = Opt.some(3600'u32)
    c.log = Opt.some(
      BlockchainConfigLog(
        level:
          BlockchainConfigLogLevelChoice(kind: BlockchainConfigLogLevelChoiceKind.Warn),
        filter: Opt.some("libp2p=debug, info"),
      )
    )
    let r = render(c, "/state", "0.3.2")
    let lines = r.yaml.splitLines
    check lines[0] == "version: \"0.3.2\""
    check "  keystore: \"/state/keystore.yaml\"" in lines
    check "  base_folder: \"/state/node\"" in lines
    check "      host: \"127.0.0.1\"" in lines
    check "      port: 3000" in lines
    check "        type: static" in lines
    check "        external_address: \"/ip4/127.0.0.1/udp/3000/quic-v1\"" in lines
    check "      listening_address: \"/ip4/127.0.0.1/udp/3400/quic-v1\"" in lines
    check "        peers: [\"12D3KooWPeer\"]" in lines
    check "      prolonged_bootstrap_period: \"5s\"" in lines
    check "    server: \"127.0.0.1:9\"" in lines
    check "    update_interval: \"3600s\"" in lines
    # [IMPL] the owner's (b): the HTTP API on loopback, a port the system picks.
    let api = lines.find("api:")
    check api >= 0
    if api >= 0:
      check lines[api + 1 .. api + 2] ==
        @["  backend:", "    listen_address: \"127.0.0.1:0\""]
    # cors_origins and allowed_hosts keep the library's defaults (none).
    check "cors_origins" notin r.yaml
    check "allowed_hosts" notin r.yaml
    for sink in ["file", "loki", "gelf", "otlp"]:
      check ("    " & sink & ": null") in lines
    check "    stdout: false" in lines
    check "    stderr: true" in lines
    check "  level: \"WARN\"" in lines
    check "      \"libp2p\": \"DEBUG\"" in lines
    check "      \"*\": \"INFO\"" in lines
    check r.bootstrapPeriod == Opt.some(5'u32)

  test "[G474] pow: only the fields set, never a bare `pow:`":
    check "pow:" notin render(cfg(), "/state", "v").yaml
    var c = cfg()
    c.pow = Opt.some(BlockchainConfigPow(mining: Opt.some(true)))
    check "pow:" notin render(c, "/state", "v").yaml # mining is a call, not a field
    c.pow = Opt.some(BlockchainConfigPow(auto_claim: Opt.some(true)))
    check "pow:" notin render(c, "/state", "v").yaml # the keystore's target stands
    c.pow = Opt.some(
      BlockchainConfigPow(
        max_threads: Opt.some(2'u16),
        max_tickets_per_block: Opt.some(3'u16),
        auto_claim: Opt.some(false),
        claim_tick_seconds: Opt.some(30'u32),
      )
    )
    let lines = render(c, "/state", "v").yaml.splitLines
    let at = lines.find("pow:")
    check at >= 0
    if at >= 0:
      check lines[at + 1 .. at + 8] ==
        @[
          "  mining:", "    max_threads: 2", "    max_tickets_per_block: 3",
          "  auto_claim:", "    targets: []", "    tick:", "      unit: seconds",
          "      value: 30",
        ]

  test "quoted scalars cannot open a new key":
    var c = cfg()
    c.network.listen_host = "127.0.0.1"
    let r = render(c, "/state\n  injected: 1", "v\"x")
    check "injected: 1" notin r.yaml.splitLines.mapIt(it.strip)
    check r.yaml.splitLines[0] == "version: \"v\\\"x\""

suite "loopback only":
  # What lbtest.start enforces before a suite's node starts: no traversal,
  # nothing off loopback, the offline time server.
  test "the suites' configuration passes, typed and rendered":
    check loopbackOnly(cfg()).isOk
    check renderedLoopbackOnly(render(cfg(), "/state", "v").yaml).isOk

  test "traversal is refused, typed and rendered":
    var c = cfg()
    c.network.nat = BlockchainConfigNetworkNatChoice(
      kind: BlockchainConfigNetworkNatChoiceKind.Traversal
    )
    c.network.external_address = Opt.none(string)
    check loopbackOnly(c).isErr
    let r = render(c, "/state", "v").yaml
    check "        type: traversal" in r.splitLines
    check renderedLoopbackOnly(r).isErr

  test "anything off loopback or another time server is refused":
    var c = cfg()
    c.network.listen_host = "0.0.0.0"
    check loopbackOnly(c).isErr
    check renderedLoopbackOnly(render(c, "/state", "v").yaml).isErr
    c = cfg()
    c.network.external_address = Opt.some("/ip4/192.168.1.10/udp/3000/quic-v1")
    check loopbackOnly(c).isErr
    check renderedLoopbackOnly(render(c, "/state", "v").yaml).isErr
    c = cfg()
    c.network.initial_peers = Opt.some(@["/ip4/10.0.0.1/udp/3000/quic-v1"])
    check loopbackOnly(c).isErr
    c = cfg()
    c.time.ntp_server = "192.168.1.1:123"
    check loopbackOnly(c).isErr
    check renderedLoopbackOnly(render(c, "/state", "v").yaml).isErr

  test "a configuration with no nat block is refused":
    # Sparse: the library's default (traversal) would apply.
    var lines: seq[string]
    for l in render(cfg(), "/state", "v").yaml.splitLines:
      if l.strip notin ["nat:", "type: static"] and
          not l.strip.startsWith("external_address:"):
        lines.add l
    check renderedLoopbackOnly(lines.join("\n")).isErr

suite "events":
  const
    a = "11".repeat(32)
    b = "22".repeat(32)
    t = "33".repeat(32)
    l = "44".repeat(32)
  func blk(header, rest: string): string =
    "{\"block\":{\"header\":" & header &
      ",\"uncle_headers\":[],\"transactions\":[{},{}]}," & rest & "}"
  let
    header =
      "{\"id\":\"" & a & "\",\"parent_block\":\"" & b &
      "\",\"slot\":7,\"body_root\":\"00\",\"proof_of_leadership\":{}}"
    tail = "\"tip\":\"" & t & "\",\"tip_slot\":9,\"lib\":\"" & l & "\",\"lib_slot\":3"

  test "a processed block maps field by field":
    let e = parseProcessedBlock(blk(header, tail))
    check e.isOk
    let v = e.get
    check v.header_id == newSeqWith(32, 0x11'u8)
    check v.parent_id == newSeqWith(32, 0x22'u8)
    check v.slot == 7
    check v.transactions == 2
    check v.tip == newSeqWith(32, 0x33'u8)
    check v.tip_slot == 9
    check v.lib == newSeqWith(32, 0x44'u8)
    check v.lib_slot == 3

  test "a malformed block is dropped, never half filled":
    check parseProcessedBlock("not json").isErr
    check parseProcessedBlock(blk(header.replace(a, "zz"), tail)).isErr
    check parseProcessedBlock(blk(header.replace("\"slot\":7", "\"slot\":-1"), tail)).isErr
    check parseProcessedBlock(blk(header, tail.replace("\"lib_slot\":3", "\"x\":3"))).isErr
    check parseProcessedBlock(blk(header.replace(a, a & "11"), tail)).isErr

suite "keystore":
  setup:
    let dir = unitsTmp / "keystore"
    removeDir(dir)
    createDir(dir)
  teardown:
    removeDir(dir)

  test "layOut makes node/, run/ and prover/ 0700 and removes a crashed key generation and a key method's copy":
    createDir(dir / ".keygen-abcdef")
    writeFile(dir / "keystore.yaml.tmp", "a copy")
    writeFile(dir / "keystore.yaml.other", "not a copy")
    check layOut(dir).isOk
    check not dirExists(dir / ".keygen-abcdef")
    check not fileExists(dir / "keystore.yaml.tmp")
    check fileExists(dir / "keystore.yaml.other")
    check proverLogPath(dir) == dir / "prover" / "MyLogFile.log"
    var st: Stat
    for d in ["node", "run", "prover"]:
      check posix.stat(cstring(dir / d), st) == 0
      check (int(st.st_mode) and 0o777) == 0o700

  test "configVersion reads the library's first key":
    let kg = makeKeygenDir(dir).get
    writeFile(kg / generatedConfig, "version: '0.3.2'\nkms: {}\n")
    check configVersion(kg) == Result[string, string].ok("0.3.2")
    writeFile(kg / generatedConfig, "kms: {}\n")
    check configVersion(kg).isErr
    removeKeygenDir(kg)
    check not dirExists(kg)

  test "writePrivate makes a 0600 file and replaces it whole":
    let p = dir / "f.yaml"
    check writePrivate(p, "one").isOk
    check writePrivate(p, "two").isOk
    check readFile(p) == "two"
    var st: Stat
    check posix.stat(cstring(p), st) == 0
    check (int(st.st_mode) and 0o777) == 0o600
    # One new-file name (n5-2b): a leftover is replaced, and none stays.
    check tmpOf(p) == p & ".tmp"
    writeFile(tmpOf(p), "left by a kill")
    check writeDurable(p, "three").isOk
    check readFile(p) == "three" and not fileExists(tmpOf(p))

  test "installKeystore refuses to replace a keystore":
    let kg = makeKeygenDir(dir).get
    writeFile(kg / keystoreName, "made")
    check installKeystore(kg, dir).isOk
    check readFile(keystorePath(dir)) == "made"
    let kg2 = makeKeygenDir(dir).get
    writeFile(kg2 / keystoreName, "again")
    check installKeystore(kg2, dir).isErr
    check readFile(keystorePath(dir)) == "made"

  test "boundLog empties the prover's log in place, past its bound only":
    # The logger's way: opened once in append mode, a flush after each line
    # (C's "a", as rapidsnark's std::ofstream with ios::app).
    let p = dir / "MyLogFile.log"
    check boundLog(p, 100) == Result[bool, string].ok(false) # no file yet
    var f = open(p, fmAppend)
    f.write(repeat('x', 100))
    f.flushFile()
    check boundLog(p, 100) == Result[bool, string].ok(false) # at the bound
    check getFileSize(p) == 100
    f.write("y")
    f.flushFile()
    check boundLog(p, 100) == Result[bool, string].ok(true)
    check getFileSize(p) == 0
    # The writer's next line starts at the beginning: no hole is left.
    f.write("next line\n")
    f.flushFile()
    f.close()
    check readFile(p) == "next line\n"

  test "boundLog never follows a link and leaves anything but a file alone":
    let target = dir / "target"
    writeFile(target, repeat('x', 1000))
    createSymlink(target, dir / "link.log")
    check boundLog(dir / "link.log", 10).isErr
    check getFileSize(target) == 1000
    createDir(dir / "dir.log")
    check boundLog(dir / "dir.log", 10).isErr
    check mkfifo(cstring(dir / "fifo.log"), 0o600) == 0
    check boundLog(dir / "fifo.log", 10).isErr # no reader: not blocked

  test "peerIdOf and filterEntries":
    check peerIdOf("/ip4/1.2.3.4/udp/1/quic-v1/p2p/12D3") == Opt.some("12D3")
    check peerIdOf("/ip4/1.2.3.4/udp/1/quic-v1").isNone
    check peerIdOf("/p2p/").isNone
    check filterEntries("a=info,b=TRACE").get == @[("a", "INFO"), ("b", "TRACE")]
    check filterEntries("a=,b").isErr
    check filterEntries("").isErr

suite "the deployment digest (G441)":
  func hex(d: Sha256Digest): string =
    for b in d:
      result.add b.toHex(2).toLowerAscii

  test "BearSSL's SHA-256 gives the NIST vectors (FIPS 180-4 examples)":
    check hex(sha256("")) ==
      "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"
    check hex(sha256("abc")) ==
      "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
    check hex(sha256("abcdbcdecdefdefgefghfghighijhijkijkljklmklmnlmnomnopnopq")) ==
      "248d6a61d20638b8e5c026930c3e6039a33ce45964ff2167f6ecedd419db06c1"
    check hex(sha256('a'.repeat(1_000_000))) ==
      "cdc76e5c9914fb9281a1c7e284d73e67f1809a48a497200e046d39ccc7112cd0"

suite "the deployment with sha256 set (G441)":
  template refusedFor(bytes, words: string) =
    let r = selfContained(bytes)
    check r.isErr
    if r.isErr:
      check words in r.error

  test "self-contained: plain YAML and other tags pass":
    check selfContained("").isOk
    check selfContained("eras:\n  0: !V1\n    blend: 1\n").isOk
    check selfContained("a: 50%\nb: !V1 100%\nc: 'x % y'\n  %d\n").isOk
    check selfContained("a: !!str x\nb: ! y\n").isOk

  test "self-contained: every spelling that could build an include is refused":
    refusedFor("eras:\n  0: !include era.yaml\n", "an !include at line 2")
    refusedFor("a: !!include x\n", "an !include")
    # A directive: %TAG builds the tag from a handle; %YAML too is refused.
    refusedFor(
      "%TAG !e! !inc\n---\na: !e!lude x.yaml\n",
      "a directive (a line that starts with %) at line 1",
    )
    refusedFor("a: 1\n%YAML 1.2\n", "a directive (a line that starts with %) at line 2")
    refusedFor("a: 1\r%TAG ! !\n", "a directive")
    refusedFor("a: !<!incl> x.yaml\n", "a verbatim tag (!<)")
    refusedFor("a: !<tag:yaml.org,2002:str> x\n", "a verbatim tag")
    refusedFor("a: !incl%75de x.yaml\n", "a % in a tag")
    refusedFor("a: !%69nclude x\n", "a % in a tag")
    refusedFor("\xEF\xBB\xBFa: 1\n", "a UTF-8 byte order mark at line 1")
    refusedFor("a: 1\n\xEF\xBB\xBFb: 2\n", "a UTF-8 byte order mark at line 2")
    refusedFor("\xFF\xFEa\x00:\x00", "a UTF-16 or UTF-32 byte")
    refusedFor("\xFE\xFF\x00a\x00:", "a UTF-16 or UTF-32 byte")
    refusedFor("\x00\x00\xFE\xFF\x00\x00\x00a", "a NUL byte")
    refusedFor("a\x00:\x00 \x001\x00", "a NUL byte") # UTF-16 with no mark
    refusedFor("a: 1\x00\n", "a NUL byte")

  test "the size bound, on the descriptor read":
    let dir = unitsTmp / "deployment"
    createDir(dir)
    let f = dir / "deployment.yaml"
    writeFile(f, "a".repeat(16))
    check readBounded(f, limit = 16).get == "a".repeat(16)
    check "is larger than 15 bytes" in readBounded(f, limit = 15).error
    writeFile(f, "a".repeat(maxDeploymentBytes))
    check readBounded(f).get.len == maxDeploymentBytes
    writeFile(f, "a".repeat(maxDeploymentBytes + 1))
    check "is larger than 4194304 bytes" in readBounded(f).error
    writeFile(f, "")
    check readBounded(f).get == ""
    check "is not a regular file" in readBounded(dir).error
    check "cannot open" in readBounded(dir / "absent.yaml").error
    let fifo = dir / "fifo"
    check posix.mkfifo(cstring(fifo), 0o600) == 0
    check "is not a regular file" in readBounded(fifo).error
    removeDir(dir)

  test "the flattened standalone deployment: the library's files, self-contained":
    let made = flattened()
    check made.isOk
    check made.get == readFile(flatDeployment)
    check selfContained(made.get).isOk
    check "!include" in readFile(nodeFiles / "standalone-deployment-config.yaml")
    check selfContained(readFile(nodeFiles / "standalone-deployment-config.yaml")).isErr

suite "the installed SDK (N-3.4)":
  ## tools/install_sdk.sh puts one SDK revision into nimbledeps/ (logos-core-nim
  ## DECISIONS G434) and records the core commit it came from. The module has no
  ## lock until the extraction, so this checks what a lock check cannot yet: one
  ## `logos_sdk` install, the one nimble.paths names, `lcn-gen` built from it, and
  ## the same commit as `LCN_CORE`, whose `src` and `tests` T9 puts beside it.
  const moduleDir = currentSourcePath().parentDir.parentDir
  let deps = moduleDir / "nimbledeps"

  test "one install, the one nimble.paths names, and lcn-gen from it":
    if not fileExists(moduleDir / "nimble.paths"):
      echo "  no nimble.paths: the SDK comes from LCN_CORE (config.nims), nothing to check"
      skip()
    else:
      var named: seq[Install]
      for path in nimblePaths(readFile(moduleDir / "nimble.paths")):
        var install: Install
        if installOf(path, install) and install.name == "logos_sdk":
          named.add install
      check named.len == 1
      var installed: seq[string]
      for kind, path in walkDir(deps / "pkgs2"):
        if kind == pcDir and path.extractFilename.startsWith("logos_sdk-"):
          installed.add path.extractFilename
      check installed.len == 1
      if named.len == 1 and installed.len == 1:
        let dir = named[0].dir
        check dir.extractFilename == installed[0]
        let gen = expandFilename(deps / "bin" / "lcn-gen")
        check gen.startsWith(expandFilename(dir) & "/")

  test "the recorded core commit, and LCN_CORE's":
    if not fileExists(moduleDir / "nimble.paths"):
      skip()
    else:
      let recorded = readFile(deps / "logos_sdk.core-commit").strip
      check recorded.len == 40 and recorded.allCharsInSet(HexDigits)
      let core = getEnv("LCN_CORE")
      if core.len > 0:
        let (head, code) =
          execCmdEx(quoteShellCommand(["git", "-C", core, "rev-parse", "HEAD"]))
        check code == 0
        check head.strip == recorded

suite "I133 the library's environment names":
  ## libenv.nim's list against the pinned library source: every clap `env =`
  ## attribute under the node binary's sources, where the library's readers
  ## (`InitArgs`, `build_run_config_from_env`) take them from, and under the C
  ## bindings.
  const moduleDir = currentSourcePath().parentDir.parentDir

  func envAttributes(text: string): seq[string] =
    ## The NAME of each `env = "NAME"` whose `env` is a whole word.
    var i = text.find("env")
    while i >= 0:
      let whole =
        (i == 0 or text[i - 1] notin IdentChars) and
        (i + 3 >= text.len or text[i + 3] notin IdentChars)
      var j = i + 3
      while j < text.len and text[j] in Whitespace:
        inc j
      if whole and j < text.len and text[j] == '=':
        inc j
        while j < text.len and text[j] in Whitespace:
          inc j
        if j < text.len and text[j] == '"':
          let close = text.find('"', j + 1)
          if close > j:
            let name = text[j + 1 ..< close]
            if name.len > 0 and name.allCharsInSet({'A' .. 'Z', '0' .. '9', '_'}):
              result.add name
      i = text.find("env", i + 3)

  test "the scanner: whole words only, quoted upper-case names":
    check envAttributes("#[arg(long, env = \"NET_PORT\")]") == @["NET_PORT"]
    check envAttributes("not(target_env = \"msvc\")").len == 0
    check envAttributes("`#[clap(env = \"...\")]`").len == 0
    check envAttributes("env=\"A\" env =\n \"B_2\"") == @["A", "B_2"]

  test "the list is sorted, unique, and every name the source declares":
    var sorted = @libraryEnvNames
    sorted.sort()
    check @libraryEnvNames == sorted
    check sorted.deduplicate(isSorted = true).len == libraryEnvNames.len
    var found: HashSet[string]
    var files = 0
    for root in ["nodes/node/binary/src", "c-bindings/src"]:
      for path in walkDirRec(moduleDir.parentDir / root):
        if path.endsWith(".rs") and "/tests/" notin path and
            not path.endsWith("/tests.rs"):
          inc files
          for name in envAttributes(readFile(path)):
            found.incl name
    check files > 0
    check found == toHashSet(libraryEnvNames)
    let config = readFile(moduleDir.parentDir / "nodes/node/binary/src/config/mod.rs")
    check toHashSet(envAttributes(config)) == toHashSet(libraryEnvNames)

  test "presence counts, an empty value too":
    for name in libraryEnvNames:
      check not existsEnv(name)
    check libraryEnvPresent().isNone
    putEnv("NET_PORT", "")
    check libraryEnvPresent() == Opt.some("NET_PORT")
    check "NET_PORT" in libraryEnvRefusal("NET_PORT")
    delEnv("NET_PORT")
    putEnv("STATE_PATH", "/nowhere")
    check libraryEnvPresent() == Opt.some("STATE_PATH")
    delEnv("STATE_PATH")
    check libraryEnvPresent().isNone

# v2 (stepN-5-plan.md §4.2, §4.9) ------------------------------------------------------

suite "ljson":
  test "a u64 up to 2^64-1, and not past it":
    check parsed("[" & u64max & "]").list("x").get[0].u64("x").get == high(uint64)
    check parsed("[" & u64over & "]").list("x").get[0].u64("x").isErr
    check parsed("[-1]").list("x").get[0].u64("x").isErr
    check parsed("[1.0]").list("x").get[0].u64("x").isErr
    check parsed("[1e3]").list("x").get[0].u64("x").isErr

  test "RFC 8259 only, a duplicate key refused, the depth bounded":
    for bad in [
      "{\"a\":1,\"a\":2}", "[1,]", "01", "[01]", "\"\\ud800\"", "{a:1}", "[1] x", "'a'",
      "[NaN]", "\"a\tb\"",
    ]:
      check parseStrict(bad).isErr
    check parseStrict("[".repeat(maxDepth + 2) & "]".repeat(maxDepth + 2)).isErr
    check parseStrict("[".repeat(maxDepth) & "]".repeat(maxDepth)).isOk

  test "arrays of bytes kept packed; other arrays as nodes":
    let n = parsed("{\"m\":[0,255,7],\"e\":[],\"x\":[1,256],\"f\":[1.5,2]}")
    check n.get("m").packed and n.get("m").byteArray("m", 3).get == @[0'u8, 255, 7]
    check n.get("m").byteArray("m", 4).isErr
    check n.get("e").byteArray("e").get.len == 0
    check n.get("x").byteArray("x").isErr and n.get("x").list("x").get.len == 2
    check n.get("f").byteArray("f").isErr
    check n.get("m").list("m").get[1].u64("m").get == 255

  test "a big object's duplicate key found":
    var o = "{"
    for i in 0 ..< 2000:
      o.add "\"" & $i & "\":1,"
    check parseStrict(o & "\"17\":2}").isErr
    check parseStrict(o & "\"x\":2}").isOk

suite "jreads":
  test "a block with every operation and proof maps field by field":
    let b = parsed(coreBlock(@[tx()])).readBlock("block")
    check b.isOk
    let v = b.get
    check v.header.parent == newSeqWith(32, 0x02'u8)
    check v.header.slot == 7
    check v.header.leader_proof.proof.len == 128
    check v.uncles.len == 1 and v.uncles[0].header.slot == 6
    check v.signature == newSeqWith(64, 0x5f'u8)
    check v.transactions.len == 1
    let t = v.transactions[0]
    check t.fork_digest == newSeqWith(32, 0xfd'u8)
    check t.ops.len == 11
    check t.ops.mapIt(it.op.kind) ==
      @[
        BlockchainOpKind.blockchain_Transfer_op,
        BlockchainOpKind.blockchain_Channel_config_op,
        BlockchainOpKind.blockchain_Channel_inscribe_op,
        BlockchainOpKind.blockchain_Channel_deposit_op,
        BlockchainOpKind.blockchain_Channel_withdraw_op,
        BlockchainOpKind.blockchain_Channel_transfer_op,
        BlockchainOpKind.blockchain_Sdp_declare_op,
        BlockchainOpKind.blockchain_Sdp_withdraw_op,
        BlockchainOpKind.blockchain_Sdp_active_op,
        BlockchainOpKind.blockchain_Leader_claim_op,
        BlockchainOpKind.blockchain_Pow_claim_op,
      ]
    check t.ops[0].op.arm_blockchain_Transfer_op.outputs[0].value == high(uint64)
    check t.ops[1].op.arm_blockchain_Channel_config_op.posting_timeframe == high(uint32)
    check t.ops[1].op.arm_blockchain_Channel_config_op.transfer_threshold == high(
      uint16
    )
    check t.ops[2].op.arm_blockchain_Channel_inscribe_op.inscription == @[0xca'u8, 0xfe]
    check t.ops[3].op.arm_blockchain_Channel_deposit_op.metadata == @[7'u8, 7, 7]
    check t.ops[6].op.arm_blockchain_Sdp_declare_op.service_type == "blend"
    check t.ops[7].op.arm_blockchain_Sdp_withdraw_op.nonce == high(uint64)
    let act = t.ops[8].op.arm_blockchain_Sdp_active_op.activity
    check act.epoch == 9 and act.quota_proof.pi_b.len == 64
    check t.ops[10].op.arm_blockchain_Pow_claim_op.block_hash == newSeqWith(32, 255'u8)
    let ms = t.ops[1].proof.arm_blockchain_Channel_multi_sig_proof.signatures
    check ms.mapIt(it.key_index) == @[0'u16, 7]
    check t.ops[4].proof.arm_blockchain_Channel_multi_sig_proof.signatures.len == 0
    check t.ops[5].proof.arm_blockchain_Channel_multi_sig_proof.signatures[0].key_index ==
      65535
    check t.ops[6].proof.kind == BlockchainOpProofKind.blockchain_Zk_and_ed25519_proof
    check t.ops[9].proof.arm_blockchain_Leader_claim_proof.proof.len == 128
    check t.ops[10].proof.kind == BlockchainOpProofKind.blockchain_No_proof
    check encode(v).isOk

  test "unknown or malformed output fails closed, never half filled":
    let unknownOp = op(99, "{}")
    check parsed(tx(@[unknownOp], @["{\"None\":null}"])).readTransaction("t").isErr
    check parsed(tx(allOps, allProofs[0 .. ^2])).readTransaction("t").isErr
    check parsed(tx(@[allOps[0]], @["\"None\""])).readTransaction("t").isErr
    check parsed(tx(@[allOps[0]], @["{\"Other\":1}"])).readTransaction("t").isErr
    check parsed(tx(@[allOps[0]], @["{\"ZkSig\":1,\"PoC\":2}"]))
      .readTransaction("t").isErr
    let extra = allOps[7].replace("\"nonce\":", "\"new_member\":1,\"nonce\":")
    check parsed(tx(@[extra], @[allProofs[7]])).readTransaction("t").isErr
    let over = allOps[7].replace(u64max, u64over)
    check parsed(tx(@[over], @[allProofs[7]])).readTransaction("t").isErr
    let badKey = allProofs[1].replace("\"7\"", "\"07\"")
    check parsed(tx(@[allOps[1]], @[badKey])).readTransaction("t").isErr
    let shortHash = allOps[10].replace(ints(32, 255), ints(31, 255))
    check parsed(tx(@[shortHash], @[allProofs[10]])).readTransaction("t").isErr
    let otherService = allOps[6].replace("\"BN\"", "\"DA\"")
    check parsed(tx(@[otherService], @[allProofs[6]])).readTransaction("t").isErr
    # the node API's form, the stream's: a `hash`, a header `id`, no signature
    check parsed(streamTx()).readTransaction("t").isErr
    check parsed(coreBlock(@[], streamHeader())).readBlock("b").isErr
    check parsed(streamBlock(@[])).readBlock("b").isErr
    # the signature: required, 64 bytes
    check parsed(coreBlock(@[]).replace(hx("5f", 64), hx("5f", 63)))
      .readBlock("b").isErr
    check parsed(coreBlock(@[]).replace("\"" & hx("5f", 64) & "\"", "null"))
      .readBlock("b").isErr
    check parsed(coreBlock(@[]).replace(",\"signature\":\"" & hx("5f", 64) & "\"", ""))
      .readBlock("b").isErr

  test "an unreadable block keeps its slot":
    let bad = coreBlock(@[tx(@[op(99, "{}")], @["{\"None\":null}"])], header(u64max))
    let n = parsed(bad)
    check n.readBlock("b").isErr
    check n.blockSlot() == Result[uint64, string].ok(high(uint64))

  test "block events, every kind":
    let ev = blockEventsDoc()
    let e = parsed(ev).readBlockEvents(100)
    check e.isOk
    check e.get.len == 5
    check e.get[1].arm_blockchain_Sdp_reward_distributed.utxo.output_index ==
      high(uint64)
    check e.get[2].arm_blockchain_Deposit.amount == high(uint64)
    check e.get[2].arm_blockchain_Deposit.op_id == newSeqWith(32, 2'u8)
    check e.get[4].arm_blockchain_Pow_reward_claimed.pow_nullifier ==
      newSeqWith(32, 0x59'u8)
    check parsed(ev).readBlockEvents(4).isErr
    check parsed("[{\"Header\":{\"Other\":{}}}]").readBlockEvents(10).isErr

  test "channel state, and Blend's network info":
    let cs = channelStateDoc()
    let c = parsed(cs).readChannelState()
    check c.isOk and c.get.tip_slot == high(uint64)
    check parsed(cs.replace("[\"" & hx("60") & "\"]", "[]")).readChannelState().isErr
    check parsed("null").readBlendInfo(10).get.isNone
    let bi = parsed(
        "{\"node_id\":\"12D3KooWb\",\"core_info\":{\"current_epoch_peers\":" &
          "[[\"12D3KooWz\",true],[\"12D3KooWa\",false]],\"old_epoch_peers\":null}}"
      )
      .readBlendInfo(10)
    check bi.isOk
    let core = bi.get.get.core.get
    check core.current_epoch_peers.mapIt(it.peer_id) == @["12D3KooWa", "12D3KooWz"]
    check core.old_epoch_peers.isNone
    check parsed("{\"node_id\":\"x\",\"core_info\":null}")
      .readBlendInfo(10).get.get.core.isNone
    check parsed(
      "{\"node_id\":\"x\",\"core_info\":{\"current_epoch_peers\":[[\"a\"]]," &
        "\"old_epoch_peers\":null}}"
    )
      .readBlendInfo(10).isErr

  test "a processed block gives both events; they fail apart":
    let tail =
      ",\"tip\":\"" & hx("70") & "\",\"tip_slot\":" & u64max & ",\"lib\":\"" & hx("71") &
      "\",\"lib_slot\":3"
    let p = readProcessedBlock(
      "{\"block\":" & streamBlock(@[streamTx(), streamTx(hash = hx("bb"))]) & tail & "}"
    )
    check p.isOk
    check p.get.progress.get.transactions == 2
    check p.get.progress.get.tip_slot == high(uint64)
    check p.get.newBlock.get.transactions ==
      @[newSeqWith(32, 0xaa'u8), newSeqWith(32, 0xbb'u8)]
    check p.get.newBlock.get.header_id == p.get.progress.get.header_id
    # v1's event needs no hash; the new one does
    let noHash = readProcessedBlock(
      "{\"block\":{\"header\":" & streamHeader() &
        ",\"uncle_headers\":[],\"transactions\":[{},{}]}" & tail & "}"
    )
    check noHash.get.progress.isOk and noHash.get.newBlock.isErr
    let l =
      readLibBlock("{\"height\":" & u64max & ",\"header_id\":\"" & hx("72") & "\"}")
    check l.isOk and l.get.height == high(uint64)
    check readLibBlock("{\"height\":1}").isErr
    check readLibBlock("{\"height\":1,\"header_id\":\"" & hx("72") & "\",\"x\":1}").isErr

suite "participation":
  const
    k1 = "0a".repeat(32)
    k2 = "0b".repeat(32)
    k3 = "0c".repeat(32)
    z = "1d".repeat(32)
    digits = "12".repeat(32)
  let withBlend =
    "stakeholder_identities:\n- " & k1 & "\n- '" & digits & "'\n- \"" & k3 & "\"\n- " & z &
    "\nblend:\n  provider_id: " & k2 & "\n  zk_id: " & z &
    "\n  locators:\n  - /ip4/127.0.0.1/udp/3400/quic-v1\n  service_type: BN\n  declaration_id: " &
    k1 & "\n"

  test "the library's file, with and without Blend":
    let p = mapParticipation(withBlend)
    check p.isOk
    check p.get.leader_funding_key == newSeqWith(32, 0x12'u8)
    check p.get.blend.get.locators == @["/ip4/127.0.0.1/udp/3400/quic-v1"]
    check p.get.blend.get.service_type == "blend"
    let none = mapParticipation(
      "stakeholder_identities:\n- " & k1 & "\n- " & k2 & "\n- " & k3 & "\n"
    )
    check none.isOk and none.get.blend.isNone
    # sequences indented under their key, the other style
    check mapParticipation(
      "stakeholder_identities:\n  - " & k1 & "\n  - " & k2 & "\n  - " & k3 & "\n"
    ).isOk

  test "other YAML fails closed":
    for bad in [
      withBlend & "# a comment\n",
      withBlend.replace("service_type: BN", "service_type: DA"),
      withBlend.replace("\n- " & z & "\nblend", "\nblend"),
      withBlend.replace("- " & k1 & "\n", "- &a " & k1 & "\n"),
      withBlend.replace("stakeholder_identities:\n", "stakeholder_identities: [x]\n"),
      withBlend & "---\n",
      withBlend & "extra: 1\n",
      withBlend.replace("  zk_id:", "\tzk_id:"),
      withBlend.replace("  zk_id: " & z, "  zk_id: " & z & "\n  zk_id: " & z),
      "stakeholder_identities:\n- " & k1 & "\n- " & k2 & "\n",
      "stakeholder_identities:\n- " & k1 & "\n- " & k2 & "\n- " & k3 & "\n- " & z & "\n",
    ]:
      check mapParticipation(bad).isErr

suite "the wallet's reads (I130)":
  test "the library's NotFound: a key the wallet holds reads empty, another is not found":
    let held = newSeqWith(32, 0x01'u8)
    let other = newSeqWith(32, 0x02'u8)
    check walletMiss([held, newSeqWith(32, 0x03'u8)], held) == wmEmpty
    check walletMiss([held], other) == wmForeign
    check walletMiss(newSeq[BlockchainKey](), held) == wmForeign

suite "deployment_info's guard":
  # [IMPL] stepN-5-plan.md §4.6: a recomputed answer is kept only when its four
  # fork-scoped names carry the digest the node reported.
  let d = newSeqWith(32, 0xab'u8)
  let hexD = digestHex(d)
  func names(fork, chain: string): BlockchainProtocolNames =
    BlockchainProtocolNames(
      blend: "/logos-blockchain/" & fork & "/blend/1.0.0",
      cryptarchia: "/logos-blockchain/" & fork & "/cryptarchia/sync/1.0.0",
      kademlia: "/logos-blockchain/" & chain & "/kad/1.0.0",
      identify: "/logos-blockchain/" & chain & "/identify/1.0.0",
      chain_sync: "/logos-blockchain/" & fork & "/chainsync/1.0.0",
      mempool: "/logos-blockchain/" & fork & "/mempool/1.0.0",
    )

  test "the digest as the library writes it":
    check hexD == repeat("ab", 32)
    check digestHex(@[0x00'u8, 0x0f, 0xf0]) == "000ff0"
    check forkDigestOf(hexD).get.fork_digest == d

  test "all four fork-scoped names carry it; the chain-scoped two do not count":
    let other = repeat("cd", 32)
    check namesCarry(names(hexD, other), hexD)
    check not namesCarry(names(other, hexD), hexD)
    var n = names(hexD, other)
    n.mempool = "/logos-blockchain/" & other & "/mempool/1.0.0"
    check not namesCarry(n, hexD)
    n = names(hexD, other)
    n.blend = "/logos-blockchain/" & hexD & "/"
    check not namesCarry(n, hexD) # a scope with no name after it
    n = names(hexD, other)
    n.chain_sync = "/logos-blockchain/" & repeat("AB", 32) & "/chainsync/1.0.0"
    check not namesCarry(n, hexD) # the library's hex is lowercase

suite "spend records (N-5.2)":
  func rid(b: byte): seq[byte] =
    newSeqWith(requestIdLen, b)

  proc book(dir: string, cap = spendCap, keep = spendKeepMs.int64): SpendBook =
    SpendBook(path: spendsPath(dir), cap: cap, keepMs: keep)

  proc tmpDir(name: string): string =
    result = unitsTmp / name
    removeDir(result)
    createDir(result)

  test "the digest leaves the id out and takes the method in":
    let a = BlockchainTransferFundsRequest(
      request_id: rid(1),
      change_public_key: newSeqWith(32, 2'u8),
      funding_public_keys: @[newSeqWith(32, 3'u8)],
      recipient_public_key: newSeqWith(32, 4'u8),
      amount: 5,
    )
    var b = a
    b.request_id = rid(9)
    check digestOf("transfer_funds", a.toCbor) == digestOf("transfer_funds", b.toCbor)
    var c = a
    c.amount = 6
    check digestOf("transfer_funds", a.toCbor) != digestOf("transfer_funds", c.toCbor)
    # Fable's S2: two methods with no other argument digest apart.
    let l = BlockchainLeaderClaimRequest(request_id: rid(1)).toCbor
    let w = BlockchainBlendWithdrawRequest(request_id: rid(1)).toCbor
    check encodeCbor(l) == encodeCbor(w)
    check digestOf("leader_claim", l) != digestOf("blend_withdraw", w)
    check digestOf("leader_claim", l).len == 32

  test "every state's answer to a reused id":
    let d = tmpDir("lookup")
    var b = book(d)
    let dg = newSeqWith(32, 1'u8)
    let other = newSeqWith(32, 2'u8)
    check b.lookup(rid(1), dg)[0] == lkNone
    check b.begin(rid(1), dg).isOk
    check b.lookup(rid(1), dg)[0] == lkRunning
    check b.lookup(rid(1), other)[0] == lkReused
    b.finishFailed(0, "spend-refused")
    check b.lookup(rid(1), dg)[0] == lkFinished
    check b.lookup(rid(1), other)[0] == lkReused
    check b.begin(rid(2), dg).isOk
    b.finishDone(1, soWithdrawn, newSeqWith(32, 7'u8), 12)
    check b.records[1].unlocksAtEpoch == 12
    # A record whose `running` write failed goes: its id is free again.
    b.drop(rid(2))
    check b.lookup(rid(2), dg)[0] == lkNone
    check b.records.len == 1
    # The book only changes in memory; the module writes it.
    check b.writes == 0 and not fileExists(spendsPath(d))
    removeDir(d)

  test "the file: written durably, 0600, read back whole; running becomes interrupted":
    let d = tmpDir("file")
    var b = book(d)
    let dg = newSeqWith(32, 1'u8)
    check b.begin(rid(1), dg).isOk
    check b.begin(rid(2), dg).isOk
    b.finishDone(1, soSubmitted, newSeqWith(32, 8'u8))
    check b.markIncluded(newSeqWith(32, 8'u8), newSeqWith(32, 9'u8), 42)
    check not b.markIncluded(newSeqWith(32, 8'u8), newSeqWith(32, 9'u8), 42)
    check b.save().isOk
    check b.writes == 1 and b.maxWriteMs >= b.lastWriteMs
    var st: Stat
    check stat(cstring(spendsPath(d)), st) == 0
    check (st.st_mode and 0o777) == 0o600
    let loaded = load(d)
    check loaded.isOk
    let (again, cut) = loaded.get
    check cut == 1
    check again.records.len == 2
    check again.records[0].state == ssInterrupted
    let r = again.records[1]
    check r.state == ssDone and r.outcome == soSubmitted and r.included
    check r.headerId == newSeqWith(32, 9'u8) and r.slot == 42
    # The interrupted one was written back: a second load finds nothing running.
    check load(d).get[1] == 0
    # A new file a kill left is removed at load, and the records are the
    # old file's.
    writeFile(spendsPath(d) & ".tmp", "a cut write")
    check load(d).get[0].records.len == 2
    check not fileExists(spendsPath(d) & ".tmp")
    removeDir(d)

  test "a file that cannot be read fails closed":
    let d = tmpDir("bad")
    writeFile(spendsPath(d), "not cbor")
    check load(d).isErr
    var b = book(d)
    check b.begin(rid(1), newSeqWith(32, 1'u8)).isOk
    # An unknown member, or another format, is refused.
    var bytes = b.encodeBook()
    let v = decodeCbor(bytes).get
    v.entries[0].value = cbor("logos-core-nim.blockchain.spends.v2")
    check decodeBook(encodeCbor(v)).isErr
    let v2 = decodeCbor(bytes).get
    v2.entries[1].value.items[0].entries.add (cbor("extra"), cbor(1))
    check decodeBook(encodeCbor(v2)).isErr
    removeDir(d)

  test "the ten-minute minimum: young records stay, a full table is busy, interrupted ones never go":
    let d = tmpDir("evict")
    var b = book(d, cap = 3, keep = 60_000)
    let dg = newSeqWith(32, 1'u8)
    for i in 1 .. 3:
      check b.begin(rid(byte(i)), dg).isOk
    check not b.hasRoom(nowMs())
    b.finishFailed(0, "cancelled")
    # Finished, but younger than the minimum: still no room.
    check not b.hasRoom(nowMs())
    check b.begin(rid(4), dg).isErr
    check b.records.len == 3
    # Older than the minimum: the oldest finished one goes.
    var old = b.records[0]
    old.endedMs = nowMs() - 61_000
    b.replaceRecord(0, old)
    check b.hasRoom(nowMs())
    check b.begin(rid(4), dg).isOk
    check b.find(rid(1)) < 0 and b.find(rid(4)) >= 0
    # Running and interrupted records are never evicted.
    var cut = b.records[0]
    cut.state = ssInterrupted
    cut.endedMs = 0
    b.replaceRecord(0, cut)
    check not b.hasRoom(nowMs() + 10 * spendKeepMs)
    removeDir(d)

  proc fullRecord(i: int): SpendRecord =
    ## A record with every member set: the largest a record encodes.
    result = SpendRecord(
      id: newSeqWith(requestIdLen, byte(i and 0xff)),
      digest: newSeqWith(32, byte(i mod 251)),
      state: ssDone,
      outcome: soWithdrawn,
      hash: newSeqWith(32, byte(i mod 241)),
      unlocksAtEpoch: uint32(1_000_000 + i),
      included: true,
      headerId: newSeqWith(32, byte(i mod 239)),
      slot: uint64(10_000_000 + i),
      startedMs: nowMs(),
      endedMs: nowMs(),
    )
    result.id[0] = byte((i shr 8) and 0xff)
    result.id[1] = byte((i shr 16) and 0xff)
    if i mod 2 == 1:
      result.state = ssFailed
      result.outcome = soNone
      result.code = "insufficient-funds-x" # as long as any code the module records

  proc msSince(t0: MonoTime): float =
    float((getMonoTime() - t0).inNanoseconds) / 1e6

  func figures(l: seq[float]): string =
    var s = l
    s.sort()
    "p50 " & s[s.len div 2].formatFloat(ffDecimal, 3) & " p95 " &
      s[s.len * 95 div 100].formatFloat(ffDecimal, 3) & " max " &
      s[^1].formatFloat(ffDecimal, 3)

  test "the incremental encoding is the full encoding, byte for byte, through random changes (n5-2b)":
    # Inserts (with the oldest finished record evicted at a full table),
    # outcomes, inclusions, removals and replacements, at random from a fixed
    # seed; after each, the table from the cached parts against a fresh full
    # encoding. First while the table grows from empty, then at 1,024.
    var rng = initRand(20261122)
    var b = book(tmpDir("incremental"), keep = 0)
    var next = 0
    proc newId(): seq[byte] =
      inc next
      result = newSeqWith(requestIdLen, 0'u8)
      for k in 0 ..< 4:
        result[k] = byte((next shr (8 * k)) and 0xff)

    proc change(b: var SpendBook) =
      let n = b.records.len
      let op = (if n == 0: 0 else: rng.rand(5))
      case op
      of 0:
        discard b.begin(newId(), newSeqWith(32, byte(rng.rand(255))))
      of 1:
        b.finishFailed(rng.rand(n - 1), "code-" & $rng.rand(1_000_000))
      of 2:
        let outcome = [soSubmitted, soWithdrawn, soDeclared][rng.rand(2)]
        b.finishDone(
          rng.rand(n - 1),
          outcome,
          newSeqWith(32, byte(rng.rand(255))),
          uint32(rng.rand(100_000)),
        )
      of 3:
        let r = b.records[rng.rand(n - 1)]
        if r.awaitingBlock:
          discard b.markIncluded(
            r.hash, newSeqWith(32, byte(rng.rand(255))), uint64(rng.rand(1 shl 40))
          )
      of 4:
        b.drop(b.records[rng.rand(n - 1)].id)
      else:
        b.replaceRecord(rng.rand(n - 1), fullRecord(rng.rand(1 shl 20)))

    var checked = 0
    for k in 0 ..< 300:
      b.change()
      check b.encodeBook() == b.fullEncode()
      inc checked
    while b.records.len < spendCap:
      check b.begin(newId(), newSeqWith(32, 7'u8)).isOk
    check b.encodeBook() == b.fullEncode()
    for k in 0 ..< 300:
      b.change()
      if b.records.len < spendCap:
        discard b.begin(newId(), newSeqWith(32, 9'u8))
      let parts = b.encodeBook()
      check parts == b.fullEncode()
      check decodeBook(parts).get.len == b.records.len
      inc checked
    echo "incremental against full encodings: ",
      checked, " compared, ", b.records.len, " records at the end"

  test "a full table's encoding, timed (n5-2b: what stays on the module thread)":
    # [IMPL] §4.4's 5 ms rule for the module thread, where the table is
    # encoded twice a spend (the `running` record, then the outcome): 1,024
    # records with every member set, the largest the table holds. Figures,
    # not bounds: those sent to planning come from framework.lan under refc.
    # `fullEncode` is the encoding before n5-2b, `encodeBook` the one now.
    var b = book(tmpDir("encode"), keep = 0)
    for i in 0 ..< spendCap:
      b.addRecord(fullRecord(i))
    var full: seq[float]
    var size = 0
    for k in 0 ..< 100:
      let t0 = getMonoTime()
      size = b.fullEncode().len
      full.add msSince(t0)
    discard b.encodeBook() # every record's bytes cached
    let cache = b.cachedBytes
    # One spend at a full table: its record begins (the oldest finished one
    # goes) and is encoded, then ends and is encoded again.
    var one, spend, spendAll: seq[float]
    for k in 0 ..< 200:
      var id = newSeqWith(requestIdLen, 0xee'u8)
      id[0] = byte(k and 0xff)
      id[1] = byte(k shr 8)
      let t0 = getMonoTime()
      check b.begin(id, newSeqWith(32, 3'u8)).isOk
      let t1 = getMonoTime()
      check b.encodeBook().len > 0
      let e1 = msSince(t1)
      b.finishDone(b.find(id), soWithdrawn, newSeqWith(32, 4'u8), 9)
      let t2 = getMonoTime()
      check b.encodeBook().len > 0
      let e2 = msSince(t2)
      spendAll.add msSince(t0)
      one.add e1
      one.add e2
      spend.add e1 + e2
    echo "a full table (", spendCap, " records, ", size, " bytes), ms:"
    echo "  full encoding, per encode: ", full.figures
    echo "  incremental, per encode: ", one.figures
    echo "  incremental, per spend (both encodes): ", spend.figures
    echo "  per spend with the table's own changes: ", spendAll.figures
    echo "  the cache: ",
      cache, " bytes of record encodings in ", spendCap, " records (the table's ", size,
      ")"
    check b.encodeBook() == b.fullEncode()

  test "the wallet's refusal texts are the library's":
    const moduleDir = currentSourcePath().parentDir.parentDir
    let wallet = readFile(moduleDir.parentDir / "wallet/src/error.rs")
    let bindings = readFile(moduleDir.parentDir / "c-bindings/src/api/wallet.rs")
    check insufficientFunds[0] in wallet
    check insufficientFunds[1] in bindings
    check refusedForFunds(
      "Failed to transfer funds: Wallet does not have enough funds, available=3"
    )
    check refusedForFunds("Insufficient funds to cover deposit amount.")
    check not refusedForFunds("Failed to add transaction to mempool: closed")

suite "jwrite (N-5.2)":
  test "every operation and proof, written and read back":
    let t = parsed(tx()).readTransaction("transaction")
    check t.isOk
    let text = renderTransaction(t.get)
    let back = parsed(text).readTransaction("transaction")
    check back.isOk
    check encode(BlockchainSubmitSignedTransactionRequest(transaction: back.get)).get ==
      encode(BlockchainSubmitSignedTransactionRequest(transaction: t.get)).get
    for s in t.get.ops:
      check parsed(renderOp(s.op)).readOp("op").get.kind == s.op.kind
      check parsed(renderProof(s.proof)).readProof("proof").get.kind == s.proof.kind

  test "text is escaped; the fund request has the builder's members":
    var op = parsed(tx()).readTransaction("transaction").get.ops[6].op
    op.arm_blockchain_Sdp_declare_op.locators = @["/ip4/1.2.3.4/udp/1\"\\\n"]
    let back = parsed(renderOp(op)).readOp("op")
    check back.isOk
    check back.get.arm_blockchain_Sdp_declare_op.locators ==
      op.arm_blockchain_Sdp_declare_op.locators
    let req = BlockchainWalletFundTxRequest(
      ops: @[op],
      change_public_key: newSeqWith(32, 1'u8),
      funding_public_keys: @[newSeqWith(32, 2'u8)],
      max_tx_fee: high(uint64),
    )
    let j = parsed(renderFundRequest(req))
    check j.only(
      [
        "tip", "tx_builder", "change_public_key", "funding_public_keys", "max_tx_fee",
        "priority_fee_percent",
      ],
      "request",
    ).isOk
    check j.field("tip", "request").get.isNull
    check j.field("max_tx_fee", "request").get.u64("fee").get == high(uint64)
    check j.field("priority_fee_percent", "request").get.u64("p").get == 0
    let builder = j.field("tx_builder", "request").get
    check builder.only(
      ["mantle_tx", "ledger_inputs", "pending_transfer", "channel_multi_sig_proofs"],
      "builder",
    ).isOk
    let ops = builder.field("mantle_tx", "b").get.field("ops", "m").get.list("ops").get
    check ops.len == 1
    check ops[0].readOp("op").get.kind == BlockchainOpKind.blockchain_Sdp_declare_op

  test "a funded transaction, with and without the fee transfer's proof":
    let proof = "{\"ZkSig\":" & zkSig() & "}"
    let body =
      "{\"tip\":\"" & hx("0a") & "\",\"funded_tx\":{\"fork_digest\":\"" & hx("fd") &
      "\",\"ops\":[" &
      op(0, "{\"inputs\":[\"" & hx("01") & "\"],\"outputs\":[" & note() & "]}") &
      "]},\"transfer_proof\":" & proof & "}"
    let f = fundedOf(body)
    check f.isOk
    check f.get.tip == newSeqWith(32, 0x0a'u8)
    check f.get.ops.len == 1 and f.get.transfer_proof.isSome
    let none = body.replace("\"transfer_proof\":" & proof, "\"transfer_proof\":null")
    check fundedOf(none).get.transfer_proof.isNone
    check fundedOf(body.replace("\"tip\"", "\"tips\"")).isErr

suite "keys (N-5.3)":
  test "the title rule: 1 to 64 of A-Z, a-z, 0-9, _ and -":
    for t in ["a", "Z", "0", "_", "-", "OpsWallet", "user-key_1", "x".repeat(64)]:
      checkpoint t
      check validTitle(t)
    for t in [
      "", "x".repeat(65), "a b", "a:b", "a.b", "ü", "'q'", "\"q\"", "a\nb", "a\0b"
    ]:
      checkpoint t
      check not validTitle(t)

  test "the public_keys lines, plain or quoted, as serde_yaml writes them":
    let id = "ab".repeat(32)
    let sec = parsePublicSection(
      "  Plain: " & id & "\n  '123': " & id.toUpperAscii & "\n  \"null\": '" & id &
        "'\nnot: indented\n  noColon\n"
    )
    check sec == @[("Plain", id), ("123", id.toUpperAscii), ("null", id)]
    check sec.idOf("123") == Opt.some(id.toUpperAscii)
    check sec.idOf("Other").isNone
    check sec.titlesHolding(id) == 3
    check hexKey(id) == Opt.some(newSeqWith(32, 0xab'u8))
    check hexKey(id.toUpperAscii) == Opt.some(newSeqWith(32, 0xab'u8))
    for bad in ["", id[0 .. 61], id & "00", "0x" & id[2 .. ^1], "zz" & id[2 .. ^1]]:
      checkpoint bad
      check hexKey(bad).isNone
