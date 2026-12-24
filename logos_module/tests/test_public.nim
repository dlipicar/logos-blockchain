## T23: the two public interfaces on a one-node devnet with 12-slot epochs:
## what an app that owns no node reads and hands in.
##
## - Without `public_send` in the configuration nothing can be handed in:
##   `send_terms` names no kind, and `send_transaction` answers "not-offered"
##   whatever the bytes are.
## - `chain_effects` leaves out no block, whatever it is asked: read page by
##   page from the first slot, every block names the one before it, up to the
##   tip; and one owner's notes, picked out of it, are the wallet's.
## - A signed transaction's bytes, read with `raw_transaction`, can be handed in
##   with `send_transaction`: here the node's own transfer, while it waits. The
##   same bytes again are taken again; other bytes are refused by name.
## - `chain_moved_event` comes with each block once the node is online.

import std/[os, sequtils, sets, tables]
import unittest2
import generated/blockchain_module_types
import support/[lbtest, spending]

let module = loadModule(buildModule())
armReportStub()

type
  Effects = BlockchainPublicReadChainEffectsResponse
  EffectsKind = BlockchainPublicReadChainEffectsResponseKind
  Sent = BlockchainPublicSendSendTransactionResponse
  SentKind = BlockchainPublicSendSendTransactionResponseKind
  RawKind = BlockchainPublicReadRawTransactionResponseKind
  TermsKind = BlockchainPublicReadTransactionTermsResponseKind

proc effects(inst: Instance, fromSlot: uint64, tip = Opt.none(seq[byte])): Effects =
  inst.typed(
    "chain_effects",
    BlockchainPublicReadChainEffectsRequest(from_slot: fromSlot, tip: tip),
    Effects,
  )

proc send(inst: Instance, bytes: seq[byte]): Sent =
  inst.typed(
    "send_transaction",
    BlockchainPublicSendSendTransactionRequest(transaction: bytes),
    Sent,
  )

proc sentCode(s: Sent): string =
  case s.kind
  of SentKind.Submitted:
    "submitted"
  of SentKind.Refused:
    s.arm_Refused.code
  of SentKind.Unavailable:
    "unavailable: " & s.arm_Unavailable.code

proc raw(
    inst: Instance, hash: seq[byte], header = Opt.none(seq[byte])
): BlockchainPublicReadRawTransactionResponse =
  inst.typed(
    "raw_transaction",
    BlockchainPublicReadRawTransactionRequest(tx_hash: hash, header_id: header),
    BlockchainPublicReadRawTransactionResponse,
  )

proc offer(inst: Instance): BlockchainPublicSendSendTermsResponse =
  inst.typed(
    "send_terms",
    BlockchainPublicSendSendTermsRequest(),
    BlockchainPublicSendSendTermsResponse,
  )

type Chain = object
  blocks: seq[BlockchainPublicReadBlockEffects]
  tip: seq[byte]

proc wholeChain(inst: Instance): Chain =
  ## Every block up to one tip, page by page, as an app reads them.
  var at = 0'u64
  while true:
    let tip =
      if result.tip.len == 0:
        Opt.none(seq[byte])
      else:
        Opt.some(result.tip)
    let page = inst.effects(at, tip)
    doAssert page.kind == EffectsKind.Ok, $page.kind
    if result.tip.len == 0:
      result.tip = page.arm_Ok.tip
    doAssert page.arm_Ok.tip == result.tip
    result.blocks.add page.arm_Ok.blocks
    if page.arm_Ok.next_slot.isNone:
      return
    doAssert page.arm_Ok.next_slot.get > at
    at = page.arm_Ok.next_slot.get

func operations(
    b: BlockchainPublicReadBlockEffects
): seq[BlockchainPublicReadOperationEffects] =
  for t in b.transactions:
    result.add t.operations
  result.add b.`block`

suite "T23 the public interfaces":
  test "without the operator's settings nothing can be handed in, and the reads answer":
    let dir = module.devnetStateDir("public-off")
    var inst = module.start(dir, shortConfig()).expect("a start")
    let terms = inst.offer()
    check terms.kind == BlockchainPublicSendSendTermsResponseKind.Ok
    check terms.arm_Ok.kinds.len == 0
    check inst.waitOnline()
    for bytes in [newSeq[byte](), @[0'u8], newSeq[byte](3_000_000)]:
      check inst.send(bytes).sentCode == "unavailable: not-offered"
    check inst.effects(0).kind == EffectsKind.Ok
    discard inst.stop()

  test "an app reads the chain whole, hands in a signed transaction, and sees it in a block":
    let dir = module.devnetStateDir("public")
    var cfg = shortConfig()
    cfg.public_send = Opt.some(
      BlockchainConfigPublicSend(
        kinds: @["transfer"],
        max_size: 100_000,
        max_operations: 4,
        max_waiting: 4,
        proofs_per_second: 20,
      )
    )
    clearEvents()
    var inst = module.start(dir, cfg).expect("a start")
    let offered = inst.offer()
    check offered.arm_Ok.kinds == @["transfer"]
    check offered.arm_Ok.max_size == 100_000 and offered.arm_Ok.max_operations == 4
    # Until the node is in step with the network it judges nothing.
    if not inst.online:
      check inst.send(@[1'u8, 2, 3]).sentCode in
        ["unavailable: not-online", "refused: malformed", "malformed"]
    check inst.waitOnline()

    let terms = inst.typed(
      "transaction_terms",
      BlockchainPublicReadTransactionTermsRequest(),
      BlockchainPublicReadTransactionTermsResponse,
    )
    check terms.kind == TermsKind.Ok
    check terms.arm_Ok.operation_gas.len == 11
    check terms.arm_Ok.execution_gas_price > 0
    check terms.arm_Ok.mode.kind ==
      BlockchainPublicReadTransactionTermsResponseAROkModeChoiceKind.Online
    let info = inst.nodeInfo()
    check info.kind == BlockchainNodeInfoResponseKind.Ok

    # A transfer the node's wallet signs, read back while it waits and handed
    # in again, as anyone can. A block may take it first: then its notes are
    # spent, and the next transfer gets its turn.
    let w = inst.wallet()
    require w.empty.len >= 1
    let dst = w.empty[0]
    var
      hash, bytes: seq[byte]
      id: seq[byte]
      transfers = 0'u64
      submitted = false
    while not submitted and transfers < 8:
      id = rid()
      check inst.epochRoom()
      let t = inst.transfer(id, w.stake, dst, 1000)
      require t.kind == BlockchainTransferFundsResponseKind.Submitted
      inc transfers
      hash = t.arm_Submitted.tx_hash
      let waiting = inst.raw(hash)
      if waiting.kind == RawKind.Ok:
        bytes = waiting.arm_Ok.transaction
        check waiting.arm_Ok.fork_digest == terms.arm_Ok.fork_digest
        let first = inst.send(bytes)
        check first.sentCode in ["submitted", "unknown-note"]
        if first.kind == SentKind.Submitted:
          submitted = true
          check first.arm_Submitted.tx_hash == hash
          check inst.send(bytes).sentCode in ["submitted", "unknown-note"]
      if not submitted:
        check inst.waitIncluded(id)
    echo "handed in: transfer ", transfers, ", ", bytes.len, " bytes"
    require submitted
    check inst.send(bytes[0 ..< bytes.len - 1]).sentCode == "malformed"
    check inst.send(bytes & 0'u8).sentCode == "malformed"
    check inst.send(newSeq[byte](100_001)).sentCode == "too-large"
    var forged = bytes
    forged[^1] = forged[^1] xor 1
    check inst.send(forged).sentCode in ["malformed", "bad-signature", "unknown-note"]

    check inst.waitIncluded(id)
    check inst.send(bytes).sentCode == "unknown-note"

    # The whole chain, block after block.
    let chain = inst.wholeChain()
    check chain.blocks.len > 1
    check chain.blocks[0].slot == 0
    for i in 1 ..< chain.blocks.len:
      check chain.blocks[i].parent_id == chain.blocks[i - 1].header_id
      check chain.blocks[i].slot > chain.blocks[i - 1].slot
    check chain.blocks[^1].header_id == chain.tip

    # The transfer is there, and the transaction's bytes are the block's.
    var holder: seq[byte]
    for b in chain.blocks:
      for tx in b.transactions:
        if tx.tx_hash == hash:
          holder = b.header_id
          check tx.operations.len >= 1
          check tx.operations.allIt(it.kind == "transfer")
          check tx.operations.anyIt(
            it.made.anyIt(it.value == 1000 and it.public_key == dst)
          )
    require holder.len == 32
    let held = inst.raw(hash, Opt.some(holder))
    check held.kind == RawKind.Ok and held.arm_Ok.transaction == bytes
    check inst.raw(hash, Opt.some(chain.blocks[0].header_id)).kind == RawKind.Not_found
    # The first block's own transaction can be read too.
    let origin = chain.blocks[0].transactions[0].tx_hash
    check inst.raw(origin, Opt.some(chain.blocks[0].header_id)).kind == RawKind.Ok

    # What the app works out for one key is what the wallet says of it.
    var made: Table[string, uint64]
    for b in chain.blocks:
      for op in b.operations:
        for n in op.made:
          if n.public_key == dst:
            made[$op.op_id.get & "/" & $n.output_index] = n.value
    check toSeq(made.values).foldl(a + b, 0'u64) == 1000 * transfers
    check inst.balanceOf(dst) == 1000 * transfers

    # From a later slot: a block at once, the one the whole read has there.
    let middle = chain.blocks[chain.blocks.len div 2]
    let part = inst.effects(middle.slot, Opt.some(chain.tip))
    check part.kind == EffectsKind.Ok
    check part.arm_Ok.blocks[0].header_id == middle.header_id
    let gap = inst.effects(chain.blocks[^2].slot + 1, Opt.some(chain.tip))
    check gap.kind == EffectsKind.Ok and gap.arm_Ok.blocks.len == 1
    check inst.effects(0, Opt.some(newSeq[byte](32))).kind == EffectsKind.Not_found
    # The first block writes to channel 0, so that one is there.
    proc channel(id: seq[byte]): BlockchainPublicReadChannelViewResponse =
      inst.typed(
        "channel_view",
        BlockchainPublicReadChannelViewRequest(channel_id: id),
        BlockchainPublicReadChannelViewResponse,
      )

    check channel(newSeq[byte](32)).kind ==
      BlockchainPublicReadChannelViewResponseKind.Ok
    check channel(newSeqWith(32, 0xee'u8)).kind ==
      BlockchainPublicReadChannelViewResponseKind.Not_found

    # The event: a tip after the node came online, each once.
    check waitFor(
      "chain_moved_event",
      60.0,
      proc(): bool =
        movedEventsSeen() >= 2,
    )
    let (a, b) = (movedEvent(movedEventsSeen() - 2), movedEvent(movedEventsSeen() - 1))
    check a.tip != b.tip and b.lib_slot >= a.lib_slot
    check movedEventsSeen() <= eventsSeen()
    check eventsRefused() == 0
    discard inst.stop()
