## v2's reads whose library answer is text: the JSON (jreads.nim) and the
## two plain strings, mapped into the contract's types, and `blocks`' paging
## (logos-core-nim tier5-plans/stepN-5-plan.md §4.2; DECISIONS G470). No FFI
## here: reads.nim hands these the glue's copy of the text, and T13 the
## goldens.

{.push raises: [], gcsafe.}

import results
import ./generated/blockchain_module_types
import ./[jreads, ljson]

export results

const maxListItems* = 100_000 ## [IMPL] a list longer than this answers `too-large`

type ReadError* = object
  tooLarge*: bool ## `too-large`, else `unmapped`
  what*: string
  code*, reason*: string ## set: the call answers `unavailable` with these

func unmapped*(what: string): ReadError =
  ReadError(what: what)

func tooLarge*(what: string): ReadError =
  ReadError(tooLarge: true, what: what)

func hexDigit(c: char): int =
  case c
  of '0' .. '9':
    ord(c) - ord('0')
  of 'a' .. 'f':
    ord(c) - ord('a') + 10
  of 'A' .. 'F':
    ord(c) - ord('A') + 10
  else:
    -1

proc forkDigestOf*(s: string): Result[BlockchainForkDigestResponseAROkMap, ReadError] =
  ## 64 lowercase hex digits (the header's comment on `get_fork_digest`).
  if s.len != 64:
    return err(unmapped("a fork digest of " & $s.len & " characters"))
  var b = newSeq[byte](32)
  for i in 0 ..< 32:
    let hi = hexDigit(s[2 * i])
    let lo = hexDigit(s[2 * i + 1])
    if hi < 0 or lo < 0:
      return err(unmapped("a fork digest that is not hex"))
    b[i] = byte(hi * 16 + lo)
  ok(BlockchainForkDigestResponseAROkMap(fork_digest: b))

func digestHex*(b: openArray[byte]): string =
  ## A fork digest as the library writes it in protocol names and in
  ## `get_fork_digest`: lowercase hex (`hex::encode`).
  const digits = "0123456789abcdef"
  result = newString(2 * b.len)
  for i, x in b:
    result[2 * i] = digits[int(x shr 4)]
    result[2 * i + 1] = digits[int(x and 0x0f)]

func namesCarry*(names: BlockchainProtocolNames, digestHex: string): bool =
  ## [IMPL] `deployment_info`'s guard (stepN-5-plan.md §4.6): the four
  ## fork-scoped names (`/logos-blockchain/<fork digest>/<name>`,
  ## libp2p/src/protocol_name.rs) carry `digestHex`. kademlia and identify
  ## are chain-scoped (the genesis id) and do not change with the era.
  let scope = "/logos-blockchain/" & digestHex & "/"
  for n in [names.blend, names.cryptarchia, names.chain_sync, names.mempool]:
    if n.len <= scope.len or n[0 ..< scope.len] != scope:
      return false
  true

func validUtf8*(s: string): bool =
  var i = 0
  while i < s.len:
    let b = ord(s[i])
    let n =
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
    if n == 0 or i + n > s.len:
      return false
    for k in 1 ..< n:
      if (ord(s[i + k]) and 0xC0) != 0x80:
        return false
    # Overlong forms and surrogates.
    if n == 3:
      let b1 = ord(s[i + 1])
      if (b == 0xE0 and b1 < 0xA0) or (b == 0xED and b1 >= 0xA0):
        return false
    if n == 4:
      let b1 = ord(s[i + 1])
      if (b == 0xF0 and b1 < 0x90) or (b == 0xF4 and b1 >= 0x90):
        return false
    i += n
  true

proc openMetricsOf*(
    s: string
): Result[BlockchainOpenMetricsResponseAROkMap, ReadError] =
  ## [G470] The text whole; the bound is the glue's (`max_big`).
  if not s.validUtf8:
    return err(unmapped("metrics that are not UTF-8"))
  ok(BlockchainOpenMetricsResponseAROkMap(text: s))

# The library's JSON (jreads.nim) ---------------------------------------------------

const
  blocksBudget* = 8 * 1024 * 1024 ## [IMPL] §4.2: `blocks`' encoded blocks per answer
  maxBlocksJson* = 32 * 1024 * 1024
    ## [IMPL] the library's JSON for one `blocks` window: hex doubles the bytes,
    ## and a deposit's metadata, an array of integers, takes up to four times them

proc jsonOf(text, what: string): Result[JNode, ReadError] =
  let n = parseStrict(text)
  if n.isErr:
    return err(unmapped(what & ": " & n.error))
  ok(n.get)

template mapped[T](v: Result[T, string]): Result[T, ReadError] =
  if v.isErr:
    Result[T, ReadError].err(unmapped(v.error))
  else:
    Result[T, ReadError].ok(v.get)

proc blockOf*(text: string): Result[BlockchainBlockResponseAROkMap, ReadError] =
  let n = ?jsonOf(text, "block")
  let b = ?mapped(n.readBlock("block"))
  ok(BlockchainBlockResponseAROkMap(`block`: b))

proc transactionOf*(
    text: string
): Result[BlockchainTransactionResponseAROkMap, ReadError] =
  let n = ?jsonOf(text, "transaction")
  let t = ?mapped(n.readTransaction("transaction"))
  ok(BlockchainTransactionResponseAROkMap(transaction: t))

proc fundedOf*(text: string): Result[BlockchainWalletFundTxResponseAROkMap, ReadError] =
  let n = ?jsonOf(text, "funded transaction")
  mapped(n.readFunded("funded transaction"))

proc blockEventsOf*(
    text: string
): Result[BlockchainBlockEventsResponseAROkMap, ReadError] =
  let n = ?jsonOf(text, "events")
  if n.kind == jArr and not n.packed and n.items.len > maxListItems:
    return err(tooLarge("events: " & $n.items.len & " items, past " & $maxListItems))
  let e = ?mapped(n.readBlockEvents(maxListItems))
  ok(BlockchainBlockEventsResponseAROkMap(events: e))

proc channelStateOf*(
    text: string
): Result[BlockchainChannelStateResponseAROkMap, ReadError] =
  let n = ?jsonOf(text, "channel state")
  mapped(n.readChannelState())

proc blendInfoOf*(text: string): Result[BlockchainBlendInfoResponseAROkMap, ReadError] =
  let n = ?jsonOf(text, "blend info")
  let v = ?mapped(n.readBlendInfo(maxListItems))
  if v.isNone:
    return err(
      ReadError(
        what: "blend info: null",
        code: "library-error",
        reason: "the node's Blend service did not answer",
      )
    )
  ok(v.get)

type
  WindowEntry* = object
    entry*: BlockchainBlocksEntry
    slot*: uint64
    size*: int ## the entry's encoded bytes
    why*: string ## an `unmapped` entry's reason, for the log

  BlocksWindow* = object ## One `get_blocks` answer, mapped block by block.
    entries*: seq[WindowEntry]
    jsonLen*: int

proc blocksWindowOf*(text: string): Result[BlocksWindow, ReadError] =
  ## The unit is the block (§4.2): a block the mapping cannot read stands as
  ## `unmapped {slot}`. A list or a slot it cannot read, or slots out of
  ## order, fail the whole window.
  var w = BlocksWindow(jsonLen: text.len)
  let n = ?jsonOf(text, "blocks")
  let l = ?mapped(n.list("blocks"))
  if l.len > maxListItems:
    return err(tooLarge("blocks: " & $l.len & " items, past " & $maxListItems))
  var prior = Opt.none(uint64)
  for i, b in l:
    var e: WindowEntry
    let mb = b.readBlock("blocks[" & $i & "]")
    if mb.isOk:
      e.slot = mb.get.header.slot
      e.entry = BlockchainBlocksEntry(
        kind: BlockchainBlocksEntryKind.Block,
        arm_Block: BlockchainBlocksEntryARBlockMap(`block`: mb.get),
      )
    else:
      e.slot = ?mapped(b.blockSlot())
      e.entry = BlockchainBlocksEntry(
        kind: BlockchainBlocksEntryKind.Unmapped,
        arm_Unmapped: BlockchainBlocksEntryARUnmappedMap(slot: e.slot),
      )
      e.why = mb.error
    if prior.isSome and e.slot <= prior.get:
      return err(unmapped("blocks: slot " & $e.slot & " after " & $prior.get))
    prior = Opt.some(e.slot)
    let enc = encode(e.entry)
    if enc.isErr:
      return err(unmapped("blocks[" & $i & "] does not encode: " & enc.error))
    e.size = enc.get.len
    w.entries.add e
  ok(w)

# `blocks`' paging (§4.2) ------------------------------------------------------------

const
  blocksWindowFirst* = 64'u64 ## [IMPL] slots in `blocks`' first library call
  blocksPerWindow* = 4096'u64
    ## [IMPL] the most blocks one library call may build: `get_blocks` loads a
    ## window's blocks whole (a range scan of the immutable index, so its cost
    ## is the blocks, not the slots) before the glue can bound its JSON
  blocksCalls* = 16 ## [IMPL] library calls per `blocks` answer

type
  WindowRefusal* = object
    tooLarge*: bool ## the window's JSON passed `maxBlocksJson`
    code*, reason*: string

  BlocksPager* = object
    ## One `blocks` answer, built window by window: `span` names the next
    ## library call's slots, `feed` takes its mapped answer.
    at, last: uint64
    window: uint64
    whole: bool
    used, budget: int
    calls*: int
    finished, stopped: bool
    failed*: bool
    failCode*, failReason*: string
    page: BlockchainBlocksResponseAROkMap
    unmapped*: seq[string] ## why each `unmapped` entry is one, for the log

func initBlocksPager*(
    fromSlot, toSlot, libSlot, height: uint64, budget = blocksBudget
): BlocksPager =
  ## `get_blocks` stops at the LIB, so the answer reads to it at most. A slot
  ## holds one block at most and the chain `height + 1` blocks with genesis,
  ## so a window holds `min(slots, height + 1)`: while that is within
  ## `blocksPerWindow`, one window covers the range whatever its slots (a
  ## deployment started long after its genesis time has millions of empty
  ## ones); past it, a window has `blocksPerWindow` slots at most.
  let last = min(toSlot, libSlot)
  result = BlocksPager(
    at: fromSlot,
    last: last,
    window: blocksWindowFirst,
    whole: height < blocksPerWindow,
    budget: budget,
    finished: fromSlot > last,
  )
  result.page.lib_slot = libSlot

func pending*(p: BlocksPager): bool =
  not (p.finished or p.stopped or p.failed) and p.calls < blocksCalls

func span*(p: BlocksPager): (uint64, uint64) =
  ## The next call's first and last slot.
  if p.whole or p.last - p.at <= p.window - 1:
    (p.at, p.last)
  else:
    (p.at, p.at + (p.window - 1))

proc feed*(p: var BlocksPager, w: Result[BlocksWindow, WindowRefusal]) =
  ## Grow past windows whose answers were small, halve one that passed the
  ## bound, stop at the budget: a block that would pass it starts the next
  ## answer (`next_slot`). A refusal after blocks were read ends the answer
  ## there; before, it is the answer.
  let (lo, hi) = p.span
  inc p.calls
  if w.isErr:
    if w.error.tooLarge and (p.whole or p.window > 1):
      let width =
        if p.whole:
          min(hi - lo, blocksPerWindow - 1) + 1
        else:
          p.window
      p.whole = false
      p.window = max(width div 2, 1)
      return
    if p.page.blocks.len > 0:
      p.stopped = true
      return
    p.failed = true
    p.failCode = w.error.code
    p.failReason = w.error.reason
    return
  for e in w.get.entries:
    if e.slot < lo or e.slot > hi:
      p.failed = true
      p.failCode = "unmapped"
      p.failReason = "the node answered what the module cannot represent"
      p.unmapped.add "blocks: slot " & $e.slot & " outside the window " & $lo & ".." &
        $hi
      p.page.blocks.setLen(0)
      return
    if p.page.blocks.len > 0 and p.used + e.size > p.budget:
      p.page.next_slot = Opt.some(e.slot)
      p.stopped = true
      return
    if e.why.len > 0:
      p.unmapped.add e.why
    p.used += e.size
    p.page.blocks.add e.entry
  if hi == p.last:
    p.finished = true
    return
  p.at = hi + 1
  if p.whole:
    return
  if w.get.entries.len == 0 or w.get.jsonLen < maxBlocksJson div 32:
    p.window = min(p.window * 2, blocksPerWindow)

func answer*(p: BlocksPager): BlockchainBlocksResponseAROkMap =
  ## The page; `next_slot` where the range is not read to its end.
  result = p.page
  if not p.finished and result.next_slot.isNone:
    result.next_slot = Opt.some(p.at)

# The wallet's reads (I130) -----------------------------------------------------

type WalletMiss* = enum
  ## What the library's NotFound for `balance` or `wallet_notes` means (I130):
  ## it answers so for a key it holds with no notes and for a key it does not
  ## hold alike, and `known_addresses` tells them apart.
  wmEmpty ## a key the wallet holds, with no notes at the tip: 0, no notes
  wmForeign ## a key the wallet does not hold: `not-found`

func walletMiss*(known: openArray[BlockchainKey], address: BlockchainKey): WalletMiss =
  if address in known: wmEmpty else: wmForeign

{.pop.}
