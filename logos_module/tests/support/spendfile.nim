## The spend records (logos-core-nim tier5-plans/stepN-5-plan.md §4.4; Q1
## (a)): what `spend_status` answers, and what a reused `request_id` finds.
##
## One record per spend, by the caller's 16-byte id, with a digest of what it
## asked. It is written `running` before the library is called, and again
## with the outcome when the call returns, each time the whole table through
## a new file, an fsync, a rename and a directory fsync. The table here only
## changes in memory; the module writes it (`encodeBook`) on the glue's store
## worker, since the writes passed §4.4's 5 ms on framework.lan. The encoding
## stays on the module thread, so it is incremental (n5-2b): each record keeps
## its own encoded bytes, dropped at its every change, and only the records
## changed since the last encoding are encoded again. `save`
## is the same write on the calling thread (`load`, and the module's fallback
## when the glue takes no job). A record found `running` when the records are
## loaded at `_init` was cut by the end of the process that ran it: it
## becomes `interrupted`, its outcome unknown.
##
## The file, `<state_dir>/spends.cbor`, mode 0600, is the module's own
## [IMPL]: deterministic CBOR, a map with `format` and `records`, read
## closed. A file that cannot be read fails `_init`: starting with no records
## could spend twice under an id the caller already used.

{.push raises: [], gcsafe.}

import std/[monotimes, os, strutils, times]
import results
import logos_sdk_common/cbor
import logos_sdk_common/crypto/blake3

func tmpOf(path: string): string =
  path & ".tmp"

proc writeDurable(path, text: string): Result[void, string] =
  try:
    writeFile(path, text)
    ok()
  except CatchableError as e:
    err(e.msg)

export results

const
  spendsName* = "spends.cbor"
  spendsFormat* = "logos-core-nim.blockchain.spends.v1"
  spendKeepMs* = 10 * 60 * 1000 ## [IMPL] a finished record's minimum life
  spendCap* = 1024 ## [IMPL] records at most (§4.4: about 150 KB)
  requestIdLen* = 16

type
  SpendState* = enum
    ssRunning = 0
    ssInterrupted = 1
    ssFailed = 2
    ssDone = 3

  SpendOutcome* = enum
    soNone = 0
    soSubmitted = 1 ## `tx_hash`
    soWithdrawn = 2 ## `tx_hash`, `unlocks_at_epoch`
    soDeclared = 3 ## `hash` is the declaration id; no transaction hash

  SpendRecord* = object
    id*, digest*: seq[byte]
    state*: SpendState
    code*: string ## ssFailed
    outcome*: SpendOutcome ## ssDone
    hash*: seq[byte]
    unlocksAtEpoch*: uint32
    included*: bool ## a processed block carried `hash`
    headerId*: seq[byte]
    slot*: uint64
    startedMs*, endedMs*: int64 ## wall clock, ms since 1970; 0 while running
    enc: seq[byte]
      ## [IMPL] (n5-2b) this record's encoding, cached; empty when it was not
      ## encoded yet or changed since. Private, and every change is made in
      ## this module, which drops it.

  SpendBook* = object
    path*: string
    recs: seq[SpendRecord]
      ## oldest first; read through `records`, changed only by the procs
      ## below, each of which drops a changed record's cached bytes
    keepMs*: int64
    cap*: int
    writes*: int
    lastWriteMs*, maxWriteMs*: float
    writeMs*: seq[float] ## each write's time, the first 4096 (the measurement)
    maxEncodeMs*: float ## the encoding's, which stays on the module thread

  Lookup* = enum
    lkNone ## no record
    lkReused ## another request under this id
    lkRunning
    lkInterrupted
    lkFinished

const insufficientFunds* = [
  # wallet/src/error.rs, `WalletError::InsufficientFunds`: the transfers,
  # `wallet_fund_tx` and the fee of `channel_deposit_with_notes`.
  "Wallet does not have enough funds",
  # c-bindings/src/api/wallet.rs, the amount-based `channel_deposit`.
  "Insufficient funds to cover deposit amount",
]
  ## [IMPL] The library's texts for a wallet that cannot fund a spend, which
  ## the module answers as `spend-refused`. The library has no code for it
  ## (every one is `DynError`), so the text decides; `test_units` reads both
  ## sources and fails when a text is gone.

func refusedForFunds*(message: string): bool =
  for t in insufficientFunds:
    if t in message:
      return true
  false

func spendsPath*(stateDir: string): string =
  stateDir / spendsName

proc nowMs*(): int64 =
  ## Wall clock: an outcome outlives the process. A clock set back keeps
  ## records longer; one set forward lets them go sooner.
  int64(epochTime() * 1000.0)

proc digestOf*(methodName: string, request: CborValue): seq[byte] =
  ## [IMPL] BLAKE3 over the method's name, a zero byte, and the request's
  ## deterministic encoding without `request_id`. The name is needed:
  ## `leader_claim` and `blend_withdraw` take no other argument, so their
  ## requests alone encode the same (Fable's S2).
  var entries: seq[CborEntry]
  if request.kind == ckMap:
    for e in request.entries:
      if not (e.key.kind == ckText and e.key.text == "request_id"):
        entries.add e
  let bytes = encodeCbor(cborMap(entries))
  var h: Blake3Hasher
  h.init()
  h.update(methodName.toOpenArray(0, methodName.high))
  h.update([0'u8])
  h.update(bytes)
  let d = h.finish()
  h.wipe()
  @d

# The file ------------------------------------------------------------------------

func toCborValue(r: SpendRecord): CborValue =
  var e: seq[CborEntry] = @[
    (cbor("id"), cbor(r.id)),
    (cbor("digest"), cbor(r.digest)),
    (cbor("state"), cbor(uint64(ord(r.state)))),
    (cbor("started"), cbor(uint64(max(r.startedMs, 0)))),
    (cbor("ended"), cbor(uint64(max(r.endedMs, 0)))),
  ]
  if r.state == ssFailed:
    e.add (cbor("code"), cbor(r.code))
  if r.state == ssDone:
    e.add (cbor("outcome"), cbor(uint64(ord(r.outcome))))
    e.add (cbor("hash"), cbor(r.hash))
    if r.outcome == soWithdrawn:
      e.add (cbor("unlocks"), cbor(uint64(r.unlocksAtEpoch)))
    if r.included:
      e.add (cbor("header_id"), cbor(r.headerId))
      e.add (cbor("slot"), cbor(r.slot))
  cborMap(e)

func records*(b: SpendBook): lent seq[SpendRecord] =
  ## The table, read only: a change goes through this module's procs.
  b.recs

func fullEncode*(b: SpendBook): seq[byte] =
  ## The table encoded whole from its values, as before n5-2b: what
  ## `encodeBook` equals byte for byte (test_units).
  var items = newSeqOfCap[CborValue](b.recs.len)
  for r in b.recs:
    items.add r.toCborValue
  encodeCbor(
    cborMap((cbor("format"), cbor(spendsFormat)), (cbor("records"), cborArray(items)))
  )

func encodeBook*(b: var SpendBook): seq[byte] =
  ## [IMPL] (n5-2b) The table from its records' cached encodings, a record
  ## encoded again only when it changed since. The same bytes as `fullEncode`:
  ## deterministic CBOR encodes a nested value as it encodes it alone, and the
  ## map's two keys sort `format` before `records` (0x66 before 0x67), so the
  ## map's head, `format` and the `records` key come first, then the array's
  ## head and its items in order. Encoding cannot fail (a duplicate map key is
  ## a Defect, and these maps have none): the cache only ever gains a record's
  ## bytes, and the file is written from what is returned.
  var size = 0
  for r in b.recs.mitems:
    if r.enc.len == 0:
      r.enc = encodeCbor(r.toCborValue)
    size += r.enc.len
  var head: seq[byte]
  writeHead(head, 5, 2)
  encodeCbor(cbor("format"), head)
  encodeCbor(cbor(spendsFormat), head)
  encodeCbor(cbor("records"), head)
  writeHead(head, 4, uint64(b.recs.len))
  result = newSeqOfCap[byte](head.len + size)
  result.add head
  for r in b.recs:
    result.add r.enc

func cachedBytes*(b: SpendBook): int =
  ## The cache's payload: the records' encodings it holds.
  for r in b.recs:
    result += r.enc.len

type R[T] = Result[T, string]

func get(m: CborValue, key: string): CborValue =
  for e in m.entries:
    if e.key.kind == ckText and e.key.text == key:
      return e.value
  nil

func uintOf(m: CborValue, key: string, what: string): R[uint64] =
  let v = m.get(key)
  if v.isNil or v.kind != ckUint:
    return err(what & "." & key & " is not an unsigned integer")
  ok(v.uint)

func bytesOf(m: CborValue, key: string, what: string, size: int): R[seq[byte]] =
  let v = m.get(key)
  if v.isNil or v.kind != ckBytes or (size >= 0 and v.bytes.len != size):
    return err(what & "." & key & " is not " & $size & " bytes")
  ok(v.bytes)

func readRecord(v: CborValue, what: string): R[SpendRecord] =
  if v.kind != ckMap:
    return err(what & " is not a map")
  const known = [
    "id", "digest", "state", "started", "ended", "code", "outcome", "hash", "unlocks",
    "header_id", "slot",
  ]
  for e in v.entries:
    if e.key.kind != ckText or e.key.text notin known:
      return err(what & " has an unknown member")
  var r = SpendRecord(
    id: ?v.bytesOf("id", what, requestIdLen), digest: ?v.bytesOf("digest", what, 32)
  )
  let state = ?v.uintOf("state", what)
  if state > uint64(ord(high(SpendState))):
    return err(what & ".state is unknown")
  r.state = SpendState(state)
  r.startedMs = int64(?v.uintOf("started", what))
  r.endedMs = int64(?v.uintOf("ended", what))
  case r.state
  of ssFailed:
    let c = v.get("code")
    if c.isNil or c.kind != ckText or c.text.len == 0 or c.text.len > 64:
      return err(what & ".code is not a code")
    r.code = c.text
  of ssDone:
    let o = ?v.uintOf("outcome", what)
    if o == 0 or o > uint64(ord(high(SpendOutcome))):
      return err(what & ".outcome is unknown")
    r.outcome = SpendOutcome(o)
    r.hash = ?v.bytesOf("hash", what, 32)
    if r.outcome == soWithdrawn:
      let u = ?v.uintOf("unlocks", what)
      if u > uint64(high(uint32)):
        return err(what & ".unlocks is past 2^32-1")
      r.unlocksAtEpoch = uint32(u)
    if not v.get("header_id").isNil:
      r.included = true
      r.headerId = ?v.bytesOf("header_id", what, 32)
      r.slot = ?v.uintOf("slot", what)
  of ssRunning, ssInterrupted:
    discard
  ok(r)

func decodeBook*(data: openArray[byte]): R[seq[SpendRecord]] =
  let d = decodeCbor(data)
  if d.isErr:
    return err("not deterministic CBOR: " & $d.error)
  let top = d.get
  if top.kind != ckMap or top.entries.len != 2:
    return err("not a map of `format` and `records`")
  let f = top.get("format")
  if f.isNil or f.kind != ckText or f.text != spendsFormat:
    return err("an unknown format")
  let l = top.get("records")
  if l.isNil or l.kind != ckArray:
    return err("`records` is not a list")
  if l.items.len > spendCap:
    return err("more than " & $spendCap & " records")
  var rs: seq[SpendRecord]
  for i, v in l.items:
    let r = ?readRecord(v, "records[" & $i & "]")
    for o in rs:
      if o.id == r.id:
        return err("records[" & $i & "] repeats an id")
    rs.add r
  ok(rs)

proc noteWrite*(b: var SpendBook, ms: float) =
  ## One write's time, for the measurement (§4.4: over 5 ms on the slowest
  ## machine moves the writes to a worker; they did).
  inc b.writes
  b.lastWriteMs = ms
  b.maxWriteMs = max(b.maxWriteMs, ms)
  if b.writeMs.len < 4096:
    b.writeMs.add ms

proc encoded*(b: var SpendBook): seq[byte] =
  ## `encodeBook`, its time kept.
  let t0 = getMonoTime()
  result = b.encodeBook()
  b.maxEncodeMs = max(b.maxEncodeMs, float((getMonoTime() - t0).inNanoseconds) / 1e6)

proc save*(b: var SpendBook): Result[void, string] =
  ## The whole table, durably, on the calling thread.
  let bytes = b.encoded()
  let t0 = getMonoTime()
  var text = newString(bytes.len)
  if bytes.len > 0:
    copyMem(addr text[0], unsafeAddr bytes[0], bytes.len)
  let w = writeDurable(b.path, text)
  b.noteWrite(float((getMonoTime() - t0).inNanoseconds) / 1e6)
  w

proc load*(stateDir: string, keepMs = spendKeepMs.int64): R[(SpendBook, int)] =
  ## The records, and how many were `running`: those are `interrupted` now,
  ## and the file is written again when there were any.
  var b = SpendBook(path: spendsPath(stateDir), keepMs: keepMs, cap: spendCap)
  # A write a kill cut leaves its new file; the records are the old file's.
  let tmp = tmpOf(b.path)
  try:
    removeFile(tmp)
  except OSError as e:
    return err("cannot remove " & tmp & ": " & e.msg)
  if not fileExists(b.path):
    return ok((b, 0))
  let text =
    try:
      readFile(b.path)
    except IOError as e:
      return err("cannot read " & b.path & ": " & e.msg)
  let rs = decodeBook(text.toOpenArrayByte(0, text.high))
  if rs.isErr:
    return err(b.path & " cannot be read: " & rs.error)
  b.recs = rs.get
  var cut = 0
  for r in b.recs.mitems:
    if r.state == ssRunning:
      r.state = ssInterrupted
      r.enc = @[]
      inc cut
  if cut > 0:
    ?b.save()
  ok((b, cut))

# The table -----------------------------------------------------------------------

func find*(b: SpendBook, id: openArray[byte]): int =
  for i, r in b.recs:
    if r.id == @id:
      return i
  -1

func lookup*(b: SpendBook, id, digest: openArray[byte]): (Lookup, int) =
  ## A spend's id against the table (§4.4, Fable's S4): another digest is
  ## refused in every state, so a second caller never learns the first one's
  ## outcome.
  let i = b.find(id)
  if i < 0:
    return (lkNone, -1)
  let r = b.recs[i]
  if r.digest != @digest:
    return (lkReused, i)
  case r.state
  of ssRunning:
    (lkRunning, i)
  of ssInterrupted:
    (lkInterrupted, i)
  of ssFailed, ssDone:
    (lkFinished, i)

func evictable(b: SpendBook, now: int64): int =
  ## The oldest finished record older than the minimum, or -1. A running
  ## record is never evicted, and an interrupted one never either.
  for i, r in b.recs:
    if r.state in {ssFailed, ssDone} and now - r.endedMs >= b.keepMs:
      return i
  -1

func hasRoom*(b: SpendBook, now: int64): bool =
  b.recs.len < b.cap or b.evictable(now) >= 0

proc begin*(b: var SpendBook, id, digest: openArray[byte]): Result[void, string] =
  ## The record, `running`, to be written before the library is called. The
  ## caller checked `hasRoom` and that the id is new.
  let now = nowMs()
  if b.recs.len >= b.cap:
    let i = b.evictable(now)
    if i < 0:
      return err("the record table is full")
    b.recs.delete(i)
  b.recs.add SpendRecord(id: @id, digest: @digest, state: ssRunning, startedMs: now)
  ok()

proc drop*(b: var SpendBook, id: openArray[byte]) =
  ## A record whose spend never started (its `running` write failed, or the
  ## glue queued no job): nothing was spent, so the id is free again.
  let i = b.find(id)
  if i >= 0:
    b.recs.delete(i)

proc finishFailed*(b: var SpendBook, i: int, code: string) =
  b.recs[i].state = ssFailed
  b.recs[i].code = code
  b.recs[i].endedMs = nowMs()
  b.recs[i].enc = @[]

proc finishDone*(
    b: var SpendBook,
    i: int,
    outcome: SpendOutcome,
    hash: openArray[byte],
    unlocksAtEpoch = 0'u32,
) =
  b.recs[i].state = ssDone
  b.recs[i].outcome = outcome
  b.recs[i].hash = @hash
  b.recs[i].unlocksAtEpoch = unlocksAtEpoch
  b.recs[i].endedMs = nowMs()
  b.recs[i].enc = @[]

func awaitingBlock*(r: SpendRecord): bool =
  ## A transaction the next processed blocks may carry.
  r.state == ssDone and r.outcome in {soSubmitted, soWithdrawn} and not r.included

proc markIncluded*(
    b: var SpendBook, hash, headerId: openArray[byte], slot: uint64
): bool =
  ## `included` for each record waiting on `hash`; whether any changed. The
  ## caller saves.
  for r in b.recs.mitems:
    if r.awaitingBlock and r.hash == @hash:
      r.included = true
      r.headerId = @headerId
      r.slot = slot
      r.enc = @[]
      result = true

proc addRecord*(b: var SpendBook, r: SpendRecord) =
  ## A record appended as it is (tests); any cached bytes it carries go.
  var r = r
  r.enc = @[]
  b.recs.add r

proc replaceRecord*(b: var SpendBook, i: int, r: SpendRecord) =
  ## Record `i` replaced (tests); any cached bytes it carries go.
  var r = r
  r.enc = @[]
  b.recs[i] = r

{.pop.}
