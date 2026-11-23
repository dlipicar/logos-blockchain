## The state directory's layout and the first-init keystore (logos-core-nim
## tier5-plans/stepN-3-plan.md §3.4; DECISIONS G422).
##
## ```
## <state_dir>/keystore.yaml          0600; made at the first _init, never overwritten by _init;
##                                    rewritten by the key methods only (G473): a copy, renamed over it
## <state_dir>/key-import             the operator's placed key, while add_placed_key has not taken it
## <state_dir>/node/                  the library's state.base_folder
## <state_dir>/run/user_config.yaml   0600; rewritten at every _init, no secrets
## <state_dir>/run/deployment.yaml    0600; with deployment.sha256 set, the checked bytes the library reads (G441)
## <state_dir>/prover/                0700; the process's working directory while the node runs
## <state_dir>/prover/MyLogFile.log   on Linux, rapidsnark's log; emptied in place past 1 MiB
## ```
##
## The keys are the library's own (`generate_user_config` with `kms_file`),
## never generated in Nim. The library writes with the process's umask, so it
## writes into a fresh `<state_dir>/.keygen-XXXXXX` (`mkdtemp`: 0700 whatever
## the umask); the keystore is then set to 0600 and renamed into place, on the
## same file system. The same call, made with an existing keystore, loads it
## and writes only a user configuration: its first key is the library's own
## config version, which the module's file then carries (H14).

{.push raises: [], gcsafe.}

import std/[os, posix, strutils]
import results

export results

const
  keystoreName* = "keystore.yaml"
  keygenPrefix* = ".keygen-"
  generatedConfig* = "user_config.yaml"

proc cRename(src, dst: cstring): cint {.importc: "rename", header: "<stdio.h>".}
  ## rename(2): atomic on one file system.

var cNoFollow {.importc: "O_NOFOLLOW", header: "<fcntl.h>".}: cint ## std/posix lacks it
when defined(macosx):
  var cFullFsync {.importc: "F_FULLFSYNC", header: "<fcntl.h>".}: cint

proc flushFd*(fd: cint): cint =
  ## [IMPL] To the medium, not only to the drive (core's durable.nim
  ## `flushFd`): on Darwin fsync stops at the drive's cache, and F_FULLFSYNC
  ## goes on; a file system that refuses it gets fsync, the best there is.
  when defined(macosx):
    if posix.fcntl(fd, cFullFsync) == 0:
      return 0
  posix.fsync(fd)

func keystorePath*(stateDir: string): string =
  stateDir / keystoreName

func userConfigPath*(stateDir: string): string =
  stateDir / "run" / "user_config.yaml"

func deploymentCopyPath*(stateDir: string): string =
  stateDir / "run" / "deployment.yaml"

func nodeDir*(stateDir: string): string =
  stateDir / "node"

const
  proverLogName* = "MyLogFile.log"
  proverLogBound* = 1 shl 20
    ## [IMPL] bytes: about 730 proofs, some twelve minutes on a node that
    ## leads every one-second slot (about 1.4 KB a proof)

func proverDir*(stateDir: string): string =
  ## [IMPL] The process's working directory while the node runs: on Linux,
  ## rapidsnark's prover logs to `MyLogFile.log` in the working directory.
  stateDir / "prover"

func proverLogPath*(stateDir: string): string =
  proverDir(stateDir) / proverLogName

proc hasKeystore*(stateDir: string): bool =
  fileExists(keystorePath(stateDir))

proc osError(what: string): string =
  what & ": " & osErrorMsg(osLastError())

proc privateDir(path: string): Result[void, string] =
  ## `path` as a directory only its owner can search.
  if posix.mkdir(cstring(path), 0o700) != 0 and errno != EEXIST:
    return err(osError("cannot make " & path))
  if posix.chmod(cstring(path), 0o700) != 0:
    return err(osError("cannot set the mode of " & path))
  ok()

proc removeTree(path: string) =
  try:
    removeDir(path)
  except OSError:
    discard

const keystoreCopy* = keystoreName & ".tmp"
  ## a key method's copy of the keystore (lbglue.c's key jobs): one name, as
  ## `tmpOf`'s, since one key job runs at a time

proc layOut*(stateDir: string): Result[void, string] =
  ## `node/`, `run/` and `prover/`, and no `.keygen-*` or keystore copy a
  ## crash left. A copy holds every secret; it is removed, not erased (the
  ## README: what is left on the medium).
  try:
    for kind, path in walkDir(stateDir):
      let name = path.extractFilename
      if kind == pcDir and name.startsWith(keygenPrefix):
        removeTree(path)
      elif kind == pcFile and name == keystoreCopy:
        discard tryRemoveFile(path)
  except OSError as e:
    return err("cannot list the state directory: " & e.msg)
  ?privateDir(nodeDir(stateDir))
  ?privateDir(stateDir / "run")
  ?privateDir(proverDir(stateDir))
  ok()

proc makeKeygenDir*(stateDir: string): Result[string, string] =
  var name = stateDir / (keygenPrefix & "XXXXXX")
  if posix.mkdtemp(cstring(name)) == nil:
    return err(osError("cannot make a key generation directory"))
  ok(name)

proc removeKeygenDir*(dir: string) =
  removeTree(dir)

proc installKeystore*(keygenDir, stateDir: string): Result[void, string] =
  ## The generated keystore, 0600, renamed into `<state_dir>/keystore.yaml`.
  let made = keygenDir / keystoreName
  if not fileExists(made):
    return err("the library made no keystore")
  if posix.chmod(cstring(made), 0o600) != 0:
    return err(osError("cannot set the keystore's mode"))
  if hasKeystore(stateDir):
    return err("a keystore appeared in the state directory during the first start")
  if cRename(cstring(made), cstring(keystorePath(stateDir))) != 0:
    return err(osError("cannot move the keystore into place"))
  ok()

proc configVersion*(keygenDir: string): Result[string, string] =
  ## The `version` the library wrote first in its generated user configuration.
  let path = keygenDir / generatedConfig
  let text =
    try:
      readFile(path)
    except IOError as e:
      return err("the library wrote no user configuration: " & e.msg)
  for raw in text.splitLines:
    let line = raw.strip
    if line.startsWith("version:"):
      var v = line["version:".len .. ^1].strip
      if v.len >= 2 and v[0] in {'"', '\''} and v[^1] == v[0]:
        v = v[1 ..^ 2]
      if v.len == 0 or v.len > 64:
        break
      return ok(v)
  err("the library's user configuration names no version")

func tmpOf*(path: string): string =
  ## [IMPL] The new file a write goes through: one name, as core's, since
  ## each file has one writer at a time. A leftover is replaced by the next
  ## write; `spends.cbor`'s goes at `_init` (spends.nim `load`).
  path & ".tmp"

proc writePrivate*(path, contents: string): Result[void, string] =
  ## `contents` at `path`, 0600 from its creation, through a new file renamed
  ## over the old one.
  let tmp = tmpOf(path)
  discard posix.unlink(cstring(tmp))
  let fd = posix.open(cstring(tmp), O_WRONLY or O_CREAT or O_EXCL or O_CLOEXEC, 0o600)
  if fd < 0:
    return err(osError("cannot create " & tmp))
  var off = 0
  while off < contents.len:
    let n = posix.write(fd, unsafeAddr contents[off], contents.len - off)
    if n <= 0:
      let e = osError("cannot write " & tmp)
      discard posix.close(fd)
      discard posix.unlink(cstring(tmp))
      return err(e)
    off += n
  if flushFd(fd) != 0 or posix.close(fd) != 0:
    discard posix.unlink(cstring(tmp))
    return err(osError("cannot finish " & tmp))
  if cRename(cstring(tmp), cstring(path)) != 0:
    discard posix.unlink(cstring(tmp))
    return err(osError("cannot move " & tmp & " into place"))
  ok()

proc writeDurable*(path, contents: string): Result[void, string] =
  ## `writePrivate`, then the directory synced too, so the rename is on the
  ## medium when this returns (the spend records, stepN-5-plan.md §4.4).
  ?writePrivate(path, contents)
  let dir = path.parentDir
  let fd = posix.open(cstring(if dir.len > 0: dir else: "."), O_RDONLY or O_CLOEXEC)
  if fd < 0:
    return err(osError("cannot open " & dir))
  let synced = flushFd(fd) == 0
  let e = (if synced: "" else: osError("cannot sync " & dir))
  discard posix.close(fd)
  if not synced:
    return err(e)
  ok()

{.pop.}

proc boundLog*(path: string, bound: int): Result[bool, string] =
  ## [IMPL] The log at `path` emptied in place once it holds more than
  ## `bound` bytes; whether it was. rapidsnark's logger opens the file once,
  ## at its first line, in append mode, and flushes every line, so its next
  ## line starts at the beginning. Renaming or removing it would not do: the
  ## logger never reopens, and the file would grow unseen. A missing file is
  ## no error; a link or anything but a regular file is left alone and
  ## refused.
  let fd = posix.open(cstring(path), O_WRONLY or cNoFollow or O_NONBLOCK or O_CLOEXEC)
  if fd < 0:
    if errno == ENOENT:
      return ok(false)
    return err(osError("cannot open " & path))
  var st: Stat
  if posix.fstat(fd, st) != 0:
    let e = osError("cannot read the size of " & path)
    discard posix.close(fd)
    return err(e)
  if not S_ISREG(st.st_mode):
    discard posix.close(fd)
    return err(path & " is not a regular file")
  var emptied = false
  if st.st_size > Off(bound):
    if posix.ftruncate(fd, 0) != 0:
      let e = osError("cannot empty " & path)
      discard posix.close(fd)
      return err(e)
    emptied = true
  discard posix.close(fd)
  ok(emptied)
