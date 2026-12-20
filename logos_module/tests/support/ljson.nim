## A strict JSON reader for the library's output (logos-core-nim
## tier5-plans/stepN-5-plan.md §4.2; DECISIONS G470).
##
## std/json reads integers through a signed 64-bit integer, and floats through
## a double, so a slot or a note value past 2^63 would be lost or refused. Here
## a number keeps its literal text, and `u64` reads it with a checked
## accumulation, up to 2^64-1, never through a float or a signed integer.
##
## Strict, so the mapping fails closed: RFC 8259's grammar only (no comments,
## no trailing commas, no leading zeros, no lone surrogates), a duplicate key
## refused, the depth bounded, and every value's byte span kept.
##
## The library writes some bytes as arrays of integers (a deposit's metadata,
## megabytes at most). An array whose items are all integers 0..255 is kept
## packed, as bytes, not as one node per item.

{.push raises: [], gcsafe.}

import std/[sets, strutils]
import results

export results

const maxDepth* = 64 ## [IMPL] a block nests 9 deep, a `blocks` answer 10 (F7)

type
  JKind* = enum
    jNull
    jBool
    jNum
    jStr
    jArr
    jObj

  JNode* = ref object
    first*, last*: int ## the value's bytes in the text, `last` exclusive
    case kind*: JKind
    of jNull:
      discard
    of jBool:
      b*: bool
    of jNum:
      num*: string ## the literal, as written
    of jStr:
      s*: string
    of jArr:
      items*: seq[JNode]
      packed*: bool ## every item a small integer: they are in `bytes`
      bytes*: seq[byte]
    of jObj:
      keys*: seq[string]
      vals*: seq[JNode]

  Parser = object
    t: string
    i: int

func fail(p: Parser, what: string): string =
  what & " at byte " & $p.i

func skipWs(p: var Parser) =
  while p.i < p.t.len and p.t[p.i] in {' ', '\t', '\n', '\r'}:
    inc p.i

func hexVal(c: char): int =
  case c
  of '0' .. '9':
    ord(c) - ord('0')
  of 'a' .. 'f':
    ord(c) - ord('a') + 10
  of 'A' .. 'F':
    ord(c) - ord('A') + 10
  else:
    -1

func hex4(p: var Parser): Result[int, string] =
  if p.i + 4 > p.t.len:
    return err(p.fail("a short \\u escape"))
  var v = 0
  for k in 0 ..< 4:
    let h = hexVal(p.t[p.i + k])
    if h < 0:
      return err(p.fail("a \\u escape that is not hex"))
    v = v * 16 + h
  p.i += 4
  ok(v)

func addUtf8(s: var string, cp: int) =
  if cp < 0x80:
    s.add char(cp)
  elif cp < 0x800:
    s.add char(0xC0 or (cp shr 6))
    s.add char(0x80 or (cp and 0x3F))
  elif cp < 0x10000:
    s.add char(0xE0 or (cp shr 12))
    s.add char(0x80 or ((cp shr 6) and 0x3F))
    s.add char(0x80 or (cp and 0x3F))
  else:
    s.add char(0xF0 or (cp shr 18))
    s.add char(0x80 or ((cp shr 12) and 0x3F))
    s.add char(0x80 or ((cp shr 6) and 0x3F))
    s.add char(0x80 or (cp and 0x3F))

func utf8Len(c: char): int =
  ## The length of a UTF-8 sequence led by `c`, or 0 when `c` leads none.
  let b = ord(c)
  if b < 0x80:
    1
  elif b in 0xC2 .. 0xDF:
    2
  elif b in 0xE0 .. 0xEF:
    3
  elif b in 0xF0 .. 0xF4:
    4
  else:
    0

func str(p: var Parser): Result[string, string] =
  ## A string; `p.i` at its opening quote.
  inc p.i
  var s = ""
  while true:
    if p.i >= p.t.len:
      return err(p.fail("an unterminated string"))
    let c = p.t[p.i]
    if c == '"':
      inc p.i
      return ok(s)
    if ord(c) < 0x20:
      return err(p.fail("a control character in a string"))
    if c == '\\':
      inc p.i
      if p.i >= p.t.len:
        return err(p.fail("an unterminated escape"))
      let e = p.t[p.i]
      inc p.i
      case e
      of '"':
        s.add '"'
      of '\\':
        s.add '\\'
      of '/':
        s.add '/'
      of 'b':
        s.add '\b'
      of 'f':
        s.add '\f'
      of 'n':
        s.add '\n'
      of 'r':
        s.add '\r'
      of 't':
        s.add '\t'
      of 'u':
        var cp = ?p.hex4()
        if cp in 0xD800 .. 0xDBFF:
          if p.i + 2 > p.t.len or p.t[p.i] != '\\' or p.t[p.i + 1] != 'u':
            return err(p.fail("a lone high surrogate"))
          p.i += 2
          let lo = ?p.hex4()
          if lo notin 0xDC00 .. 0xDFFF:
            return err(p.fail("a high surrogate without its low one"))
          cp = 0x10000 + ((cp - 0xD800) shl 10) + (lo - 0xDC00)
        elif cp in 0xDC00 .. 0xDFFF:
          return err(p.fail("a lone low surrogate"))
        s.addUtf8(cp)
      else:
        return err(p.fail("an unknown escape"))
    else:
      let n = utf8Len(c)
      if n == 0 or p.i + n > p.t.len:
        return err(p.fail("text that is not UTF-8"))
      for k in 1 ..< n:
        if (ord(p.t[p.i + k]) and 0xC0) != 0x80:
          return err(p.fail("text that is not UTF-8"))
      for k in 0 ..< n:
        s.add p.t[p.i + k]
      p.i += n

func number(p: var Parser): Result[string, string] =
  ## RFC 8259's number, kept as its text.
  let start = p.i
  if p.i < p.t.len and p.t[p.i] == '-':
    inc p.i
  if p.i >= p.t.len or p.t[p.i] notin Digits:
    return err(p.fail("a number without digits"))
  if p.t[p.i] == '0':
    inc p.i
  else:
    while p.i < p.t.len and p.t[p.i] in Digits:
      inc p.i
  if p.i < p.t.len and p.t[p.i] == '.':
    inc p.i
    if p.i >= p.t.len or p.t[p.i] notin Digits:
      return err(p.fail("a fraction without digits"))
    while p.i < p.t.len and p.t[p.i] in Digits:
      inc p.i
  if p.i < p.t.len and p.t[p.i] in {'e', 'E'}:
    inc p.i
    if p.i < p.t.len and p.t[p.i] in {'+', '-'}:
      inc p.i
    if p.i >= p.t.len or p.t[p.i] notin Digits:
      return err(p.fail("an exponent without digits"))
    while p.i < p.t.len and p.t[p.i] in Digits:
      inc p.i
  ok(p.t[start ..< p.i])

func word(p: var Parser, w: string): bool =
  if p.i + w.len <= p.t.len and p.t[p.i ..< p.i + w.len] == w:
    p.i += w.len
    return true
  false

func smallInts(p: var Parser): Opt[seq[byte]] =
  ## After `[`: the array's items, when every one is an integer 0..255 written
  ## as RFC 8259 writes it, with `p` past its `]`. Otherwise none, with `p`
  ## where it was.
  let start = p.i
  var b: seq[byte]
  p.skipWs()
  if p.i < p.t.len and p.t[p.i] == ']':
    inc p.i
    return Opt.some(b)
  while true:
    p.skipWs()
    var v = 0
    let d0 = p.i
    while p.i < p.t.len and p.t[p.i] in Digits and p.i - d0 < 4:
      v = v * 10 + (ord(p.t[p.i]) - ord('0'))
      inc p.i
    let digits = p.i - d0
    if digits == 0 or digits > 3 or v > 255 or (digits > 1 and p.t[d0] == '0'):
      p.i = start
      return Opt.none(seq[byte])
    b.add byte(v)
    p.skipWs()
    if p.i < p.t.len and p.t[p.i] == ',':
      inc p.i
      continue
    if p.i < p.t.len and p.t[p.i] == ']':
      inc p.i
      return Opt.some(b)
    # a fraction, an exponent, or anything else: the general path decides
    p.i = start
    return Opt.none(seq[byte])

func value(p: var Parser, depth: int): Result[JNode, string] =
  if depth > maxDepth:
    return err(p.fail("nesting deeper than " & $maxDepth))
  p.skipWs()
  if p.i >= p.t.len:
    return err(p.fail("the text ends before a value"))
  let start = p.i
  var n: JNode
  var seen: HashSet[string] # an object's keys, once it has many
  case p.t[p.i]
  of '{':
    inc p.i
    n = JNode(kind: jObj)
    p.skipWs()
    if p.i < p.t.len and p.t[p.i] == '}':
      inc p.i
    else:
      while true:
        p.skipWs()
        if p.i >= p.t.len or p.t[p.i] != '"':
          return err(p.fail("an object key that is not a string"))
        let k = ?p.str()
        if n.keys.len < 16:
          if k in n.keys:
            return err(p.fail("a duplicate key `" & k & "`"))
        else:
          if seen.len == 0:
            for e in n.keys:
              seen.incl e
          if seen.containsOrIncl(k):
            return err(p.fail("a duplicate key `" & k & "`"))
        p.skipWs()
        if p.i >= p.t.len or p.t[p.i] != ':':
          return err(p.fail("a key without `:`"))
        inc p.i
        let v = ?p.value(depth + 1)
        n.keys.add k
        n.vals.add v
        p.skipWs()
        if p.i < p.t.len and p.t[p.i] == ',':
          inc p.i
          continue
        if p.i < p.t.len and p.t[p.i] == '}':
          inc p.i
          break
        return err(p.fail("an object not closed"))
  of '[':
    inc p.i
    n = JNode(kind: jArr)
    let packed = p.smallInts()
    if packed.isSome:
      n.packed = true
      n.bytes = packed.get
      n.first = start
      n.last = p.i
      return ok(n)
    p.skipWs()
    if p.i < p.t.len and p.t[p.i] == ']':
      inc p.i
    else:
      while true:
        n.items.add ?p.value(depth + 1)
        p.skipWs()
        if p.i < p.t.len and p.t[p.i] == ',':
          inc p.i
          continue
        if p.i < p.t.len and p.t[p.i] == ']':
          inc p.i
          break
        return err(p.fail("an array not closed"))
  of '"':
    let s2 = ?p.str()
    n = JNode(kind: jStr, s: s2)
  of '-', '0' .. '9':
    let num = ?p.number()
    n = JNode(kind: jNum, num: num)
  else:
    if p.word("true"):
      n = JNode(kind: jBool, b: true)
    elif p.word("false"):
      n = JNode(kind: jBool, b: false)
    elif p.word("null"):
      n = JNode(kind: jNull)
    else:
      return err(p.fail("an unexpected character"))
  n.first = start
  n.last = p.i
  ok(n)

func parseStrict*(text: string): Result[JNode, string] =
  ## One JSON value and nothing after it but white space.
  var p = Parser(t: text)
  let v = ?p.value(0)
  p.skipWs()
  if p.i != p.t.len:
    return err(p.fail("text after the value"))
  ok(v)

# Typed reads: each names what it expected, so a mapping error says where ------

func kindName(k: JKind): string =
  case k
  of jNull: "null"
  of jBool: "a boolean"
  of jNum: "a number"
  of jStr: "a string"
  of jArr: "a list"
  of jObj: "an object"

func expect*(n: JNode, k: JKind, what: string): Result[void, string] =
  if n.isNil or n.kind != k:
    return err(
      what & " is " & (if n.isNil: "missing" else: kindName(n.kind)) & ", not " &
        kindName(k)
    )
  ok()

func get*(n: JNode, key: string): JNode =
  ## The member `key` of an object, or nil.
  if n.isNil or n.kind != jObj:
    return nil
  for i, k in n.keys:
    if k == key:
      return n.vals[i]
  nil

func field*(n: JNode, key, what: string): Result[JNode, string] =
  ?n.expect(jObj, what)
  let v = n.get(key)
  if v.isNil:
    return err(what & " has no `" & key & "`")
  ok(v)

func only*(n: JNode, keys: openArray[string], what: string): Result[void, string] =
  ## An object with no member but `keys`: a member the mapping does not know
  ## fails it closed.
  ?n.expect(jObj, what)
  for k in n.keys:
    if k notin keys:
      return err(what & " has an unknown member `" & k & "`")
  ok()

func u64*(n: JNode, what: string): Result[uint64, string] =
  ## A non-negative integer up to 2^64-1, from its literal.
  ?n.expect(jNum, what)
  let s = n.num
  if s.len == 0 or s.len > 20:
    return err(what & " is not an unsigned 64-bit integer")
  var v = 0'u64
  for c in s:
    if c notin Digits:
      return err(what & " is not an unsigned integer: " & s)
    let d = uint64(ord(c) - ord('0'))
    if v > (high(uint64) - d) div 10:
      return err(what & " is past 2^64-1: " & s)
    v = v * 10 + d
  ok(v)

func u32*(n: JNode, what: string): Result[uint32, string] =
  let v = ?n.u64(what)
  if v > uint64(high(uint32)):
    return err(what & " is past 2^32-1")
  ok(uint32(v))

func u16*(n: JNode, what: string): Result[uint16, string] =
  let v = ?n.u64(what)
  if v > uint64(high(uint16)):
    return err(what & " is past 2^16-1")
  ok(uint16(v))

func u8*(n: JNode, what: string): Result[uint8, string] =
  let v = ?n.u64(what)
  if v > 255'u64:
    return err(what & " is past 255")
  ok(uint8(v))

func boolean*(n: JNode, what: string): Result[bool, string] =
  ?n.expect(jBool, what)
  ok(n.b)

func text*(n: JNode, what: string): Result[string, string] =
  ?n.expect(jStr, what)
  ok(n.s)

func list*(n: JNode, what: string): Result[seq[JNode], string] =
  ?n.expect(jArr, what)
  if n.packed:
    var l = newSeqOfCap[JNode](n.bytes.len)
    for b in n.bytes:
      l.add JNode(kind: jNum, num: $b, first: n.first, last: n.last)
    return ok(l)
  ok(n.items)

func byteArray*(n: JNode, what: string, size = -1): Result[seq[byte], string] =
  ## An array of integers 0..255 as bytes; exactly `size` of them when `size`
  ## is not -1.
  ?n.expect(jArr, what)
  if not n.packed:
    return err(what & " is not a list of bytes")
  if size >= 0 and n.bytes.len != size:
    return err(what & " is " & $n.bytes.len & " bytes, not " & $size)
  ok(n.bytes)

func isNull*(n: JNode): bool =
  not n.isNil and n.kind == jNull

func hexBytes*(n: JNode, what: string, size = -1): Result[seq[byte], string] =
  ## Hex digits (either case, no `0x`) as bytes; exactly `size` bytes when
  ## `size` is not -1.
  ?n.expect(jStr, what)
  let s = n.s
  if s.len mod 2 != 0:
    return err(what & " has an odd number of hex digits")
  if size >= 0 and s.len != 2 * size:
    return err(what & " is " & $(s.len div 2) & " bytes, not " & $size)
  var b = newSeq[byte](s.len div 2)
  for i in 0 ..< b.len:
    let hi = hexVal(s[2 * i])
    let lo = hexVal(s[2 * i + 1])
    if hi < 0 or lo < 0:
      return err(what & " is not hex")
    b[i] = byte(hi * 16 + lo)
  ok(b)

func hex32*(n: JNode, what: string): Result[seq[byte], string] =
  n.hexBytes(what, 32)

func renderU64*(v: uint64): string =
  ## A `u64` as the JSON literal the library's parser reads.
  $v

{.pop.}
