## T17 (stepN-5-plan.md §7, §4.5; Q2 (c)): the key methods. `generate_key`
## and `add_placed_key` change the keystore the node reads at its start,
## through a 0600 copy renamed over it, and answer `applies: "next-start"`;
## a zk key they added answers `key-not-loaded` until the next start, which
## loads it. Refusals: `title-exists`, `bad-request`, and for the placed key
## `key-file-missing`, `key-file-unsafe` (a link, a hard link, a directory, a
## FIFO, over 256 bytes, mode 0644, another owner when the suite runs as
## root) and `key-file-malformed`, each in the plan's order: a refused title
## or type never opens the file, and a refusal after the read leaves it.
## A directory sync that fails after the rename answers `keystore-not-synced`
## (the `key_dir_sync_fail` test hook): no public key, the placed file kept;
## a directory whose first open fails is opened again. Titles that YAML quotes
## (`null`, `true`, `123`, `-`, `---`) are read back under their titles.
##
## The kill case runs a child: this binary again with `LBM_KEYS_CHILD` set,
## whose key job pauses before its rename (the `key_pause_ms` test hook) and
## is killed there.

import std/[os, osproc, posix, strutils, sysrand, times]
import unittest2
import ../generated/blockchain_module_types
import support/[lbtest, spending]

func hexOf(b: openArray[byte]): string =
  for x in b:
    result.add toHex(x).toLowerAscii

# The child ------------------------------------------------------------------------

proc childMain() =
  let dir = getEnv("LBM_KEYS_CHILD")
  let fd = posix.open(
    cstring(dir.parentDir / "child.log"), O_WRONLY or O_CREAT or O_TRUNC, 0o600
  )
  if fd >= 0:
    discard dup2(fd, 2)
  let m = loadModule(getEnv("LBM_KEYS_LIB"))
  armReportStub()
  var inst = m.start(dir, testConfig()).expect("the child's start")
  # The job pauses before its rename; the parent kills this process there.
  discard inst.typed(
    "generate_key",
    BlockchainGenerateKeyRequest(
      title: "KillKey", key_type: BlockchainKeyType(kind: BlockchainKeyTypeKind.Zk)
    ),
    BlockchainGenerateKeyResponse,
  )
  exitnow(3)

if existsEnv("LBM_KEYS_CHILD"):
  childMain()

# The parent -----------------------------------------------------------------------

let lib = buildModule()
let module = loadModule(lib)
armReportStub()

func kind(zk: bool): BlockchainKeyType =
  if zk:
    BlockchainKeyType(kind: BlockchainKeyTypeKind.Zk)
  else:
    BlockchainKeyType(kind: BlockchainKeyTypeKind.Ed25519)

proc generate(inst: Instance, title: string, zk: bool): BlockchainGenerateKeyResponse =
  inst.typed(
    "generate_key",
    BlockchainGenerateKeyRequest(title: title, key_type: kind(zk)),
    BlockchainGenerateKeyResponse,
  )

proc addPlaced(
    inst: Instance, title: string, zk: bool
): BlockchainAddPlacedKeyResponse =
  inst.typed(
    "add_placed_key",
    BlockchainAddPlacedKeyRequest(title: title, key_type: kind(zk)),
    BlockchainAddPlacedKeyResponse,
  )

template codeOf(r: untyped): string =
  ## The `unavailable` arm's code, "" for the `ok` arm.
  block:
    let x = r
    if x.kind == typeof(x.kind).Unavailable: x.arm_Unavailable.code else: ""

template reasonOf(r: untyped): string =
  block:
    let x = r
    if x.kind == typeof(x.kind).Unavailable: x.arm_Unavailable.reason else: ""

proc walletCode(inst: Instance, key: seq[byte]): (string, string) =
  ## `balance`'s and `wallet_notes`' codes for `key` ("" for `ok`,
  ## "not-found" for that arm).
  let b = inst.typed(
    "balance", BlockchainBalanceRequest(address: key), BlockchainBalanceResponse
  )
  let n = inst.typed(
    "wallet_notes",
    BlockchainWalletNotesRequest(address: key),
    BlockchainWalletNotesResponse,
  )
  let bc =
    case b.kind
    of BlockchainBalanceResponseKind.Unavailable: b.arm_Unavailable.code
    of BlockchainBalanceResponseKind.Not_found: "not-found"
    of BlockchainBalanceResponseKind.Ok: ""
  let nc =
    case n.kind
    of BlockchainWalletNotesResponseKind.Unavailable: n.arm_Unavailable.code
    of BlockchainWalletNotesResponseKind.Not_found: "not-found"
    of BlockchainWalletNotesResponseKind.Ok: ""
  (bc, nc)

proc inode(path: string): uint64 =
  var st: Stat
  doAssert posix.lstat(cstring(path), st) == 0, path
  uint64(st.st_ino)

proc stamp(path: string): (uint64, int64, int) =
  ## A file as it is: inode, modification time (ns) and mode.
  var st: Stat
  doAssert posix.lstat(cstring(path), st) == 0, path
  (
    uint64(st.st_ino),
    int64(st.st_mtim.tv_sec) * 1_000_000_000 + int64(st.st_mtim.tv_nsec),
    int(st.st_mode),
  )

proc copiesIn(dir: string): seq[string] =
  ## The keystore copies a key method or a kill left.
  for kind, path in walkDir(dir):
    if path.extractFilename == "keystore.yaml.tmp":
      result.add path.extractFilename

proc zkSecret(): string =
  ## A random zk secret below the field's modulus: 31 random bytes, little
  ## endian, the last one 0.
  var b = urandom(32)
  b[31] = 0
  hexOf(b)

proc edSecret(): string =
  hexOf(urandom(32))

proc started(dir: string): Instance =
  module.start(dir, testConfig()).expect("a start")

proc quotedKey(dir, title: string): seq[byte] =
  ## keystoreKey for a title serde_yaml may quote: the `public_keys` line
  ## whose title, bare, '...' or "...", is `title`; empty when none is.
  var inPublic = false
  for raw in readFile(dir / "keystore.yaml").splitLines:
    if raw.len > 0 and raw[0] != ' ':
      inPublic = raw.strip == "public_keys:"
      continue
    let line = raw.strip
    let at = line.find(": ")
    if not inPublic or at <= 0:
      continue
    var t = line[0 ..< at]
    if t.len >= 2 and t[0] in {'"', '\''} and t[^1] == t[0]:
      t = t[1 ..^ 2]
    if t == title:
      echo "  keystore line: ", line
      let h = line[at + 2 .. ^1].strip
      if h.len == 64:
        for i in 0 ..< 32:
          result.add byte(parseHexInt(h[2 * i .. 2 * i + 1]))
      return

proc refusedByContract(inst: Instance, bare, request: string): bool =
  ## Whether the contract refuses the request (diagnostic notation) before
  ## the module sees it.
  not call(module.dispatch, module.free, inst.ctx, bare, diag(request)).status.isOk

suite "T17 keys":
  let dir = module.devnetStateDir("keys")
  let keystore = dir / "keystore.yaml"
  let placed = dir / "key-import"
  var inst = started(dir)
  var zkGenerated, zkPlaced: seq[byte]

  test "[G473] generate_key: an ed25519 and a zk key, each for the next start; the keystore 0600, replaced through a rename; the zk key `key-not-loaded` until then":
    let ino = inode(keystore)
    let ed = inst.generate("OpsSigning", false)
    check ed.kind == BlockchainGenerateKeyResponseKind.Next_start_ok
    if ed.kind == BlockchainGenerateKeyResponseKind.Next_start_ok:
      check ed.arm_Next_start_ok.title == "OpsSigning"
      check ed.arm_Next_start_ok.applies == "next-start"
      check ed.arm_Next_start_ok.public_key == keystoreKey(dir, "OpsSigning")
    check fileMode(keystore) == 0o600
    check inode(keystore) != ino
    let zk = inst.generate("OpsWallet", true)
    check zk.kind == BlockchainGenerateKeyResponseKind.Next_start_ok
    if zk.kind == BlockchainGenerateKeyResponseKind.Next_start_ok:
      zkGenerated = zk.arm_Next_start_ok.public_key
      check zkGenerated == keystoreKey(dir, "OpsWallet")
    check zkGenerated.len == 32
    check fileMode(keystore) == 0o600
    check copiesIn(dir).len == 0
    # The running node never sees the change.
    check zkGenerated notin inst.addresses()
    check inst.walletCode(zkGenerated) == ("key-not-loaded", "key-not-loaded")
    # The node's own keys answer as before.
    check inst.walletCode(keystoreKey(dir, "LeaderFunding"))[0] != "key-not-loaded"

  test "[G473] title-exists for the node's own titles and an added one; bad-request for a title outside the rule; the keystore untouched":
    let before = readFile(keystore)
    let ino = inode(keystore)
    for title in ["NetworkSwarm", "BlendSigning", "LeaderFunding", "Stake", "OpsWallet"]:
      checkpoint title
      check inst.generate(title, true).codeOf == "title-exists"
      check inst.generate(title, false).codeOf == "title-exists"
    for title in ["a b", "a:b", "ü", "line\nbreak", "'q'", "\"q\"", "a.b"]:
      checkpoint title
      check inst.generate(title, true).codeOf == "bad-request"
      check inst.addPlaced(title, true).codeOf == "bad-request"
    # Empty, or over 64 bytes: the contract's own bound.
    for title in ["", "x".repeat(65)]:
      for bare in ["generate_key", "add_placed_key"]:
        checkpoint bare & " " & $title.len
        check inst.refusedByContract(
          bare, "{\"title\": \"" & title & "\", \"key_type\": \"zk\"}"
        )
    check inst.generate("x".repeat(64), false).codeOf == ""
    check readFile(keystore).len > before.len
    let now = readFile(keystore)
    check inst.generate("x".repeat(64), false).codeOf == "title-exists"
    check readFile(keystore) == now
    check inode(keystore) != ino

  test "[Q2 (c)] add_placed_key: a zk key with its trailing newline and an ed25519 key without; each file overwritten and removed; the keystore holds each":
    writeMode(placed, zkSecret() & "\n", 0o600)
    let z = inst.addPlaced("Imported", true)
    check z.kind == BlockchainAddPlacedKeyResponseKind.Next_start_ok
    if z.kind == BlockchainAddPlacedKeyResponseKind.Next_start_ok:
      check z.arm_Next_start_ok.title == "Imported"
      check z.arm_Next_start_ok.applies == "next-start"
      zkPlaced = z.arm_Next_start_ok.public_key
      check zkPlaced == keystoreKey(dir, "Imported")
    check not fileExists(placed)
    check inst.walletCode(zkPlaced) == ("key-not-loaded", "key-not-loaded")
    writeMode(placed, edSecret().toUpperAscii, 0o600)
    let e = inst.addPlaced("ImportedSigning", false)
    check e.kind == BlockchainAddPlacedKeyResponseKind.Next_start_ok
    if e.kind == BlockchainAddPlacedKeyResponseKind.Next_start_ok:
      check e.arm_Next_start_ok.public_key == keystoreKey(dir, "ImportedSigning")
    check not fileExists(placed)
    check fileMode(keystore) == 0o600
    check copiesIn(dir).len == 0

  test "[Q2 (c)] key-file-missing; key-file-malformed for a second newline, bad hex, 63 digits and CRLF, its text in neither the answer nor the log, the file left":
    check inst.addPlaced("Nothing", true).codeOf == "key-file-missing"
    let log = dir.parentDir / "keys-malformed.stderr"
    let bad = "zq" & zkSecret()[2 .. ^1]
    var reasons: seq[string]
    captureStderr(log)
    for content in [
      zkSecret() & "\n\n", bad, zkSecret()[0 .. 62], zkSecret() & "\r\n", ""
    ]:
      writeMode(placed, content, 0o600)
      let before = placed.stamp
      let r = inst.addPlaced("Malformed", true)
      reasons.add r.reasonOf
      check r.codeOf == "key-file-malformed"
      check fileExists(placed) and readFile(placed) == content
      check placed.stamp == before
    restoreStderr()
    for r in reasons:
      checkpoint r
      check "left in place" in r
      check bad notin r
    check bad notin readFile(log)
    removeFile(placed)
    check inst.walletCode(keystoreKey(dir, "Stake"))[0] != "key-not-loaded"

  test "[Q2 (c)] key-file-unsafe for a link, a hard link, a directory, a FIFO (no block), over 256 bytes, mode 0644 and 0400, another owner as root; each left as it was":
    let secret = zkSecret()
    let target = dir.parentDir / "keys-target"
    writeMode(target, secret, 0o600)
    # A link.
    createSymlink(target, placed)
    check inst.addPlaced("Unsafe", true).codeOf == "key-file-unsafe"
    check symlinkExists(placed) and readFile(target) == secret
    removeFile(placed)
    # A hard link: st_nlink 2.
    createHardlink(target, placed)
    let r = inst.addPlaced("Unsafe", true)
    check r.codeOf == "key-file-unsafe"
    check "link" in r.reasonOf
    check readFile(target) == secret and readFile(placed) == secret
    removeFile(placed)
    # A directory.
    createDir(placed)
    check inst.addPlaced("Unsafe", true).codeOf == "key-file-unsafe"
    check dirExists(placed)
    removeDir(placed)
    # A FIFO: the open does not block.
    check posix.mkfifo(cstring(placed), 0o600) == 0
    let t0 = epochTime()
    check inst.addPlaced("Unsafe", true).codeOf == "key-file-unsafe"
    check epochTime() - t0 < 5.0
    removeFile(placed)
    # Over 256 bytes.
    writeMode(placed, "0".repeat(300), 0o600)
    check inst.addPlaced("Unsafe", true).codeOf == "key-file-unsafe"
    check readFile(placed) == "0".repeat(300)
    removeFile(placed)
    # Modes other than 0600.
    for mode in [0o644, 0o400, 0o640]:
      checkpoint $mode
      writeMode(placed, secret, mode)
      let r = inst.addPlaced("Unsafe", true)
      check r.codeOf == "key-file-unsafe"
      check "mode" in r.reasonOf
      check fileMode(placed) == mode
      discard posix.chmod(cstring(placed), 0o600)
      check readFile(placed) == secret
      removeFile(placed)
    # Another owner, where the suite can make one.
    if geteuid() == 0:
      writeMode(placed, secret, 0o600)
      check posix.chown(cstring(placed), 65534, 65534) == 0
      check inst.addPlaced("Unsafe", true).codeOf == "key-file-unsafe"
      removeFile(placed)
    else:
      checkpoint "not root: the other-owner case is not run"
    check "  Unsafe: " notin readFile(keystore)

  test "[Q2 (c)] a refused title or type answers before the file is opened: the file untouched":
    let secret = zkSecret()
    writeMode(placed, secret, 0o600)
    let before = placed.stamp
    check inst.addPlaced("Stake", true).codeOf == "title-exists"
    check inst.addPlaced("OpsWallet", false).codeOf == "title-exists"
    check inst.addPlaced("bad title", true).codeOf == "bad-request"
    # An unknown type: the contract refuses the request before the module.
    check inst.refusedByContract(
      "add_placed_key", "{\"title\": \"Typed\", \"key_type\": \"rsa\"}"
    )
    check placed.stamp == before
    check readFile(placed) == secret
    # The file is read, and taken, only by a call that passes both.
    check inst.addPlaced("Typed", true).codeOf == ""
    check not fileExists(placed)

  test "[G473] the next start loads the added keys: the wallet holds both zk keys, a stale keystore copy is removed, and nothing answers key-not-loaded":
    discard inst.stop()
    writeMode(dir / "keystore.yaml.tmp", "stale", 0o600)
    inst = started(dir)
    check copiesIn(dir).len == 0
    let known = inst.addresses()
    check zkGenerated in known
    check zkPlaced in known
    # Held, with no notes: ok at the tip.
    check inst.walletCode(zkGenerated) == ("", "")
    check inst.walletCode(zkPlaced) == ("", "")
    discard inst.stop()

  test "[G473] a kill while a key method runs leaves the old keystore; the next start removes the copy":
    let before = readFile(keystore)
    let ino = inode(keystore)
    writeFile(dir / "lcn-test-hooks", "key_pause_ms=120000\n")
    putEnv("LBM_KEYS_CHILD", dir)
    putEnv("LBM_KEYS_LIB", lib)
    let p = startProcess(getAppFilename(), options = {poParentStreams})
    delEnv("LBM_KEYS_CHILD")
    delEnv("LBM_KEYS_LIB")
    let paused = waitFor(
      "the key job paused",
      180.0,
      proc(): bool =
        fileExists(dir / "lcn-test-hooks.key-paused") or not p.running,
    )
    check paused and p.running
    let copy = dir / "keystore.yaml.tmp"
    check fileExists(copy)
    if fileExists(copy):
      check fileMode(copy) == 0o600
      check "  KillKey: " in readFile(copy)
    check posix.kill(Pid(p.processID), SIGKILL) == 0
    discard p.waitForExit()
    p.close()
    check readFile(keystore) == before
    check inode(keystore) == ino
    removeFile(dir / "lcn-test-hooks")
    removeFile(dir / "lcn-test-hooks.key-paused")
    inst = started(dir)
    check copiesIn(dir).len == 0
    check readFile(keystore) == before
    discard inst.stop()

  test "[G473] titles YAML quotes (null, true, 123, -, ---): each key read back under its title, each title taken, and the next start loads the zk ones":
    inst = started(dir)
    var zkKeys: seq[seq[byte]]
    for (title, zk) in [
      ("null", true), ("true", false), ("123", true), ("-", false), ("---", true)
    ]:
      checkpoint title
      let r = inst.generate(title, zk)
      check r.kind == BlockchainGenerateKeyResponseKind.Next_start_ok
      if r.kind == BlockchainGenerateKeyResponseKind.Next_start_ok:
        check r.arm_Next_start_ok.title == title
        check r.arm_Next_start_ok.public_key.len == 32
        check r.arm_Next_start_ok.public_key == quotedKey(dir, title)
        if zk:
          zkKeys.add r.arm_Next_start_ok.public_key
      check inst.generate(title, not zk).codeOf == "title-exists"
    check zkKeys.len == 3
    discard inst.stop()
    inst = started(dir)
    let known = inst.addresses()
    for key in zkKeys:
      check key in known
    discard inst.stop()

  test "[G473] a directory sync that fails after the rename: keystore-not-synced for both methods, no public key, the placed file kept as it was; the next start loads both keys, and adding the file again answers title-exists":
    let hooks = dir / "lcn-test-hooks"
    writeFile(hooks, "key_dir_sync_fail=flush\n")
    inst = started(dir)
    let g = inst.generate("UnsyncedWallet", true)
    check g.codeOf == "keystore-not-synced"
    check "new title" in g.reasonOf
    # In place: the title is taken, and the zk key is the module's own.
    let gKey = keystoreKey(dir, "UnsyncedWallet")
    check inst.walletCode(gKey) == ("key-not-loaded", "key-not-loaded")
    check inst.generate("UnsyncedWallet", false).codeOf == "title-exists"
    check fileMode(keystore) == 0o600
    check copiesIn(dir).len == 0
    let secret = zkSecret() & "\n"
    writeMode(placed, secret, 0o600)
    let before = placed.stamp
    let a = inst.addPlaced("UnsyncedImport", true)
    check a.codeOf == "keystore-not-synced"
    check "keep key-import" in a.reasonOf
    check "remove" notin a.reasonOf
    check fileExists(placed) and readFile(placed) == secret
    check placed.stamp == before
    let aKey = keystoreKey(dir, "UnsyncedImport")
    check inst.walletCode(aKey) == ("key-not-loaded", "key-not-loaded")
    discard inst.stop()
    removeFile(hooks)
    # The rename was kept here: the next start loads both.
    inst = started(dir)
    let known = inst.addresses()
    check gKey in known
    check aKey in known
    check inst.walletCode(gKey) == ("", "")
    check inst.walletCode(aKey) == ("", "")
    # Adding the kept file again says the key is in, and leaves the file.
    check inst.addPlaced("UnsyncedImport", true).codeOf == "title-exists"
    check placed.stamp == before
    removeFile(placed)
    discard inst.stop()

  test "[G473] a directory whose first open fails is opened again: ok for both methods, the placed file removed, the second try logged":
    let hooks = dir / "lcn-test-hooks"
    writeFile(hooks, "key_dir_sync_fail=open\n")
    inst = started(dir)
    let log = dir.parentDir / "keys-retry.stderr"
    captureStderr(log)
    let g = inst.generate("RetriedSigning", false)
    writeMode(placed, edSecret(), 0o600)
    let a = inst.addPlaced("RetriedImport", false)
    restoreStderr()
    check g.kind == BlockchainGenerateKeyResponseKind.Next_start_ok
    check a.kind == BlockchainAddPlacedKeyResponseKind.Next_start_ok
    check not fileExists(placed)
    check readFile(log).count("opened at the second try") == 2
    discard inst.stop()
    removeFile(hooks)
