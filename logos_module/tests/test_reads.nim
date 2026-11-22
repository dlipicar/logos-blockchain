## T13 (stepN-5-plan.md §7, §4.2; DECISIONS G470): v2's reads against the
## library's own output.
##
## - The goldens (`tests/golden/`, the capture tool's, never edited): each
##   mapped, rendered back as the library's JSON (support/librender.nim, the
##   reader's inverse written apart from it) and compared as trees, so every
##   member is checked, not a sample.
## - Every number in the synthetic documents and the goldens set to 2^64-1:
##   a `u64` maps and renders back the same literal; a narrower field (the
##   ones listed below, from the library's types) is refused, never cut.
## - `unmapped`: a mutated golden, an opcode the mapping lacks; in `blocks`,
##   the unreadable block stands as `unmapped {slot}` and the rest of the page
##   is kept.
## - The block reads answer the library's core form (no header id, no
##   transaction hash; ISSUES.md 214), the processed-blocks stream the node
##   API's: `block` and `blocks` share one mapping, the stream has its own.
## - `blocks`' paging (jmaps.nim's `BlocksPager`) on windows made here: the
##   8 MiB budget, `next_slot`, one block at least, the LIB bound.
## - On the devnet: every read answers, consistent with the events and with
##   each other; `blocks` from slot 0; `open_metrics` whole, `too-large` over
##   a lowered bound, `metrics-off` with the library's metrics off (test hooks).
##
## The typed requests rendered as the library's input are N-5.2's
## (`wallet_fund_tx`, `submit_signed_transaction`); N-5.1's one, the PoW
## settings in the user configuration, is T4's, on the library's parser.

import std/[algorithm, os, sequtils, strutils]
import unittest2
import ../[jmaps, jreads, ljson]
import ./support/[lbtest, librender, synthetic]

const goldenDir = currentSourcePath().parentDir / "golden"

proc golden(name: string): string =
  readFile(goldenDir / name)

proc same(rendered: string, source: JNode): bool =
  let c = sameJson(parsed(rendered), source)
  if c.isErr:
    checkpoint c.error
  c.isOk

func hexOf(b: seq[byte]): string =
  for x in b:
    result.add toHex(x).toLowerAscii

func without(n: JNode, key: string): JNode =
  ## An object's copy without the member `key`.
  result = JNode(kind: jObj, first: n.first, last: n.last)
  for i, k in n.keys:
    if k != key:
      result.keys.add k
      result.vals.add n.vals[i]

func with(n: JNode, key: string, v: JNode): JNode =
  ## An object's copy with the member `key` replaced by `v`.
  result = JNode(kind: jObj, first: n.first, last: n.last, keys: n.keys, vals: n.vals)
  for i, k in n.keys:
    if k == key:
      result.vals[i] = v

func mapItems(n: JNode, f: proc(x: JNode): JNode {.noSideEffect.}): JNode =
  ## An array's copy, `f` applied to each item (a packed one holds integers
  ## only, nothing to change).
  if n.packed:
    return n
  result = JNode(kind: jArr, first: n.first, last: n.last)
  for x in n.items:
    result.items.add f(x)

func coreOf(api: JNode): JNode =
  ## The node API's block (the stream's) as the core form would give it: no
  ## header `id` (the block's or an uncle's), no transaction `hash`. The
  ## block's signature, which the API form lacks, is the caller's to compare.
  api
    .with("header", api.get("header").without("id"))
    .with(
      "uncle_headers",
      api.get("uncle_headers").mapItems(
        func (u: JNode): JNode =
          u.with("header", u.get("header").without("id"))
      ),
    )
    .with(
      "transactions",
      api.get("transactions").mapItems(
        func (t: JNode): JNode =
          t.with("mantle_tx", t.get("mantle_tx").without("hash"))
      ),
    )

proc captured(dir, name: string): seq[JNode] =
  ## The capture hook's `<seq>-<name>.json` files, in order, parsed.
  var files: seq[string]
  for f in walkFiles(dir / ("*-" & name & ".json")):
    files.add f
  files.sort()
  for f in files:
    result.add parsed(readFile(f))

# The fields narrower than `u64`, by member name, from the library's types:
# a number there at 2^64-1 is refused.
const narrow = [
  "opcode", "posting_timeframe", "posting_timeout", "configuration_threshold",
  "transfer_threshold", "tip_sequencer", "epoch",
]

func lastMember(path: string): string =
  path[path.rfind('.') + 1 .. ^1]

proc everyNumberAtMax(
    doc: string, read: proc(text: string): Result[string, string], seen: var seq[string]
): (int, int) =
  ## Each number in `doc` set to 2^64-1 alone; `read` maps the text and
  ## renders what it read. A `u64` comes back the same tree; a narrower field
  ## is refused. The counts of each; `seen` gains the narrower names met.
  var wide, narrowed = 0
  for at in numbers(parsed(doc)):
    let text = doc.withNumber(at, u64max)
    checkpoint at.path
    let r = read(text)
    if at.path.lastMember in narrow:
      check r.isErr
      inc narrowed
      if at.path.lastMember notin seen:
        seen.add at.path.lastMember
    else:
      check r.isOk
      if r.isOk:
        check same(r.get, parsed(text))
      inc wide
  (wide, narrowed)

suite "T13 goldens":
  test "processed_block.json: both events":
    # The stream's block is the node API's form, which `block` does not read
    # (ISSUES.md 214): the events are checked against the JSON itself.
    let text = golden("processed_block.json")
    let root = parsed(text)
    let h = root.get("block").get("header")
    let txs = root.get("block").get("transactions").list("transactions").get
    let p = readProcessedBlock(text)
    check p.isOk
    let e = p.get.progress.get
    check hexOf(e.header_id) == h.get("id").s
    check hexOf(e.parent_id) == h.get("parent_block").s
    check $e.slot == h.get("slot").num
    check e.transactions == uint32(txs.len)
    check hexOf(e.tip) == root.get("tip").s
    check $e.tip_slot == root.get("tip_slot").num
    check hexOf(e.lib) == root.get("lib").s
    check $e.lib_slot == root.get("lib_slot").num
    let n = p.get.newBlock.get
    check n.header_id == e.header_id and n.parent_id == e.parent_id and n.slot == e.slot
    check n.transactions.mapIt(hexOf(it)) == txs.mapIt(
      it.get("mantle_tx").get("hash").s
    )

  test "lib_event.json":
    let text = golden("lib_event.json")
    let l = readLibBlock(text)
    check l.isOk
    check same(renderLibEvent(l.get), parsed(text))

  test "fork_digest.json":
    let text = golden("fork_digest.json")
    let d = forkDigestOf(text)
    check d.isOk
    check hexOf(d.get.fork_digest) == text
    check forkDigestOf(text[0 .. ^2]).isErr
    check forkDigestOf(text[0 .. ^2] & "g").isErr

  test "open_metrics.json: the text whole":
    let text = golden("open_metrics.json")
    let m = openMetricsOf(text)
    check m.isOk
    check m.get.text == text
    check text.endsWith("# EOF\n")
    check openMetricsOf(text & "\xff").isErr

  test "blend_info.json; the library's null is its own refusal":
    let text = golden("blend_info.json")
    let b = blendInfoOf(text)
    check b.isOk
    check same(renderBlendInfo(b.get), parsed(text))
    let none = blendInfoOf("null")
    check none.isErr and none.error.code == "library-error"

  test "block_events.json":
    let text = golden("block_events.json")
    let e = blockEventsOf(text)
    check e.isOk
    check same(renderBlockEvents(e.get.events), parsed(text))

  test "block.json and blocks.json, rendered back":
    let b = blockOf(golden("block.json"))
    check b.isOk
    if b.isOk:
      check same(renderBlock(b.get.`block`), parsed(golden("block.json")))
    let text = golden("blocks.json")
    let w = blocksWindowOf(text)
    check w.isOk
    if w.isOk:
      check w.get.jsonLen == text.len
      let l = parsed(text).list("blocks").get
      check w.get.entries.len == l.len and l.len > 0
      for i, e in w.get.entries:
        check e.entry.kind == BlockchainBlocksEntryKind.Block
        check e.why.len == 0 and e.size > 0
        if e.entry.kind == BlockchainBlocksEntryKind.Block:
          check same(renderBlock(e.entry.arm_Block.`block`), l[i])
          if i > 0:
            check e.slot > w.get.entries[i - 1].slot

suite "T13 u64":
  test "every number at 2^64-1: a u64 read and rendered back, a narrower one refused":
    proc blockRead(t: string): Result[string, string] =
      ok(renderBlock(?parsed(t).readBlock("block")))

    proc eventsRead(t: string): Result[string, string] =
      ok(renderBlockEvents(?parsed(t).readBlockEvents(100)))

    proc channelRead(t: string): Result[string, string] =
      ok(renderChannelState(?parsed(t).readChannelState()))

    proc libRead(t: string): Result[string, string] =
      ok(renderLibEvent(?readLibBlock(t)))

    let docs = [
      ("a block with every operation and proof", coreBlock(@[tx(), tx()]), blockRead),
      ("the golden block", golden("block.json"), blockRead),
      ("every block event", blockEventsDoc(), eventsRead),
      ("a channel's state", channelStateDoc(), channelRead),
      ("the golden LIB block", golden("lib_event.json"), libRead),
    ]
    var wide, narrowed = 0
    var seen: seq[string]
    for (name, doc, read) in docs:
      checkpoint name
      let (w, n) = everyNumberAtMax(doc, read, seen)
      wide += w
      narrowed += n
    echo wide, " u64 places, ", narrowed, " narrower ones"
    check wide >= 15
    for name in narrow:
      check name in seen

  test "the processed block's numbers at 2^64-1, in both events":
    let text = golden("processed_block.json")
    for at in numbers(parsed(text)):
      checkpoint at.path
      let p = readProcessedBlock(text.withNumber(at, u64max))
      check p.isOk
      let e = p.get.progress.get
      case at.path
      of "$.block.header.slot":
        check e.slot == high(uint64) and p.get.newBlock.get.slot == high(uint64)
      of "$.tip_slot":
        check e.tip_slot == high(uint64)
      of "$.lib_slot":
        check e.lib_slot == high(uint64)
      else:
        discard
      # One past it: the header's slot fails the whole payload (both events
      # need it); the chain state's fails v1's event alone.
      let over = readProcessedBlock(text.withNumber(at, u64over))
      if at.path == "$.block.header.slot":
        check over.isErr
      else:
        check over.isOk and over.get.progress.isErr and over.get.newBlock.isOk

suite "T13 unmapped":
  test "a mutated golden, and an opcode the mapping lacks":
    let blockText = golden("block.json")
    for bad in [
      blockText.replace("\"body_root\"", "\"x\":1,\"body_root\""),
      blockText.replace("\"proof_of_leadership\"", "\"proof_of_leader\""),
      blockText.replace("\"slot\":", "\"slot\":-"),
      blockText.replace(
        "\"transactions\":[]",
        "\"transactions\":[" & tx(@[op(99, "{}")], @["{\"None\":null}"]) & "]",
      ),
    ]:
      check bad != blockText
      let r = blockOf(bad)
      check r.isErr
      if r.isErr:
        check not r.error.tooLarge and r.error.code.len == 0

  test "in blocks, the unreadable block stands as unmapped; the rest is kept":
    let lacking = tx(@[op(99, "{}")], @["{\"None\":null}"])
    let page =
      "[" & coreBlock(@[tx()], header("10")) & "," & coreBlock(@[lacking], header("11")) &
      "," & coreBlock(@[], header(u64max)) & "]"
    let w = blocksWindowOf(page)
    check w.isOk
    let e = w.get.entries
    check e.len == 3
    check e[0].entry.kind == BlockchainBlocksEntryKind.Block
    check e[1].entry.kind == BlockchainBlocksEntryKind.Unmapped
    check e[1].entry.arm_Unmapped.slot == 11
    check "opcode" in e[1].why
    check e[2].entry.kind == BlockchainBlocksEntryKind.Block and
      e[2].slot == high(uint64)
    # a slot it cannot read, or slots out of order: the whole window
    check blocksWindowOf(page.replace("\"slot\":11", "\"slot\":-11")).isErr
    check blocksWindowOf(
      "[" & coreBlock(@[], header("11")) & "," & coreBlock(@[], header("11")) & "]"
    ).isErr

  test "lists past the module's bounds refused":
    check parsed(tx(newSeqWith(256, allOps[7]), newSeqWith(256, allProofs[7])))
      .readTransaction("t").isErr
    check parsed(tx(newSeqWith(255, allOps[7]), newSeqWith(255, allProofs[7])))
      .readTransaction("t").isOk
    let notes = "[" & newSeqWith(256, note()).join(",") & "]"
    check parsed(
      tx(@[op(0, "{\"inputs\":[],\"outputs\":" & notes & "}")], @[allProofs[0]])
    )
      .readTransaction("t").isErr
    let locs = "[" & newSeqWith(9, "\"/ip4/127.0.0.1/udp/1/quic-v1\"").join(",") & "]"
    check parsed(
      tx(
        @[allOps[6].replace("[\"/ip4/127.0.0.1/udp/3400/quic-v1\"]", locs)],
        @[allProofs[6]],
      )
    )
      .readTransaction("t").isErr
    let uncles =
      "[" &
      newSeqWith(
        256, "{\"header\":" & header() & ",\"signature\":\"" & hx("5e", 64) & "\"}"
      )
      .join(",") & "]"
    let b = coreBlock(@[]).replace(
        "\"uncle_headers\":[{\"header\":" & header("6", hx("09")) & ",\"signature\":\"" &
          hx("5e", 64) & "\"}]",
        "\"uncle_headers\":" & uncles,
      )
    check parsed(b).readBlock("b").isErr
    check parsed(blockEventsDoc()).readBlockEvents(4).isErr

suite "T13 blocks paging":
  proc entry(slot: uint64, size: int, why = ""): WindowEntry =
    WindowEntry(
      entry: BlockchainBlocksEntry(
        kind: BlockchainBlocksEntryKind.Unmapped,
        arm_Unmapped: BlockchainBlocksEntryARUnmappedMap(slot: slot),
      ),
      slot: slot,
      size: size,
      why: why,
    )

  proc window(
      entries: seq[WindowEntry], jsonLen = 1000
  ): Result[BlocksWindow, WindowRefusal] =
    Result[BlocksWindow, WindowRefusal].ok(
      BlocksWindow(entries: entries, jsonLen: jsonLen)
    )

  const MiB = 1024 * 1024

  test "the budget: a block that would pass it starts the next answer":
    var p = initBlocksPager(0, 1000, 500, 100)
    check p.pending and p.span == (0'u64, 500'u64)
    p.feed(
      window(
        @[entry(10, 3 * MiB), entry(20, 3 * MiB), entry(30, 3 * MiB), entry(40, 1)]
      )
    )
    check not p.pending
    let a = p.answer
    check a.blocks.len == 2 and a.next_slot == Opt.some(30'u64) and a.lib_slot == 500

  test "at least one block, however large":
    var p = initBlocksPager(0, 1000, 500, 100)
    p.feed(window(@[entry(10, 20 * MiB), entry(11, 1)]))
    let a = p.answer
    check a.blocks.len == 1 and a.next_slot == Opt.some(11'u64)

  test "a short chain: one window over the range, however many slots":
    var p = initBlocksPager(0, high(uint64), 17_085_200, 4095)
    check p.span == (0'u64, 17_085_200'u64)
    p.feed(window(@[entry(17_085_152, 900), entry(17_085_154, 900)]))
    check not p.pending
    let a = p.answer
    check a.blocks.len == 2 and a.next_slot.isNone and a.lib_slot == 17_085_200

  test "a long chain: windows of blocksPerWindow slots at most; next_slot after blocksCalls":
    var p = initBlocksPager(0, high(uint64), 10_000_000, 4096)
    var widths: seq[uint64]
    while p.pending:
      let (lo, hi) = p.span
      widths.add hi - lo + 1
      p.feed(window(@[]))
    check widths.len == blocksCalls
    check widths[0] == blocksWindowFirst and widths.max == blocksPerWindow
    let a = p.answer
    check a.blocks.len == 0
    var read = 0'u64
    for w in widths:
      read += w
    check a.next_slot == Opt.some(read)

  test "too large: the window halves; a refusal after blocks ends the page there":
    var p = initBlocksPager(0, high(uint64), 1_000_000, 100)
    p.feed(
      Result[BlocksWindow, WindowRefusal].err(
        WindowRefusal(tooLarge: true, code: "too-large")
      )
    )
    let (lo, hi) = p.span
    check lo == 0 and hi - lo + 1 == blocksPerWindow div 2
    p.feed(window(@[entry(5, 100)]))
    p.feed(
      Result[BlocksWindow, WindowRefusal].err(
        WindowRefusal(code: "library-error", reason: "r")
      )
    )
    check not p.pending and not p.failed
    let a = p.answer
    check a.blocks.len == 1 and a.next_slot == Opt.some(blocksPerWindow div 2)

  test "a refusal before any block is the answer":
    var p = initBlocksPager(0, 100, 100, 10)
    p.feed(
      Result[BlocksWindow, WindowRefusal].err(
        WindowRefusal(code: "node-stopped", reason: "r")
      )
    )
    check p.failed and p.failCode == "node-stopped"

  test "past the LIB: nothing to read, nothing more to come":
    var p = initBlocksPager(501, high(uint64), 500, 100)
    check not p.pending
    let a = p.answer
    check a.blocks.len == 0 and a.next_slot.isNone and a.lib_slot == 500

  test "a block outside its window, and an unmapped one kept":
    var p = initBlocksPager(0, 100, 100, 10)
    p.feed(
      window(@[entry(5, 10, "an opcode the mapping does not know"), entry(101, 10)])
    )
    check p.failed and p.failCode == "unmapped" and p.unmapped.len == 2
    var q = initBlocksPager(0, 100, 100, 10)
    q.feed(window(@[entry(5, 10, "an opcode the mapping does not know"), entry(6, 10)]))
    check not q.failed and q.answer.blocks.len == 2 and q.unmapped.len == 1

suite "T13 devnet":
  let module = loadModule(buildModule())
  armReportStub()

  test "every read answers, consistent with the events and each other":
    let dir = module.devnetStateDir("reads")
    # The library's own text of each read and processed block, for the reads'
    # tie to the stream.
    let cap = dir.parentDir / "reads-capture"
    removeDir(cap)
    createDir(cap)
    writeFile(dir / "lcn-test-hooks", "capture_dir=" & cap & "\n")
    clearEvents()
    var inst = module.start(dir, testConfig()).expect("a start")
    check waitFor(
      "the LIB past genesis",
      300.0,
      proc(): bool =
        libEventsSeen() >= 2,
    )
    let tip = newBlockEvent(newBlocksSeen() - 1)
    let t =
      inst.typed("time_info", BlockchainTimeInfoRequest(), BlockchainTimeInfoResponse)
    check t.kind == BlockchainTimeInfoResponseKind.Ok
    check t.arm_Ok.current_slot >= tip.slot and t.arm_Ok.eras.len >= 1
    check t.arm_Ok.eras[0].first_epoch == 0 and t.arm_Ok.eras[0].slot_duration_ms > 0
    # deployment_info: the started node's chain, the deployment's
    # genesis, the library's version.
    let ni = inst.nodeInfo()
    let di = inst.typed(
      "deployment_info",
      BlockchainDeploymentInfoRequest(),
      BlockchainDeploymentInfoResponse,
    )
    check di.kind == BlockchainDeploymentInfoResponseKind.Ok
    if di.kind == BlockchainDeploymentInfoResponseKind.Ok:
      let d = di.arm_Ok
      check ni.kind == BlockchainNodeInfoResponseKind.Ok
      check d.chain_id == ni.arm_Ok.chain_id
      check d.node_version == ni.arm_Ok.version
      check int64(d.genesis_time) == t.arm_Ok.genesis_time
      let names = d.protocol_names
      let all = [
        names.blend, names.cryptarchia, names.kademlia, names.identify,
        names.chain_sync, names.mempool,
      ]
      check all.deduplicate.len == 6
      echo "deployment_info: ", d.chain_id, ", ", d.node_version, ", ", all.join(" ")
    else:
      echo "deployment_info: ", di.arm_Unavailable.code, ": ", di.arm_Unavailable.reason
    let fd = inst.typed(
      "fork_digest", BlockchainForkDigestRequest(), BlockchainForkDigestResponse
    )
    check fd.kind == BlockchainForkDigestResponseKind.Ok and
      fd.arm_Ok.fork_digest.len == 32
    let om = inst.typed(
      "open_metrics", BlockchainOpenMetricsRequest(), BlockchainOpenMetricsResponse
    )
    check om.kind == BlockchainOpenMetricsResponseKind.Ok
    check om.arm_Ok.text.endsWith("# EOF\n") and "time_current_slot" in om.arm_Ok.text
    let ka = inst.typed(
      "known_addresses",
      BlockchainKnownAddressesRequest(),
      BlockchainKnownAddressesResponse,
    )
    check ka.kind == BlockchainKnownAddressesResponseKind.Ok and
      ka.arm_Ok.addresses.len > 0
    # Each key the wallet holds answers ok (I130): a key holding notes, their
    # sum; a key holding none, 0 and no notes. At an explicit tip, both name it.
    let ci = inst.typed(
      "cryptarchia_info",
      BlockchainCryptarchiaInfoRequest(),
      BlockchainCryptarchiaInfoResponse,
    )
    check ci.kind == BlockchainCryptarchiaInfoResponseKind.Ok
    let at = Opt.some(ci.arm_Ok.tip)
    var total = 0'u64
    var noNotes = 0
    for a in ka.arm_Ok.addresses:
      checkpoint "address " & hexOf(a)
      let bal = inst.typed(
        "balance",
        BlockchainBalanceRequest(address: a, tip: at),
        BlockchainBalanceResponse,
      )
      let wn = inst.typed(
        "wallet_notes",
        BlockchainWalletNotesRequest(address: a, tip: at),
        BlockchainWalletNotesResponse,
      )
      check bal.kind == BlockchainBalanceResponseKind.Ok
      check wn.kind == BlockchainWalletNotesResponseKind.Ok
      if bal.kind == BlockchainBalanceResponseKind.Ok and
          wn.kind == BlockchainWalletNotesResponseKind.Ok:
        check bal.arm_Ok.tip == ci.arm_Ok.tip
        check wn.arm_Ok.tip == ci.arm_Ok.tip
        var sum = 0'u64
        for n in wn.arm_Ok.notes:
          sum += n.value
        check sum == bal.arm_Ok.balance
        total += sum
        if wn.arm_Ok.notes.len == 0:
          inc noNotes
      # With no tip, the module reads the node's: the answer names a block.
      let now = inst.typed(
        "balance", BlockchainBalanceRequest(address: a), BlockchainBalanceResponse
      )
      check now.kind == BlockchainBalanceResponseKind.Ok
      if now.kind == BlockchainBalanceResponseKind.Ok:
        check now.arm_Ok.tip.len == 32
    echo ka.arm_Ok.addresses.len, " keys, ", noNotes, " with no notes"
    # A key the wallet does not hold: not found, for both reads.
    let foreign = newSeqWith(32, 0x01'u8)
    check foreign notin ka.arm_Ok.addresses
    let fb = inst.typed(
      "balance", BlockchainBalanceRequest(address: foreign), BlockchainBalanceResponse
    )
    check fb.kind == BlockchainBalanceResponseKind.Not_found
    let fw = inst.typed(
      "wallet_notes",
      BlockchainWalletNotesRequest(address: foreign),
      BlockchainWalletNotesResponse,
    )
    check fw.kind == BlockchainWalletNotesResponseKind.Not_found
    # A tip the node does not hold keeps the library's refusal: never 0, never
    # not-found.
    let held = ka.arm_Ok.addresses[0]
    let nowhere = Opt.some(newSeqWith(32, 0x5a'u8))
    let ub = inst.typed(
      "balance",
      BlockchainBalanceRequest(address: held, tip: nowhere),
      BlockchainBalanceResponse,
    )
    check ub.kind == BlockchainBalanceResponseKind.Unavailable
    if ub.kind == BlockchainBalanceResponseKind.Unavailable:
      check ub.arm_Unavailable.code == "library-error"
    let uw = inst.typed(
      "wallet_notes",
      BlockchainWalletNotesRequest(address: held, tip: nowhere),
      BlockchainWalletNotesResponse,
    )
    check uw.kind == BlockchainWalletNotesResponseKind.Unavailable
    check total > 0
    let la = inst.typed(
      "leader_aged_notes",
      BlockchainLeaderAgedNotesRequest(),
      BlockchainLeaderAgedNotesResponse,
    )
    check la.kind == BlockchainLeaderAgedNotesResponseKind.Ok
    var aged = 0'u64
    for n in la.arm_Ok.notes:
      check n.public_key in ka.arm_Ok.addresses
      aged += n.value
    check aged == la.arm_Ok.total_value
    let cv = inst.typed(
      "claimable_vouchers",
      BlockchainClaimableVouchersRequest(),
      BlockchainClaimableVouchersResponse,
    )
    check cv.kind == BlockchainClaimableVouchersResponseKind.Ok
    check cv.arm_Ok.total_claimable ==
      cv.arm_Ok.reward_amount * uint64(cv.arm_Ok.vouchers.len)
    let ps = inst.typed(
      "pow_status", BlockchainPowStatusRequest(), BlockchainPowStatusResponse
    )
    check ps.kind == BlockchainPowStatusResponseKind.Ok
    let pr = inst.typed(
      "pow_claimable_rewards",
      BlockchainPowClaimableRewardsRequest(),
      BlockchainPowClaimableRewardsResponse,
    )
    check pr.kind == BlockchainPowClaimableRewardsResponseKind.Ok
    let br = inst.typed(
      "blend_requirements",
      BlockchainBlendRequirementsRequest(),
      BlockchainBlendRequirementsResponse,
    )
    check br.kind == BlockchainBlendRequirementsResponseKind.Ok
    if br.kind == BlockchainBlendRequirementsResponseKind.Ok:
      check br.arm_Ok.minimum_stake > 0
    let bw = inst.typed(
      "blend_rewards", BlockchainBlendRewardsRequest(), BlockchainBlendRewardsResponse
    )
    if bw.kind != BlockchainBlendRewardsResponseKind.Ok:
      echo "blend_rewards: ", bw.arm_Unavailable.code, ": ", bw.arm_Unavailable.reason
    let bs = inst.typed(
      "blend_status", BlockchainBlendStatusRequest(), BlockchainBlendStatusResponse
    )
    check bs.kind == BlockchainBlendStatusResponseKind.Ok
    if bs.kind != BlockchainBlendStatusResponseKind.Ok:
      echo "blend_status: ", bs.arm_Unavailable.code, ": ", bs.arm_Unavailable.reason
    else:
      # The library has no rewards to give a node with no Blend declaration
      # (the devnet's): the module answers `not-declared` for it, and only
      # for it [IMPL].
      let undeclared =
        bs.arm_Ok.declaration_state.kind == BlockchainDeclarationStateKind.Not_declared
      if undeclared:
        check bw.kind == BlockchainBlendRewardsResponseKind.Unavailable
        if bw.kind == BlockchainBlendRewardsResponseKind.Unavailable:
          check bw.arm_Unavailable.code == "not-declared"
      else:
        check bw.kind == BlockchainBlendRewardsResponseKind.Ok
    let bi = inst.typed(
      "blend_info", BlockchainBlendInfoRequest(), BlockchainBlendInfoResponse
    )
    check bi.kind == BlockchainBlendInfoResponseKind.Ok
    let be = inst.typed(
      "block_events",
      BlockchainBlockEventsRequest(header_id: tip.header_id),
      BlockchainBlockEventsResponse,
    )
    check be.kind == BlockchainBlockEventsResponseKind.Ok
    let missing = newSeqWith(32, 0x5a'u8)
    let nb = inst.typed(
      "block", BlockchainBlockRequest(header_id: missing), BlockchainBlockResponse
    )
    check nb.kind == BlockchainBlockResponseKind.Not_found
    let nt = inst.typed(
      "transaction",
      BlockchainTransactionRequest(hash: missing),
      BlockchainTransactionResponse,
    )
    check nt.kind == BlockchainTransactionResponseKind.Not_found
    let nc = inst.typed(
      "channel_state",
      BlockchainChannelStateRequest(channel_id: missing),
      BlockchainChannelStateResponse,
    )
    check nc.kind == BlockchainChannelStateResponseKind.Not_found
    let pd = inst.typed(
      "participation_data",
      BlockchainParticipationDataRequest(),
      BlockchainParticipationDataResponse,
    )
    check pd.kind == BlockchainParticipationDataResponseKind.Ok
    # The tip by the id the stream gave, and the immutable blocks from slot 0:
    # the same blocks the processed-block stream named, by slot. The reads
    # carry no ids or hashes (ISSUES.md 214): the caller's are the keys.
    let tb = inst.typed(
      "block", BlockchainBlockRequest(header_id: tip.header_id), BlockchainBlockResponse
    )
    check tb.kind == BlockchainBlockResponseKind.Ok
    if tb.kind == BlockchainBlockResponseKind.Ok:
      check tb.arm_Ok.`block`.header.parent == tip.parent_id
      check tb.arm_Ok.`block`.header.slot == tip.slot
      check tb.arm_Ok.`block`.transactions.len == tip.transactions.len
      # Each transaction by the stream's hash, the block's at that place
      # (none on the devnet until N-5.2).
      for i, hash in tip.transactions:
        let byHash = inst.typed(
          "transaction",
          BlockchainTransactionRequest(hash: hash),
          BlockchainTransactionResponse,
        )
        check byHash.kind == BlockchainTransactionResponseKind.Ok
        if byHash.kind == BlockchainTransactionResponseKind.Ok and
            i < tb.arm_Ok.`block`.transactions.len:
          check renderTransaction(byHash.arm_Ok.transaction) ==
            renderTransaction(tb.arm_Ok.`block`.transactions[i])
      # The read's JSON is the stream's block in the core form: without the
      # ids and hashes, the signature beside it.
      let reads = captured(cap, "block")
      check reads.len == 1
      var streamed: JNode
      for p in captured(cap, "processed_block"):
        let id = p.get("block").get("header").get("id")
        if not id.isNil and id.kind == jStr and id.s == hexOf(tip.header_id):
          streamed = p.get("block")
      check not streamed.isNil
      if reads.len == 1 and not streamed.isNil:
        check not reads[0].get("signature").isNil
        check streamed.get("signature").isNil
        let c = sameJson(reads[0].without("signature"), coreOf(streamed))
        if c.isErr:
          checkpoint c.error
        check c.isOk
    let all = inst.typed(
      "blocks",
      BlockchainBlocksRequest(from_slot: 0, to_slot: high(uint64)),
      BlockchainBlocksResponse,
    )
    check all.kind == BlockchainBlocksResponseKind.Ok
    if all.kind == BlockchainBlocksResponseKind.Ok:
      let a = all.arm_Ok
      check a.blocks.len > 0 and a.next_slot.isNone
      var last = 0'u64
      for i, e in a.blocks:
        checkpoint "blocks[" & $i & "]"
        check e.kind == BlockchainBlocksEntryKind.Block
        if e.kind == BlockchainBlocksEntryKind.Block:
          let h = e.arm_Block.`block`.header
          check h.slot <= a.lib_slot
          if i > 0:
            check h.slot > last
          last = h.slot
          for k in 0 ..< newBlocksSeen():
            let n = newBlockEvent(k)
            if n.slot == h.slot:
              check n.parent_id == h.parent
      let past = inst.typed(
        "blocks",
        BlockchainBlocksRequest(from_slot: a.lib_slot + 1, to_slot: high(uint64)),
        BlockchainBlocksResponse,
      )
      check past.kind == BlockchainBlocksResponseKind.Ok
      if past.kind == BlockchainBlocksResponseKind.Ok:
        check past.arm_Ok.blocks.len == 0 and past.arm_Ok.next_slot.isNone
    let empty = inst.typed(
      "blocks",
      BlockchainBlocksRequest(from_slot: 5, to_slot: 4),
      BlockchainBlocksResponse,
    )
    check empty.kind == BlockchainBlocksResponseKind.Unavailable
    check empty.arm_Unavailable.code == "bad-request"
    discard inst.stop()

  test "open_metrics: too-large over a lowered bound, metrics-off with the library's off":
    for (hook, code) in [
      ("metrics_bound=1024", "too-large"), ("metrics_off=1", "metrics-off")
    ]:
      checkpoint hook
      let dir = module.devnetStateDir("metrics-" & code)
      writeFile(dir / "lcn-test-hooks", hook & "\n")
      var inst = module.start(dir, testConfig()).expect("a start")
      let om = inst.typed(
        "open_metrics", BlockchainOpenMetricsRequest(), BlockchainOpenMetricsResponse
      )
      check om.kind == BlockchainOpenMetricsResponseKind.Unavailable
      if om.kind == BlockchainOpenMetricsResponseKind.Unavailable:
        check om.arm_Unavailable.code == code
      discard inst.stop()

  test "[IMPL] deployment_info follows the fork digest: an era change gives new names, an unchanged digest leaves the keystore alone":
    # The flat standalone deployment with era 0 at 12-slot epochs (k = 2,
    # f = 1/2, phases 1, 1, 1: the library's own short-epoch era in
    # config/deployment/mod.rs's tests), then the same era again from a few
    # epochs ahead: its own fork digest (the era digest covers the first
    # epoch), reached by the wall clock while the node runs.
    let flat = readFile(flatDeployment)
    var short = flat
    for (a, b) in [
      (
        "epoch_stake_distribution_stabilization: 3",
        "epoch_stake_distribution_stabilization: 1",
      ),
      ("epoch_period_nonce_buffer: 3", "epoch_period_nonce_buffer: 1"),
      ("epoch_period_nonce_stabilization: 4", "epoch_period_nonce_stabilization: 1"),
      ("security_param: 30", "security_param: 2"),
      ("uncle_reference_window_in_block: 12", "uncle_reference_window_in_block: 1"),
      (
        "slot_activation_coeff:\n        numerator: 1\n        denominator: 20",
        "slot_activation_coeff:\n        numerator: 1\n        denominator: 2",
      ),
    ]:
      doAssert short.count(a) == 1, a
      short = short.replace(a, b)
    let dir = scratchDir("deployment-digest")
    let deployment = dir.parentDir / "deployment-digest.yaml"
    writeFile(deployment, short)
    # The first start reads where the clock is; the second runs the schedule.
    var inst = module.start(dir, testConfig(deployment = deployment)).expect("a start")
    let t0 =
      inst.typed("time_info", BlockchainTimeInfoRequest(), BlockchainTimeInfoResponse)
    discard inst.stop()
    check t0.kind == BlockchainTimeInfoResponseKind.Ok
    if t0.kind != BlockchainTimeInfoResponseKind.Ok:
      return
    check t0.arm_Ok.eras.len == 1 and t0.arm_Ok.eras[0].slots_per_epoch == 12
    let next = t0.arm_Ok.current_epoch + 6 # 72 s ahead: past the second start
    let lines = short.splitLines
    let era = lines.find("  0: !V1")
    let genesis = lines.find("genesis_block:")
    doAssert era >= 0 and genesis > era
    writeFile(
      deployment,
      (
        lines[0 .. era] & lines[era + 1 ..< genesis] & @["  " & $next & ": !V1"] &
        lines[era + 1 ..< genesis] & lines[genesis .. ^1]
      ).join("\n"),
    )
    inst = module.start(dir, testConfig(deployment = deployment)).expect("a start")
    proc digestNow(): string =
      let fd = inst.typed(
        "fork_digest", BlockchainForkDigestRequest(), BlockchainForkDigestResponse
      )
      if fd.kind == BlockchainForkDigestResponseKind.Ok:
        hexOf(fd.arm_Ok.fork_digest)
      else:
        ""

    proc deploymentNow(): BlockchainDeploymentInfoResponse =
      inst.typed(
        "deployment_info",
        BlockchainDeploymentInfoRequest(),
        BlockchainDeploymentInfoResponse,
      )

    let t1 =
      inst.typed("time_info", BlockchainTimeInfoRequest(), BlockchainTimeInfoResponse)
    check t1.kind == BlockchainTimeInfoResponseKind.Ok
    if t1.kind == BlockchainTimeInfoResponseKind.Ok:
      check t1.arm_Ok.eras.len == 2 and t1.arm_Ok.current_epoch < next
    let d0 = digestNow()
    let before = deploymentNow()
    check d0.len == 64 and before.kind == BlockchainDeploymentInfoResponseKind.Ok
    if before.kind != BlockchainDeploymentInfoResponseKind.Ok:
      echo "deployment_info: ",
        before.arm_Unavailable.code, ": ", before.arm_Unavailable.reason
      discard inst.stop()
      return
    check namesCarry(before.arm_Ok.protocol_names, d0)
    # The digest unchanged: the kept answer, the keystore unread (a load would
    # fail on it now).
    let keystore = dir / "keystore.yaml"
    check fileExists(keystore)
    setFilePermissions(keystore, {})
    let kept = deploymentNow()
    check digestNow() == d0
    setFilePermissions(keystore, {fpUserRead, fpUserWrite})
    check kept.kind == BlockchainDeploymentInfoResponseKind.Ok
    if kept.kind == BlockchainDeploymentInfoResponseKind.Ok:
      check kept.arm_Ok.protocol_names == before.arm_Ok.protocol_names
      check kept.arm_Ok.chain_id == before.arm_Ok.chain_id
      check kept.arm_Ok.genesis_time == before.arm_Ok.genesis_time
    else:
      echo "deployment_info with the keystore unreadable: ",
        kept.arm_Unavailable.code, ": ", kept.arm_Unavailable.reason
    # The era changes by the clock: new names, under the digest the node reports.
    check waitFor(
      "the next era",
      120.0,
      proc(): bool =
        let d = digestNow()
        d.len == 64 and d != d0,
    )
    let d1 = digestNow()
    let after = deploymentNow()
    check after.kind == BlockchainDeploymentInfoResponseKind.Ok
    if after.kind == BlockchainDeploymentInfoResponseKind.Ok:
      let a = after.arm_Ok.protocol_names
      let b = before.arm_Ok.protocol_names
      check namesCarry(a, d1)
      check a.blend != b.blend and a.cryptarchia != b.cryptarchia
      check a.chain_sync != b.chain_sync and a.mempool != b.mempool
      check a.kademlia == b.kademlia and a.identify == b.identify # chain-scoped
      check after.arm_Ok.chain_id == before.arm_Ok.chain_id
      echo "deployment_info across the era change: ",
        b.cryptarchia, " -> ", a.cryptarchia
    discard inst.stop()
