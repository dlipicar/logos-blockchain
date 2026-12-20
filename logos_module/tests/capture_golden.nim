## The golden capture (stepN-5-plan.md §4.2; DECISIONS G470): the pinned library
## on the single-node devnet, each read whose answer is JSON called once, and
## the library's text, as the glue received it (the test-hook build's
## `capture_dir`), written into `tests/golden/` as `<read>.json`, with the
## first processed block and LIB block of the subscriptions. T13 maps them and
## compares the typed values field by field. A library bump reruns this tool;
## nobody edits the files by hand.
##
## Not a suite: run it on its own, as a suite is (`n51-mac.sh <tag> orc --
## capture_golden`). `LBM_GOLDEN_OUT` names another output directory.

import std/[algorithm, os, strutils]
import support/lbtest

let module = loadModule(buildModule())
armReportStub()

let outDir = getEnv("LBM_GOLDEN_OUT", currentSourcePath().parentDir / "golden")
let dir = module.devnetStateDir("capture")
let cap = dir.parentDir / "capture"
removeDir(cap)
createDir(cap)
writeFile(dir / "lcn-test-hooks", "capture_dir=" & cap & "\n")
clearEvents()
var inst = module.start(dir, testConfig()).expect("a start")
doAssert waitFor(
  "the LIB past genesis",
  300.0,
  proc(): bool =
    libEventsSeen() >= 2,
)
let tip = newBlockEvent(newBlocksSeen() - 1)
discard
  inst.typed("fork_digest", BlockchainForkDigestRequest(), BlockchainForkDigestResponse)
discard inst.typed(
  "open_metrics", BlockchainOpenMetricsRequest(), BlockchainOpenMetricsResponse
)
discard
  inst.typed("blend_info", BlockchainBlendInfoRequest(), BlockchainBlendInfoResponse)
discard inst.typed(
  "block", BlockchainBlockRequest(header_id: tip.header_id), BlockchainBlockResponse
)
discard inst.typed(
  "block_events",
  BlockchainBlockEventsRequest(header_id: tip.header_id),
  BlockchainBlockEventsResponse,
)
discard inst.typed(
  "blocks",
  BlockchainBlocksRequest(from_slot: event(0).slot, to_slot: high(uint64)),
  BlockchainBlocksResponse,
)
discard inst.stop()

# The first capture of each name.
var files: seq[string]
for f in walkFiles(cap / "*.json"):
  files.add f
files.sort()
createDir(outDir)
var kept: seq[string]
for f in files:
  let name = f.extractFilename.split('-', 1)[1]
  if name notin kept:
    kept.add name
    copyFile(f, outDir / name)
echo "golden: ", kept.join(", "), " -> ", outDir
