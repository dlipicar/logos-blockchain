## Small shared constants & helpers used by the by-path Nim test suites
## (now that the module implementation itself lives in `logos_module/rust/`).

import std/[json, os, strutils]
import results
import ../../generated/blockchain_module_types

const
  proverLogName* = "MyLogFile.log"

  ## [IMPL] I133: the 24 sorted environment names the library's own config/CLI reads.
  libraryEnvNames* = [
    "BLEND_ABSTAIN_ON_FAILURE", "BLEND_ADDR", "BLEND_SECRET_KEY_ID",
    "BLEND_SIGNING_KEY_ID", "CRYPTARCHIA_FUNDING_PK", "DEPLOYMENT", "HTTP_ALLOWED_HOST",
    "HTTP_CORS_ORIGIN", "HTTP_HOST", "LOG_ADDR", "LOG_APPENDER",
    "LOG_APPENDER_MAX_FILES", "LOG_BACKEND", "LOG_DIR", "LOG_FILTER", "LOG_FORMAT",
    "LOG_LEVEL", "LOG_PATH", "NET_HOST", "NET_INITIAL_PEERS", "NET_NODE_KEY",
    "NET_PORT", "SDP_FUNDING_PK", "STATE_PATH",
  ]

func proverDir*(stateDir: string): string =
  stateDir / "prover"

func proverLogPath*(stateDir: string): string =
  proverDir(stateDir) / proverLogName

func namesCarry*(p: BlockchainProtocolNames, digestHex: string): bool =
  let d = digestHex.toLowerAscii
  d in p.blend.toLowerAscii and d in p.cryptarchia.toLowerAscii and
    d in p.chain_sync.toLowerAscii and d in p.mempool.toLowerAscii

func decodeHex32(s: string): Result[seq[byte], string] =
  if s.len != 64:
    return err("not 64 hex chars")
  var o = newSeq[byte](32)
  for i in 0 ..< 32:
    try:
      o[i] = byte(parseHexInt(s[2 * i .. 2 * i + 1]))
    except ValueError:
      return err("bad hex")
  ok(o)

proc parseProcessedBlock*(text: string): Result[BlockchainChainProgressEvent, string] =
  try:
    let root = parseJson(text)
    let blk = root["block"]
    let hdr = blk["header"]
    let txs = blk["transactions"]
    ok(
      BlockchainChainProgressEvent(
        header_id: ?decodeHex32(hdr["id"].getStr),
        parent_id: ?decodeHex32(hdr["parent_block"].getStr),
        slot: uint64(hdr["slot"].getBiggestInt),
        transactions: uint32(txs.len),
        tip: ?decodeHex32(root["tip"].getStr),
        tip_slot: uint64(root["tip_slot"].getBiggestInt),
        lib: ?decodeHex32(root["lib"].getStr),
        lib_slot: uint64(root["lib_slot"].getBiggestInt),
      )
    )
  except CatchableError as e:
    err(e.msg)
