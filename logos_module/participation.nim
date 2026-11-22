## `participation_data`: the library's `participation_data.yaml`, read strictly
## (logos-core-nim tier5-plans/stepN-5-plan.md §4.2; DECISIONS G470).
##
## serde_yaml writes one shape: a map of `stakeholder_identities` (a list of
## field elements) and, when the keystore holds a Blend signing key, `blend`
## (a map of five scalars and a list). This reader takes that shape and no
## other YAML: block maps and block lists two levels deep, plain scalars of
## the characters hex and multiaddrs use, and single- or double-quoted ones
## (serde_yaml quotes a scalar that would read as a number). Anything else,
## from a comment to an anchor, a tag, a flow collection or a second
## document, fails it closed, and the call answers `unmapped`.

{.push raises: [], gcsafe.}

import std/strutils
import results
import ./generated/blockchain_module_types

export results

const maxParticipationFile* = 64 * 1024 ## [IMPL] the file is about 1 KiB

type
  YKind = enum
    yScalar
    yList
    yMap

  YNode = ref object
    case kind: YKind
    of yScalar:
      s: string
    of yList:
      items: seq[string]
    of yMap:
      keys: seq[string]
      vals: seq[YNode]

  R[T] = Result[T, string]

const plainChars = {'A' .. 'Z', 'a' .. 'z', '0' .. '9', '/', '.', '_', '-'}

func scalar(t: string, line: int): R[string] =
  let where = "line " & $(line + 1)
  if t.len == 0:
    return err(where & ": an empty value")
  if t[0] == '\'':
    if t.len < 2 or t[^1] != '\'':
      return err(where & ": a quoted value not closed")
    let inner = t[1 ..< ^1]
    var s = ""
    var i = 0
    while i < inner.len:
      if inner[i] == '\'':
        if i + 1 < inner.len and inner[i + 1] == '\'':
          s.add '\''
          i += 2
          continue
        return err(where & ": a lone quote inside a quoted value")
      s.add inner[i]
      inc i
    return ok(s)
  if t[0] == '"':
    if t.len < 2 or t[^1] != '"':
      return err(where & ": a quoted value not closed")
    let inner = t[1 ..< ^1]
    for c in inner:
      if c in {'"', '\\'} or ord(c) < 0x20:
        return err(where & ": an escape in a quoted value")
    return ok(inner)
  if t[0] == '-':
    return err(where & ": a plain value that starts with `-`")
  for c in t:
    if c notin plainChars:
      return err(where & ": a character this reader does not take: `" & $c & "`")
  ok(t)

func indentOf(l: string): int =
  while result < l.len and l[result] == ' ':
    inc result

func keyed(l: string, ind, line: int): R[(string, string)] =
  ## `key:` or `key: value`, at `ind`.
  let where = "line " & $(line + 1)
  let body = l[ind .. ^1]
  let c = body.find(':')
  if c <= 0:
    return err(where & ": not `key: value`")
  let key = body[0 ..< c]
  for ch in key:
    if ch notin {'a' .. 'z', '_'}:
      return err(where & ": a key this reader does not take: `" & key & "`")
  let rest = body[c + 1 .. ^1]
  if rest.len == 0:
    return ok((key, ""))
  if rest[0] != ' ' or rest.len < 2 or rest[1] == ' ':
    return err(where & ": not `key: value`")
  ok((key, rest[1 .. ^1]))

proc parseMap(lines: seq[string], i: var int, ind: int, depth: int): R[YNode] =
  var m = YNode(kind: yMap)
  while i < lines.len:
    let l = lines[i]
    let li = indentOf(l)
    if li < ind:
      break
    if li > ind:
      return err("line " & $(i + 1) & ": indented past its map")
    if l[li ..^ 1].startsWith("- "):
      return err("line " & $(i + 1) & ": a list item where a key belongs")
    let (key, rest) = ?keyed(l, ind, i)
    if key in m.keys:
      return err("line " & $(i + 1) & ": a duplicate key `" & key & "`")
    inc i
    if rest.len > 0:
      m.keys.add key
      let s = ?scalar(rest, i - 1)
      m.vals.add YNode(kind: yScalar, s: s)
      continue
    if i >= lines.len:
      return err("line " & $i & ": `" & key & "` has no value")
    let ni = indentOf(lines[i])
    if lines[i][ni .. ^1].startsWith("- ") and ni in [ind, ind + 2]:
      var l2 = YNode(kind: yList)
      while i < lines.len and indentOf(lines[i]) == ni and
          lines[i][ni .. ^1].startsWith("- "):
        l2.items.add ?scalar(lines[i][ni + 2 .. ^1], i)
        inc i
      m.keys.add key
      m.vals.add l2
    elif ni > ind and depth == 0:
      m.keys.add key
      m.vals.add ?parseMap(lines, i, ni, depth + 1)
    else:
      return err("line " & $i & ": `" & key & "` has no value this reader takes")
  ok(m)

proc parseYaml(text: string): R[YNode] =
  if text.len > maxParticipationFile:
    return err("the file is " & $text.len & " bytes")
  for c in text:
    if c == '\t' or c == '\r' or (ord(c) < 0x20 and c != '\n'):
      return err("a control character in the file")
  var lines = text.split('\n')
  if lines.len > 0 and lines[^1].len == 0:
    lines.setLen(lines.len - 1)
  for k, l in lines:
    if l.strip.len == 0:
      return err("line " & $(k + 1) & ": an empty line")
    if l.endsWith(" "):
      return err("line " & $(k + 1) & ": trailing white space")
  var i = 0
  let m = ?parseMap(lines, i, 0, 0)
  if i != lines.len:
    return err("line " & $(i + 1) & ": not part of the map")
  ok(m)

# The shape --------------------------------------------------------------------------

func get(m: YNode, key: string): YNode =
  for i, k in m.keys:
    if k == key:
      return m.vals[i]
  nil

func only(m: YNode, keys: openArray[string], what: string): R[void] =
  for k in m.keys:
    if k notin keys:
      return err(what & " has an unknown member `" & k & "`")
  ok()

func hex32(s, what: string): R[seq[byte]] =
  if s.len != 64:
    return err(what & " is not 64 hex digits")
  var b = newSeq[byte](32)
  for i in 0 ..< 32:
    try:
      b[i] = byte(parseHexInt(s[2 * i .. 2 * i + 1]))
    except ValueError:
      return err(what & " is not hex")
  ok(b)

func scalarAt(m: YNode, key, what: string): R[string] =
  let v = m.get(key)
  if v.isNil or v.kind != yScalar:
    return err(what & "." & key & " is not a value")
  ok(v.s)

func listAt(m: YNode, key, what: string): R[seq[string]] =
  let v = m.get(key)
  if v.isNil or v.kind != yList:
    return err(what & "." & key & " is not a list")
  ok(v.items)

proc mapParticipation*(text: string): R[BlockchainParticipationDataResponseAROkMap] =
  ## The keys in the library's order (STAKE, LEADER_FUNDING, SDP_FUNDING, and
  ## with Blend its zk id again), each checked.
  let root = ?parseYaml(text)
  const w = "participation data"
  ?root.only(["stakeholder_identities", "blend"], w)
  let ids = ?root.listAt("stakeholder_identities", w)
  var keys: seq[seq[byte]]
  for i, s in ids:
    keys.add ?hex32(s, w & ".stakeholder_identities[" & $i & "]")
  var r = BlockchainParticipationDataResponseAROkMap()
  let b = root.get("blend")
  if b.isNil:
    if keys.len != 3:
      return err(w & " has " & $keys.len & " identities and no Blend")
  else:
    const bw = w & ".blend"
    if b.kind != yMap:
      return err(bw & " is not a map")
    ?b.only(["provider_id", "zk_id", "locators", "service_type", "declaration_id"], bw)
    if (?b.scalarAt("service_type", bw)) != "BN":
      return err(bw & ".service_type is not BN")
    let locs = ?b.listAt("locators", bw)
    if locs.len == 0 or locs.len > 8:
      return err(bw & ".locators has " & $locs.len & " items")
    for i, l in locs:
      if l.len > 512:
        return err(bw & ".locators[" & $i & "] is " & $l.len & " bytes")
    let provider_id = ?hex32(?b.scalarAt("provider_id", bw), bw & ".provider_id")
    let zk_id = ?hex32(?b.scalarAt("zk_id", bw), bw & ".zk_id")
    let declaration_id =
      ?hex32(?b.scalarAt("declaration_id", bw), bw & ".declaration_id")
    let p = BlockchainBlendParticipation(
      provider_id: provider_id,
      zk_id: zk_id,
      locators: locs,
      declaration_id: declaration_id,
    )
    if keys.len != 4 or keys[3] != p.zk_id:
      return err(w & ": the identities do not end with the Blend zk id")
    r.blend = Opt.some(p)
  r.stake_key = keys[0]
  r.leader_funding_key = keys[1]
  r.sdp_funding_key = keys[2]
  ok(r)

{.pop.}
