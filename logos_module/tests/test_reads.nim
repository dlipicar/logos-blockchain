## T13 (stepN-5-plan.md §7, §4.2; DECISIONS G470): v2 reads against a live devnet.
## (The offline golden, u64, unmapped, and BlocksPager unit tests now run in Cargo
## under `logos_module/rust/src/tests.rs`.)

import std/[algorithm, os, sequtils, strutils]
import unittest2
import ./support/[lbtest, librender, ljson, testhelpers]

func hexOf(b: seq[byte]): string =
  for x in b:
    result.add toHex(x).toLowerAscii

func without(n: JNode, key: string): JNode =
  result = JNode(kind: jObj, first: n.first, last: n.last)
  for i, k in n.keys:
    if k != key:
      result.keys.add k
      result.vals.add n.vals[i]

func with(n: JNode, key: string, v: JNode): JNode =
  result = JNode(kind: jObj, first: n.first, last: n.last, keys: n.keys, vals: n.vals)
  for i, k in n.keys:
    if k == key:
      result.vals[i] = v

func mapItems(n: JNode, f: proc(x: JNode): JNode {.noSideEffect.}): JNode =
  if n.packed:
    return n
  result = JNode(kind: jArr, first: n.first, last: n.last)
  for x in n.items:
    result.items.add f(x)

func coreOf(api: JNode): JNode =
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

func parsed(s: string): JNode =
  parseStrict(s).expect("valid JSON")

proc captured(dir, name: string): seq[JNode] =
  var files: seq[string]
  for f in walkFiles(dir / ("*-" & name & ".json")):
    files.add f
  files.sort()
  for f in files:
    result.add parsed(readFile(f))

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

    # lcn.metrics_source: collect_open_metrics_text & collect_metrics.
    let com = inst.typed(
      "collect_open_metrics_text",
      LcnNSMetricsSourceCollectOpenMetricsTextRequest(),
      LcnNSMetricsSourceCollectOpenMetricsTextResponse,
    )
    check com.kind == LcnNSMetricsSourceCollectOpenMetricsTextResponseKind.Map_text
    check com.arm_Map_text.text.endsWith("# EOF\n") and
      "time_current_slot" in com.arm_Map_text.text
    let cm = inst.typed(
      "collect_metrics",
      LcnNSMetricsSourceCollectMetricsRequest(),
      LcnNSMetricsSourceCollectMetricsResponse,
    )
    check cm.kind == LcnNSMetricsSourceCollectMetricsResponseKind.Map_failure
    check cm.arm_Map_failure.failure.code.kind ==
      LcnNSMetricsSourceFailureCodeChoiceKind.Unavailable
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
    # Testnet v0.4: pow_start_mining / pow_stop_mining, and `pow_status`
    # reports the running state after each.
    let pStart = inst.typed(
      "pow_start_mining",
      BlockchainPowStartMiningRequest(),
      BlockchainPowStartMiningResponse,
    )
    check pStart.kind == BlockchainPowStartMiningResponseKind.Ok
    let psOn = inst.typed(
      "pow_status", BlockchainPowStatusRequest(), BlockchainPowStatusResponse
    )
    check psOn.kind == BlockchainPowStatusResponseKind.Ok
    if psOn.kind == BlockchainPowStatusResponseKind.Ok:
      check psOn.arm_Ok.mining
    let pStop = inst.typed(
      "pow_stop_mining",
      BlockchainPowStopMiningRequest(),
      BlockchainPowStopMiningResponse,
    )
    check pStop.kind == BlockchainPowStopMiningResponseKind.Ok
    let psOff = inst.typed(
      "pow_status", BlockchainPowStatusRequest(), BlockchainPowStatusResponse
    )
    check psOff.kind == BlockchainPowStatusResponseKind.Ok
    if psOff.kind == BlockchainPowStatusResponseKind.Ok:
      check not psOff.arm_Ok.mining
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
      let com = inst.typed(
        "collect_open_metrics_text",
        LcnNSMetricsSourceCollectOpenMetricsTextRequest(),
        LcnNSMetricsSourceCollectOpenMetricsTextResponse,
      )
      check com.kind == LcnNSMetricsSourceCollectOpenMetricsTextResponseKind.Map_failure
      if com.kind == LcnNSMetricsSourceCollectOpenMetricsTextResponseKind.Map_failure:
        if code == "too-large":
          check com.arm_Map_failure.failure.code.kind ==
            LcnNSMetricsSourceFailureCodeChoiceKind.Too_large
        else:
          check com.arm_Map_failure.failure.code.kind ==
            LcnNSMetricsSourceFailureCodeChoiceKind.Metrics_off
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
    let era = lines.find("  0: !V2")
    let genesis = lines.find("genesis_block:")
    doAssert era >= 0 and genesis > era
    writeFile(
      deployment,
      (
        lines[0 .. era] & lines[era + 1 ..< genesis] & @["  " & $next & ": !V2"] &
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
