## The deployment file when `deployment.sha256` is set (DECISIONS G441, refining G422).
##
## `_init` reads the file once, from one descriptor whose `fstat` bounds its
## size, refuses it unless it is self-contained, and hashes those bytes. When
## they match, the module writes them to `<state_dir>/run/deployment.yaml` and
## the library starts from that copy, so a file changed after the check never
## reaches it, and the digest (a plain file digest, as `sha256sum` gives) covers
## the whole deployment.
##
## Self-contained: the library resolves `!include` as serde_yaml resolved the
## tag (utils/src/yaml.rs), and YAML can spell that tag without the text
## `!include`, so the check refuses every spelling that could build it, with
## no YAML parsing (fail-safe): `!include` anywhere, a directive (a line that
## starts with `%`: a `%TAG` builds tags from handles), a verbatim tag (`!<`),
## a `%` inside a tag (escapes), a byte order mark and a NUL byte (another
## encoding). Other tags, such as the era schedule's `!V1`, stay allowed. A
## missed relative include could climb out with `..` into the state directory
## and a missed absolute one would read any file, hence the breadth.

{.push raises: [], gcsafe.}

import std/[os, posix, strutils]
import results

export results

const maxDeploymentBytes* = 4 * 1024 * 1024
  ## [IMPL] G441: a deployment larger than this is refused before it is read.

proc osFailure(what: string): string =
  what & ": " & osErrorMsg(osLastError())

proc readBounded*(path: string, limit = maxDeploymentBytes): Result[string, string] =
  ## The bytes of the regular file `path`, at most `limit`, all read from the
  ## descriptor whose `fstat` bounded them. `O_NONBLOCK`, so a FIFO cannot
  ## block the open; it is then refused as no regular file.
  let fd = posix.open(cstring(path), O_RDONLY or O_CLOEXEC or O_NONBLOCK)
  if fd < 0:
    return err(osFailure("cannot open " & path))
  defer:
    discard posix.close(fd)
  var st: Stat
  if posix.fstat(fd, st) != 0:
    return err(osFailure("cannot stat " & path))
  if not S_ISREG(st.st_mode):
    return err(path & " is not a regular file")
  if st.st_size > Off(limit):
    return err(path & " is larger than " & $limit & " bytes")
  # One byte past the bound, so a file that grew after the fstat is seen.
  var bytes = newString(int(st.st_size) + 1)
  var got = 0
  while true:
    if got == bytes.len:
      if bytes.len > limit:
        return err(path & " is larger than " & $limit & " bytes")
      bytes.setLen(min(bytes.len * 2, limit + 1))
    let n = posix.read(fd, addr bytes[got], bytes.len - got)
    if n < 0:
      if errno == EINTR:
        continue
      return err(osFailure("cannot read " & path))
    if n == 0:
      break
    got += n
  bytes.setLen(got)
  ok(bytes)

func lineOf(bytes: string, at: int): int =
  result = 1
  for i in 0 ..< at:
    if bytes[i] == '\n':
      inc result

proc selfContained*(bytes: string): Result[void, string] =
  ## Ok when `bytes` holds no spelling that could build an include: see the
  ## module's comment. The reason names the first one and its line.
  template refuse(what: string, at: int) =
    return err(what & " at line " & $lineOf(bytes, at))

  let found = bytes.find("!include")
  if found >= 0:
    refuse("an !include", found)
  let bom = bytes.find("\xEF\xBB\xBF")
  if bom >= 0:
    refuse("a UTF-8 byte order mark", bom)
  var inTag = false
  for i, c in bytes:
    case c
    of '\0':
      refuse("a NUL byte", i)
    of '\xFE', '\xFF':
      # Never in UTF-8: a UTF-16 or UTF-32 byte order mark.
      refuse("a UTF-16 or UTF-32 byte (0xFE or 0xFF)", i)
    of ' ', '\t', '\n', '\r':
      inTag = false
    of '%':
      if i == 0 or bytes[i - 1] in {'\n', '\r'}:
        refuse("a directive (a line that starts with %)", i)
      if inTag:
        refuse("a % in a tag", i)
    of '!':
      if i + 1 < bytes.len and bytes[i + 1] == '<':
        refuse("a verbatim tag (!<)", i)
      inTag = true
    else:
      discard
  ok()

{.pop.}
