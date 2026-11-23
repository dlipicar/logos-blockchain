## The key methods' pure parts (logos-core-nim tier5-plans/stepN-5-plan.md
## §4.5; DECISIONS G473): the title rule, the placed key's name and the
## keystore's `public_keys:` lines the glue hands back.
##
## The module never reads the keystore itself: it holds every secret. The
## glue reads it (`lbglue.c`'s key jobs), erases what it read, and returns
## only the `public_keys:` section, the library's "convenience mapping" from
## title to key id: the hex of the public key's bytes (an ed25519 key's, or a
## zk key's field element, which is the wallet address).

{.push raises: [], gcsafe.}

import std/strutils
import results

export results

const
  keyImportName* = "key-import"
    ## [IMPL] (stepN-5-plan.md §4.5) where the operator places a key, in the
    ## state directory
  maxTitle* = 64 ## [IMPL] a title's length

func validTitle*(t: string): bool =
  ## [IMPL] 1 to 64 of A-Z, a-z, 0-9, "_" and "-": the library takes any
  ## string, but its keystore is YAML, and these never need quoting rules
  ## beyond serde_yaml's own.
  if t.len == 0 or t.len > maxTitle:
    return false
  for c in t:
    if c notin {'A' .. 'Z', 'a' .. 'z', '0' .. '9', '_', '-'}:
      return false
  true

func unquote(s: string): string =
  if s.len >= 2 and s[0] in {'"', '\''} and s[^1] == s[0]:
    s[1 ..^ 2]
  else:
    s

func parsePublicSection*(text: string): seq[(string, string)] =
  ## The section's `title: id` lines, as serde_yaml writes them: two spaces,
  ## the title (quoted when it would read as another YAML type), ": ", the
  ## id. A line of another shape is skipped.
  for raw in text.splitLines:
    if raw.len == 0 or raw[0] != ' ':
      continue
    let line = raw.strip
    let at = line.find(": ")
    if at <= 0:
      continue
    result.add((unquote(line[0 ..< at]), unquote(line[at + 2 .. ^1].strip)))

func hexKey*(h: string): Opt[seq[byte]] =
  ## A key id as the contract's 32 bytes; none unless it is 64 hex digits.
  if h.len != 64:
    return Opt.none(seq[byte])
  func nibble(c: char): int =
    case c
    of '0' .. '9':
      ord(c) - ord('0')
    of 'a' .. 'f':
      ord(c) - ord('a') + 10
    of 'A' .. 'F':
      ord(c) - ord('A') + 10
    else:
      -1
  var b = newSeq[byte](32)
  for i in 0 ..< 32:
    let hi = nibble(h[2 * i])
    let lo = nibble(h[2 * i + 1])
    if hi < 0 or lo < 0:
      return Opt.none(seq[byte])
    b[i] = byte(hi * 16 + lo)
  Opt.some(b)

func idOf*(section: seq[(string, string)], title: string): Opt[string] =
  for (t, id) in section:
    if t == title:
      return Opt.some(id)
  Opt.none(string)

func titlesHolding*(section: seq[(string, string)], id: string): int =
  ## How many titles name the key `id`: more than one when a key was added
  ## that the keystore already held under another title.
  for (_, i) in section:
    if cmpIgnoreCase(i, id) == 0:
      inc result

{.pop.}
