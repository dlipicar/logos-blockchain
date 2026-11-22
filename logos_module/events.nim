## The library's processed-block JSON as `blockchain.chain_progress_event`
## (logos-core-nim tier5-plans/stepN-3-plan.md §3.2, "Mapping").
##
## The library serializes `ApiProcessedBlockEvent`
## (`nodes/node/binary/src/api/serializers/blocks.rs`): `block` (its `header`
## with `id`, `parent_block` and `slot`, and its `transactions`), `tip`,
## `tip_slot`, `lib` and `lib_slot`. Header ids are 64 hex digits, slots
## integers. A field that is missing or malformed drops the event: the caller
## counts and logs it, and never publishes it half-filled.

{.push raises: [], gcsafe.}

import std/json
import results
import ./generated/blockchain_module_types

export results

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

func hexId(s: string): Result[seq[byte], string] =
  if s.len != 64:
    return err("a header id of " & $s.len & " hex digits")
  var b = newSeq[byte](32)
  for i in 0 ..< 32:
    let hi = nibble(s[2 * i])
    let lo = nibble(s[2 * i + 1])
    if hi < 0 or lo < 0:
      return err("a header id that is not hex")
    b[i] = byte(hi * 16 + lo)
  ok(b)

proc field(n: JsonNode, key: string): Result[JsonNode, string] =
  let v = n{key}
  if v.isNil:
    return err("no `" & key & "`")
  ok(v)

proc id(n: JsonNode, key: string): Result[seq[byte], string] =
  let v = ?n.field(key)
  if v.kind != JString:
    return err("`" & key & "` is not a string")
  hexId(v.getStr).mapErr(
    proc(e: string): string =
      "`" & key & "`: " & e
  )

proc slot(n: JsonNode, key: string): Result[uint64, string] =
  let v = ?n.field(key)
  if v.kind != JInt or v.getBiggestInt < 0:
    return err("`" & key & "` is not a slot")
  ok(uint64(v.getBiggestInt))

proc parseProcessedBlock*(text: string): Result[BlockchainChainProgressEvent, string] =
  let root =
    try:
      parseJson(text)
    except CatchableError as e:
      return err("not JSON: " & e.msg)
  let blk = ?root.field("block")
  let header = ?blk.field("header")
  let txs = ?blk.field("transactions")
  if txs.kind != JArray or txs.len > int(high(uint32)):
    return err("`transactions` is not a list")
  ok(
    BlockchainChainProgressEvent(
      header_id: ?header.id("id"),
      parent_id: ?header.id("parent_block"),
      slot: ?header.slot("slot"),
      transactions: uint32(txs.len),
      tip: ?root.id("tip"),
      tip_slot: ?root.slot("tip_slot"),
      lib: ?root.id("lib"),
      lib_slot: ?root.slot("lib_slot"),
    )
  )

{.pop.}
