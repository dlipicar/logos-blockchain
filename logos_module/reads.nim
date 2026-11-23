## v2's reads with a struct value, from the glue's copy into the contract's
## types (logos-core-nim tier5-plans/stepN-5-plan.md §3, §4.2; DECISIONS
## G469, G470).
##
## Each proc takes the result `lbg_take` handed over, on the module thread,
## in a plain (not async) proc: the `importc` struct never goes into a case
## object, which refc would copy as zeros (logos-core-nim's
## build/scratch/upstream/ISSUES.md #195). The caller releases it. An enum
## value the mapping does not know, or a list past its bound, is an error:
## the call answers `unmapped` or `too-large`, never a guess.

{.push raises: [], gcsafe.}

import results
import ./generated/blockchain_module_types
import ./[jmaps, lbffi]

export results, jmaps

const maxLocator* = 512 ## the contract's `locators` item bound

template items(r: LbgResult, T: typedesc): ptr UncheckedArray[T] =
  cast[ptr UncheckedArray[T]](r.items)

func bytes32(a: array[32, uint8]): seq[byte] =
  @a

func bounded(r: LbgResult, what: string): Result[int, ReadError] =
  let n = int(r.nitems)
  if n > maxListItems:
    return err(tooLarge(what & ": " & $n & " items, past " & $maxListItems))
  if n > 0 and r.items.isNil:
    return err(unmapped(what & ": no items"))
  ok(n)

proc bigText*(r: LbgResult): string =
  ## The glue's copy of the library's text.
  if r.big.isNil:
    return ""
  result = newString(int(r.big_len))
  if r.big_len > 0:
    copyMem(addr result[0], r.big, int(r.big_len))

proc mapTimeInfo*(r: LbgResult): Result[BlockchainTimeInfoResponseAROkMap, ReadError] =
  let n = ?r.bounded("time_info's eras")
  if n == 0:
    return err(unmapped("time_info with no era"))
  let t = r.v.time
  var eras = newSeqOfCap[BlockchainEraTiming](n)
  let a = r.items(EraTiming)
  for i in 0 ..< n:
    eras.add BlockchainEraTiming(
      first_epoch: a[i].first_epoch,
      slot_duration_ms: a[i].slot_duration_ms,
      slots_per_epoch: a[i].slots_per_epoch,
    )
  ok(
    BlockchainTimeInfoResponseAROkMap(
      genesis_time: t.genesis_time_unix,
      current_slot: t.current_slot,
      current_epoch: t.current_epoch,
      eras: eras,
    )
  )

proc mapKnownAddresses*(
    r: LbgResult
): Result[BlockchainKnownAddressesResponseAROkMap, ReadError] =
  let n = ?r.bounded("known_addresses")
  var keys = newSeqOfCap[BlockchainKey](n)
  let a = cast[ptr UncheckedArray[uint8]](r.items)
  for i in 0 ..< n:
    var k = newSeq[byte](32)
    copyMem(addr k[0], addr a[32 * i], 32)
    keys.add k
  ok(BlockchainKnownAddressesResponseAROkMap(addresses: keys))

proc mapBalance*(r: LbgResult): Result[BlockchainBalanceResponseAROkMap, ReadError] =
  ok(BlockchainBalanceResponseAROkMap(balance: r.value))

proc mapWalletNotes*(
    r: LbgResult
): Result[BlockchainWalletNotesResponseAROkMap, ReadError] =
  let n = ?r.bounded("wallet_notes")
  var notes = newSeqOfCap[BlockchainWalletNote](n)
  let a = r.items(WalletNote)
  for i in 0 ..< n:
    notes.add BlockchainWalletNote(id: bytes32(a[i].id), value: a[i].value)
  ok(BlockchainWalletNotesResponseAROkMap(tip: bytes32(r.v.notes.tip), notes: notes))

proc mapLeaderAgedNotes*(
    r: LbgResult
): Result[BlockchainLeaderAgedNotesResponseAROkMap, ReadError] =
  let n = ?r.bounded("leader_aged_notes")
  var notes = newSeqOfCap[BlockchainLeaderAgedNote](n)
  let a = r.items(LeaderAgedNote)
  for i in 0 ..< n:
    notes.add BlockchainLeaderAgedNote(
      id: bytes32(a[i].id), value: a[i].value, public_key: bytes32(a[i].public_key)
    )
  ok(
    BlockchainLeaderAgedNotesResponseAROkMap(
      tip: bytes32(r.v.aged.tip), notes: notes, total_value: r.v.aged.total_value
    )
  )

proc mapClaimableVouchers*(
    r: LbgResult
): Result[BlockchainClaimableVouchersResponseAROkMap, ReadError] =
  let n = ?r.bounded("claimable_vouchers")
  var vouchers = newSeqOfCap[BlockchainClaimableVoucher](n)
  let a = r.items(ClaimableVoucher)
  for i in 0 ..< n:
    vouchers.add BlockchainClaimableVoucher(
      commitment: bytes32(a[i].commitment), nullifier: bytes32(a[i].nullifier)
    )
  let v = r.v.vouchers
  ok(
    BlockchainClaimableVouchersResponseAROkMap(
      tip: bytes32(v.tip),
      vouchers: vouchers,
      reward_amount: v.reward_amount,
      total_claimable: v.total_claimable,
    )
  )

func opt[T](isSome: bool, v: T): Opt[T] =
  if isSome:
    Opt.some(v)
  else:
    Opt.none(T)

proc mapPowStatus*(
    r: LbgResult
): Result[BlockchainPowStatusResponseAROkMap, ReadError] =
  let n = ?r.bounded("pow_status's targets")
  let p = r.v.pow
  let unit =
    case p.auto_claim.tick_unit
    of 0:
      BlockchainTickUnit(kind: BlockchainTickUnitKind.Seconds)
    of 1:
      BlockchainTickUnit(kind: BlockchainTickUnitKind.Slots)
    else:
      return err(unmapped("a tick unit " & $p.auto_claim.tick_unit))
  var targets = newSeqOfCap[BlockchainPowClaimTarget](n)
  let a = r.items(PoWClaimTargetStatus)
  for i in 0 ..< n:
    targets.add BlockchainPowClaimTarget(
      public_key: bytes32(a[i].public_key),
      threshold: a[i].threshold,
      balance: opt(a[i].balance.is_some, a[i].balance.value),
    )
  ok(
    BlockchainPowStatusResponseAROkMap(
      mining: p.is_mining,
      rewards_enabled: p.are_rewards_enabled,
      auto_claim: BlockchainPowAutoClaim(
        armed: p.auto_claim.is_armed,
        tick: p.auto_claim.tick,
        tick_unit: unit,
        targets: targets,
      ),
    )
  )

proc mapPowClaimableRewards*(
    r: LbgResult
): Result[BlockchainPowClaimableRewardsResponseAROkMap, ReadError] =
  let n = ?r.bounded("pow_claimable_rewards")
  var slots = newSeqOfCap[uint64](n)
  let a = r.items(uint64)
  for i in 0 ..< n:
    slots.add a[i]
  ok(
    BlockchainPowClaimableRewardsResponseAROkMap(
      claimable_tickets: uint64(r.v.rewards.claimable_tickets),
      slots_until_expiry: slots,
    )
  )

proc mapBlendRequirements*(
    r: LbgResult
): Result[BlockchainBlendRequirementsResponseAROkMap, ReadError] =
  let b = r.v.blend_requirements
  ok(
    BlockchainBlendRequirementsResponseAROkMap(
      minimum_stake: b.minimum_stake,
      declaration_activation_delay_epochs: b.declaration_activation_delay_epochs,
      withdrawal_unlock_delay_epochs: b.withdrawal_unlock_delay_epochs,
      inactivity_timeout_epochs: b.inactivity_timeout_epochs,
      minimum_network_size_for_rewards: b.minimum_network_size_for_rewards,
    )
  )

proc mapBlendRewards*(
    r: LbgResult
): Result[BlockchainBlendRewardsResponseAROkMap, ReadError] =
  let b = r.v.blend_rewards
  var estimate = Opt.none(BlockchainBlendRewardEstimate)
  if b.estimate.is_some:
    let e = b.estimate.value
    estimate = Opt.some(
      BlockchainBlendRewardEstimate(
        activity_epoch: e.activity_epoch,
        pool: e.pool,
        network_size: e.network.size,
        network_proofs: e.network.proofs,
        in_activity_epoch: e.in_activity_epoch,
        did_submit_proof: e.did_submit_proof,
        is_premium: e.is_premium,
        estimated_reward: e.estimated_reward,
      )
    )
  ok(BlockchainBlendRewardsResponseAROkMap(zk_id: bytes32(b.zk_id), estimate: estimate))

func declarationState(v: cint): Result[BlockchainDeclarationState, ReadError] =
  type K = BlockchainDeclarationStateKind
  let k =
    case v
    of 0:
      K.Not_declared
    of 1:
      K.Pending
    of 2:
      K.Activating
    of 3:
      K.Active
    of 4:
      K.Inactive
    of 5:
      K.Withdrawn
    else:
      return err(unmapped("a declaration state " & $v))
  ok(BlockchainDeclarationState(kind: k))

func proofState(v: cint): Result[BlockchainProofState, ReadError] =
  type K = BlockchainProofStateKind
  let k =
    case v
    of 0:
      K.Pending
    of 1:
      K.Accepted
    of 2:
      K.Failed
    of 3:
      K.Not_required
    else:
      return err(unmapped("a proof state " & $v))
  ok(BlockchainProofState(kind: k))

func proofReason(v: cint): Result[BlockchainProofReason, ReadError] =
  type K = BlockchainProofReasonKind
  let k =
    case v
    of 0:
      K.No_proof
    of 1:
      K.Declaration_not_found
    of 2:
      K.Funding_failed
    of 3:
      K.Transaction_build_failed
    of 4:
      K.Mempool_rejected
    of 5:
      K.First_epoch
    of 6:
      K.Network_below_minimum
    of 7:
      K.Not_in_activity_epoch
    else:
      return err(unmapped("a proof reason " & $v))
  ok(BlockchainProofReason(kind: k))

proc strings(r: LbgResult, what: string, maxLen: int): Result[seq[string], ReadError] =
  ## The glue's NUL-separated copy, each string valid UTF-8 of at most
  ## `maxLen` bytes.
  let n = int(r.nstrs)
  if n > maxListItems:
    return err(tooLarge(what & ": " & $n))
  var list: seq[string]
  var at = 0
  let total = int(r.strs_len)
  for _ in 0 ..< n:
    var s = ""
    while at < total and r.strs[at] != '\0':
      s.add r.strs[at]
      inc at
    if at >= total:
      return err(unmapped("a " & what & " list cut short"))
    inc at
    if s.len > maxLen or not s.validUtf8:
      return err(unmapped("a " & what & " the contract cannot carry"))
    list.add s
  ok(list)

proc locators(r: LbgResult): Result[seq[string], ReadError] =
  r.strings("locator", maxLocator)

proc mapDeploymentInfo*(
    r: LbgResult
): Result[BlockchainDeploymentInfoResponseAROkMap, ReadError] =
  ## The glue's copy of `DeploymentInfo`: `genesis_time` in `value`,
  ## eight strings in the glue's order.
  if r.nstrs != 8:
    return err(unmapped("a deployment description of " & $r.nstrs & " strings"))
  let s = ?r.strings("deployment name", 256)
  for i, x in s:
    if x.len == 0 or (i == 1 and x.len > 64):
      return err(unmapped("a deployment name the contract cannot carry"))
  if r.value > uint64(high(uint32)):
    return err(unmapped("a genesis time of " & $r.value))
  ok(
    BlockchainDeploymentInfoResponseAROkMap(
      chain_id: s[0],
      genesis_time: uint32(r.value),
      node_version: s[1],
      protocol_names: BlockchainProtocolNames(
        blend: s[2],
        cryptarchia: s[3],
        kademlia: s[4],
        identify: s[5],
        chain_sync: s[6],
        mempool: s[7],
      ),
    )
  )

proc mapBlendStatus*(
    r: LbgResult
): Result[BlockchainBlendStatusResponseAROkMap, ReadError] =
  let b = r.v.blend
  let declaration_state2 = ?declarationState(b.sdp.declaration_state)
  var resp = BlockchainBlendStatusResponseAROkMap(
    declaration_state: declaration_state2, current_epoch: b.sdp.current_epoch
  )
  if b.sdp.declaration.is_some:
    let d = b.sdp.declaration.value
    let locators = ?r.locators()
    resp.declaration = Opt.some(
      BlockchainBlendDeclaration(
        id: bytes32(d.id.raw),
        provider_id: bytes32(d.declaration.provider_id),
        locked_note_id: bytes32(d.declaration.locked_note_id),
        locators: locators,
        zk_id: bytes32(d.declaration.zk_id),
        created_epoch: d.declaration.created_epoch,
        withdraw_at:
          opt(d.declaration.withdraw_at.is_some, d.declaration.withdraw_at.value),
        first_epoch_in_snapshot: d.first_epoch_in_snapshot,
      )
    )
  if b.sdp.activity.is_some:
    let a = b.sdp.activity.value
    var reason = Opt.none(BlockchainProofReason)
    if a.proof_state.reason.is_some:
      reason = Opt.some(?proofReason(a.proof_state.reason.value))
    let proof = ?proofState(a.proof_state.kind)
    resp.activity = Opt.some(
      BlockchainBlendActivity(
        activity_epoch: opt(a.activity_epoch.is_some, a.activity_epoch.value),
        proof: proof,
        proof_reason: reason,
        last_active_epoch: a.last_active_epoch,
        last_fee: opt(a.last_fee.is_some, a.last_fee.value),
      )
    )
  if b.core.is_some:
    let c = b.core.value
    resp.core = Opt.some(
      BlockchainBlendCore(
        epoch_peers_total: uint64(c.epoch_peers.total),
        epoch_peers_healthy: uint64(c.epoch_peers.healthy),
        tokens_collected_in_current_epoch: uint64(c.tokens_collected_in_current_epoch),
      )
    )
  ok(resp)

# The text the glue copied (jmaps.nim) ----------------------------------------------

proc mapForkDigest*(
    r: LbgResult
): Result[BlockchainForkDigestResponseAROkMap, ReadError] =
  forkDigestOf(r.bigText)

proc mapOpenMetrics*(
    r: LbgResult
): Result[BlockchainOpenMetricsResponseAROkMap, ReadError] =
  openMetricsOf(r.bigText)

proc mapBlock*(r: LbgResult): Result[BlockchainBlockResponseAROkMap, ReadError] =
  blockOf(r.bigText)

proc mapTransaction*(
    r: LbgResult
): Result[BlockchainTransactionResponseAROkMap, ReadError] =
  transactionOf(r.bigText)

proc mapFunded*(
    r: LbgResult
): Result[BlockchainWalletFundTxResponseAROkMap, ReadError] =
  fundedOf(r.bigText)

proc mapBlockEvents*(
    r: LbgResult
): Result[BlockchainBlockEventsResponseAROkMap, ReadError] =
  blockEventsOf(r.bigText)

proc mapChannelState*(
    r: LbgResult
): Result[BlockchainChannelStateResponseAROkMap, ReadError] =
  channelStateOf(r.bigText)

proc mapBlendInfo*(
    r: LbgResult
): Result[BlockchainBlendInfoResponseAROkMap, ReadError] =
  blendInfoOf(r.bigText)

proc mapBlocksWindow*(r: LbgResult): Result[BlocksWindow, ReadError] =
  blocksWindowOf(r.bigText)

{.pop.}
