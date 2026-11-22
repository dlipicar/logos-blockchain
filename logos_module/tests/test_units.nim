## The module's pure parts, with no node (stepN-3-plan.md §3.2's mapping, §3.3,
## §3.4): `check` and `render`, the processed-block mapping, the keystore's
## file helpers.

import std/[os, osproc, posix, sequtils, strutils]
import unittest2
import logos_sdk/testing/lockcheck
import ../[deployment, digest, events, keystore, userconfig]
import ../fixtures/flatten
import ../generated/blockchain_module_configuration_types
import ./support/loopback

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
    c.runtime_threads = Opt.some(0'u16)
    refused(c, "runtime_threads")
    c.runtime_threads = Opt.some(maxRuntimeThreads + 1)
    refused(c, "runtime_threads")
    c = cfg()
    c.deployment = BlockchainConfigRootDeploymentChoice(
      kind: BlockchainConfigRootDeploymentChoiceKind.blockchain_config_Deployment_file,
      arm_blockchain_config_Deployment_file:
        BlockchainConfigDeploymentFile(file: "relative.yaml"),
    )
    refused(c, "absolute")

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
    for sink in ["file", "loki", "gelf", "otlp"]:
      check ("    " & sink & ": null") in lines
    check "    stdout: false" in lines
    check "    stderr: true" in lines
    check "  level: \"WARN\"" in lines
    check "      \"libp2p\": \"DEBUG\"" in lines
    check "      \"*\": \"INFO\"" in lines
    check r.bootstrapPeriod == Opt.some(5'u32)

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
    let dir = getTempDir() / ("lbm-units-" & $getCurrentProcessId())
    removeDir(dir)
    createDir(dir)
  teardown:
    removeDir(dir)

  test "layOut makes node/, run/ and prover/ 0700 and removes a crashed key generation":
    createDir(dir / ".keygen-abcdef")
    check layOut(dir).isOk
    check not dirExists(dir / ".keygen-abcdef")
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
    let dir = getTempDir() / ("lbm-units-" & $getCurrentProcessId())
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
