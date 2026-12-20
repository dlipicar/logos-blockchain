## T5 (stepN-3-plan.md §6): the state directory and the keystore across starts
## (§3.4, H14), the deployment's digest and the copy the library reads (G441),
## the node answering, the destroy's duration (F7), the thread plateau over ten
## cycles in one process (planning's ruling, Fable §9.3 (a)), no file left open,
## and a restart that keeps height and keys. The cycles in one process are a
## test arrangement, not a supported use (G421).

import std/[os, osproc, sequtils, strutils]
import unittest2
import support/lbtest

let module = loadModule(buildModule())
armReportStub()

proc started(dir: string, c = testConfig()): Instance =
  let r = module.start(dir, c)
  doAssert r.isOk,
    "init failed: " &
      (if r.isErr: $r.error.code & " " & r.error.message.get("") else: "")
  r.get

proc secretsOf(keystoreText: string): seq[string] =
  for line in keystoreText.splitLines:
    let at = line.find(": !")
    if at > 0:
      let words = line[at + 3 .. ^1].splitWhitespace
      if words.len == 2:
        result.add words[1]

proc systemDigest(path: string): seq[byte] =
  ## The system's tool, not the module's own SHA-256.
  let tool = (when defined(macosx): "shasum -a 256 " else: "sha256sum ")
  let (output, code) = execCmdEx(tool & quoteShell(path))
  doAssert code == 0, output
  let hex = output.splitWhitespace[0]
  result = newSeq[byte](32)
  for i in 0 ..< 32:
    result[i] = byte(parseHexInt(hex[2 * i .. 2 * i + 1]))

proc noKeygenLeft(dir: string): bool =
  for kind, path in walkDir(dir):
    if path.extractFilename.startsWith(".keygen-"):
      return false
  true

proc counted(names: seq[string]): (int, int) =
  ## (threads other than the tracing appenders, tracing appenders). Linux
  ## keeps 15 bytes of a name.
  for n in names:
    if n.startsWith("tracing-appende"):
      inc result[1]
    else:
      inc result[0]

suite "T5 lifecycle":
  test "the thread plateau over ten cycles, and no file left open":
    # First, so the process's starts are this test's alone.
    const cycles = 10
    let dir = scratchDir("plateau")
    var others, appenders: seq[int]
    for i in 1 .. cycles:
      var inst = started(dir)
      check inst.cryptarchia().kind == BlockchainCryptarchiaInfoResponseKind.Ok
      let ms = inst.stop()
      echo "cycle ",
        i,
        ": init ",
        inst.initMs.formatFloat(ffDecimal, 1),
        " ms, destroy ",
        ms.formatFloat(ffDecimal, 1),
        " ms"
      sleep(15_000)
      let (o, a) = counted(threadNames())
      others.add o
      appenders.add a
      echo "  threads: ", o, " others, ", a, " tracing appenders"
    let names = threadNames()
    echo "threads after the last cycle: ",
      names.filterIt(it.len > 0).deduplicate.join(", ")
    check others[^1] == others[cycles div 2 - 1]
    check appenders[^1] == cycles # the named allowance: one per start
    let open = openFiles().filterIt(it.startsWith(dir))
    if open.len > 0:
      echo "still open: ", open
    check open.len == 0

  test "the first start makes the keystore 0600 in a 0755 state directory":
    let dir = scratchDir("first", mode = 0o755)
    var inst = started(dir)
    check fileMode(dir / "keystore.yaml") == 0o600
    check fileMode(dir / "run" / "user_config.yaml") == 0o600
    check noKeygenLeft(dir)
    let made = readFile(dir / "keystore.yaml")
    check inst.cryptarchia().kind == BlockchainCryptarchiaInfoResponseKind.Ok
    let info = inst.nodeInfo()
    check info.kind == BlockchainNodeInfoResponseKind.Ok
    echo "unprepared destroy (F7): ", inst.stop().formatFloat(ffDecimal, 1), " ms"
    # A second start leaves it as it is, and the node keeps its identity.
    var again = started(dir)
    check readFile(dir / "keystore.yaml") == made
    check again.nodeInfo().arm_Ok.peer_id == info.arm_Ok.peer_id
    discard again.stop()

  test "a keystore in place at the first start is used as is":
    let a = scratchDir("source")
    var first = started(a)
    let peer = first.nodeInfo().arm_Ok.peer_id
    discard first.stop()
    let b = scratchDir("placed")
    writeMode(b / "keystore.yaml", readFile(a / "keystore.yaml"), 0o600)
    var second = started(b)
    check second.nodeInfo().arm_Ok.peer_id == peer
    check readFile(b / "keystore.yaml") == readFile(a / "keystore.yaml")
    discard second.stop()

  test "a malformed keystore fails the start and stays untouched":
    let dir = scratchDir("malformed")
    writeMode(dir / "keystore.yaml", "public_keys: [not, a, keystore\n", 0o640)
    let r = module.start(dir, testConfig())
    check r.isErr
    if r.isErr:
      echo "refused: ", r.error.message.get("")
    check readFile(dir / "keystore.yaml") == "public_keys: [not, a, keystore\n"
    check fileMode(dir / "keystore.yaml") == 0o640
    check noKeygenLeft(dir)

  test "user_config.yaml: the build's version first, never rewritten, no secret":
    let dir = scratchDir("userconfig")
    let c = testConfig()
    var inst = started(dir, c)
    let path = dir / "run" / "user_config.yaml"
    let text = readFile(path)
    let first = text.splitLines[0]
    check first.startsWith("version: \"")
    let version = first["version: \"".len ..^ 2]
    check version.len > 0
    # The library read the file as the module wrote it: no upgrade rewrote it.
    check (dir / "keystore.yaml") in text
    check (dir / "node") in text
    check "127.0.0.1:9" in text
    check "type: static" in text
    for s in secretsOf(readFile(dir / "keystore.yaml")):
      check s notin text
    discard inst.stop()
    check readFile(path) == text
    for kind, p in walkDir(dir / "run"):
      check not p.endsWith(".bak")
    echo "config version: ", version

  test "a deployment whose sha256 does not match is refused":
    # The self-contained fixture: with sha256 set, the file must be (G441).
    let dir = scratchDir("sha")
    let digest = systemDigest(flatDeployment)
    var wrong = digest
    wrong[0] = wrong[0] xor 1
    let r = module.start(
      dir, testConfig(deployment = flatDeployment, sha256 = Opt.some(wrong))
    )
    check r.isErr
    if r.isErr:
      check "does not match" in r.error.message.get("")
    check not fileExists(dir / "run" / "deployment.yaml")
    # The right digest starts, from the module's copy of the bytes it checked.
    var inst =
      started(dir, testConfig(deployment = flatDeployment, sha256 = Opt.some(digest)))
    check inst.cryptarchia().kind == BlockchainCryptarchiaInfoResponseKind.Ok
    let copy = dir / "run" / "deployment.yaml"
    check fileMode(copy) == 0o600
    check fileMode(dir / "run") == 0o700
    check readFile(copy) == readFile(flatDeployment)
    check systemDigest(copy) == digest
    discard inst.stop()

  test "with sha256 set, a deployment that includes is refused":
    # The library's own standalone file includes its era schedule.
    let dir = scratchDir("sha-include")
    let r = module.start(
      dir, testConfig(sha256 = Opt.some(systemDigest(standaloneDeployment)))
    )
    check r.isErr
    if r.isErr:
      let why = r.error.message.get("")
      echo "refused: ", why
      check "must be self-contained" in why
      check "an !include at line 2" in why
    check not fileExists(dir / "run" / "deployment.yaml")

  test "with sha256 set, a deployment over the size bound is refused":
    let dir = scratchDir("sha-size")
    let big = dir.parentDir / ("big-" & $getCurrentProcessId() & ".yaml")
    writeFile(big, 'a'.repeat(4 * 1024 * 1024 + 1))
    let r = module.start(
      dir, testConfig(deployment = big, sha256 = Opt.some(systemDigest(big)))
    )
    check r.isErr
    if r.isErr:
      check "is larger than 4194304 bytes" in r.error.message.get("")
    removeFile(big)

  test "a source swapped after the check never reaches the library":
    # The test hook replaces deployment.file after the module checked it and
    # wrote its copy, before the library starts: the node starts from the
    # checked bytes, though the file named now holds no deployment.
    let dir = scratchDir("sha-swap")
    let source = dir.parentDir / ("swap-source-" & $getCurrentProcessId() & ".yaml")
    let junk = dir.parentDir / ("swap-junk-" & $getCurrentProcessId() & ".yaml")
    writeFile(source, readFile(flatDeployment))
    writeFile(junk, "not: [a deployment\n")
    writeFile(dir / "lcn-test-hooks", "swap_deployment=" & junk & "\n")
    var inst = started(
      dir,
      testConfig(deployment = source, sha256 = Opt.some(systemDigest(flatDeployment))),
    )
    check readFile(source) == readFile(junk) # the swap happened
    check readFile(dir / "run" / "deployment.yaml") == readFile(flatDeployment)
    check inst.cryptarchia().kind == BlockchainCryptarchiaInfoResponseKind.Ok
    discard inst.stop()
    removeFile(source)
    removeFile(junk)

  test "without sha256 the file named is read, includes and all, and no copy is kept":
    let dir = scratchDir("no-sha")
    createDir(dir / "run")
    writeFile(dir / "run" / "deployment.yaml", "an earlier start's copy\n")
    var inst = started(dir) # the standalone deployment, which includes
    check inst.cryptarchia().kind == BlockchainCryptarchiaInfoResponseKind.Ok
    check not fileExists(dir / "run" / "deployment.yaml")
    discard inst.stop()

  test "a restart keeps height and keys":
    let dir = module.devnetStateDir("restart")
    var inst = started(dir)
    check waitFor(
      "height 3",
      120.0,
      proc(): bool =
        inst.cryptarchia().arm_Ok.height >= 3,
    )
    let before = inst.cryptarchia().arm_Ok.height
    let peer = inst.nodeInfo().arm_Ok.peer_id
    let keys = readFile(dir / "keystore.yaml")
    discard inst.stop()
    var again = started(dir)
    check waitFor(
      "the stored height",
      60.0,
      proc(): bool =
        again.cryptarchia().arm_Ok.height >= before,
    )
    check again.nodeInfo().arm_Ok.peer_id == peer
    check readFile(dir / "keystore.yaml") == keys
    discard again.stop()
