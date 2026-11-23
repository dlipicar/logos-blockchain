## What N-5.2's suites share (stepN-5-plan.md §7): the short-epoch
## deployment, random request ids, the wallet's keys and notes, and the spend
## records as `spend_status` and the test-hook report give them.

import std/[algorithm, os, strutils, sysrand, tables, times]
import results
import ../../generated/blockchain_module_types
import ../../generated/blockchain_module_configuration_types
import ./lbtest

export results

proc rid*(): seq[byte] =
  ## A random request id, as the README asks of callers.
  let b = urandom(16)
  doAssert b.len == 16
  b

proc shortEpochDeployment*(dir: string): string =
  ## The flat standalone deployment with era 0 at 12-slot epochs (k = 2,
  ## f = 1/2, phases 1, 1, 1: the library's own short-epoch era in
  ## config/deployment/mod.rs's tests) and a PoW claim window of one epoch,
  ## generated here, never hand-edited.
  var short = readFile(flatDeployment)
  for (a, b) in [
    (
      "epoch_stake_distribution_stabilization: 3",
      "epoch_stake_distribution_stabilization: 1",
    ),
    ("epoch_period_nonce_buffer: 3", "epoch_period_nonce_buffer: 1"),
    ("epoch_period_nonce_stabilization: 4", "epoch_period_nonce_stabilization: 1"),
    ("security_param: 30", "security_param: 2"),
    # A ticket's claim carries its anchor block's epoch nonce, and the
    # ledger takes only the current or the previous epoch's
    # (core/src/mantle/ops/pow.rs, `validate_epoch_nonce`), while the miner
    # searches on every block in the window (services/pow/src/tickets.rs).
    # At 300 slots that is 25 of these epochs, so most tickets' claims were
    # removed by the next block (T15, Mac). Twelve slots, one epoch, keep
    # every claim in the window within the nonces the ledger takes.
    ("slot_window: 300", "slot_window: 12"),
    ("uncle_reference_window_in_block: 12", "uncle_reference_window_in_block: 1"),
    (
      "slot_activation_coeff:\n        numerator: 1\n        denominator: 20",
      "slot_activation_coeff:\n        numerator: 1\n        denominator: 2",
    ),
  ]:
    doAssert short.count(a) == 1, a
    short = short.replace(a, b)
  result = dir / "short-epoch.yaml"
  writeFile(result, short)

proc shortConfig*(mining = false): BlockchainConfigRoot =
  ## `testConfig` on the short-epoch deployment. PoW auto-claim off
  ## (`targets: []`), so tickets wait for `pow_claim` and mining does not stop
  ## when the keystore's target is funded; `mining` starts it at the start.
  result = testConfig(deployment = shortEpochDeployment(scratchDir("short-epoch")))
  result.pow = Opt.some(
    BlockchainConfigPow(
      auto_claim: Opt.some(false),
      mining: (if mining: Opt.some(true) else: Opt.none(bool)),
    )
  )

proc online*(inst: Instance): bool =
  let c = inst.cryptarchia()
  c.kind == BlockchainCryptarchiaInfoResponseKind.Ok and
    c.arm_Ok.mode.kind == BlockchainCryptarchiaInfoResponseAROkModeChoiceKind.Online

proc waitOnline*(inst: Instance, seconds = 120.0): bool =
  waitFor(
    "online",
    seconds,
    proc(): bool =
      inst.online,
  )

proc addresses*(inst: Instance): seq[seq[byte]] =
  let k = inst.typed(
    "known_addresses",
    BlockchainKnownAddressesRequest(),
    BlockchainKnownAddressesResponse,
  )
  doAssert k.kind == BlockchainKnownAddressesResponseKind.Ok
  k.arm_Ok.addresses

proc notesOf*(inst: Instance, key: seq[byte]): seq[BlockchainWalletNote] =
  let n = inst.typed(
    "wallet_notes",
    BlockchainWalletNotesRequest(address: key),
    BlockchainWalletNotesResponse,
  )
  if n.kind == BlockchainWalletNotesResponseKind.Ok:
    return n.arm_Ok.notes

proc balanceOf*(inst: Instance, key: seq[byte]): uint64 =
  for n in inst.notesOf(key):
    result += n.value

proc status*(inst: Instance, id: seq[byte]): BlockchainSpendStatusResponse =
  inst.typed(
    "spend_status",
    BlockchainSpendStatusRequest(request_id: id),
    BlockchainSpendStatusResponse,
  )

proc statusKind*(inst: Instance, id: seq[byte]): BlockchainSpendStatusResponseKind =
  inst.status(id).kind

proc waitIncluded*(inst: Instance, id: seq[byte], seconds = 90.0): bool =
  waitFor(
    "inclusion",
    seconds,
    proc(): bool =
      inst.statusKind(id) == BlockchainSpendStatusResponseKind.Included,
  )

proc tipSlot*(inst: Instance): uint64 =
  ## The tip's slot, 0 while the node answers no chain.
  let c = inst.cryptarchia()
  if c.kind == BlockchainCryptarchiaInfoResponseKind.Ok:
    return c.arm_Ok.slot

proc epochRoom*(inst: Instance, room = 8'u64, tipOf: proc(): uint64 = nil): bool =
  ## Waits until the epoch has `room` slots left and the funding node's tip
  ## (`inst`'s, or `tipOf`'s) is in it (single-era deployments only). The
  ## library funds its own spends (`transfer_funds`,
  ## `channel_deposit_with_notes`, the SDP declarations) at the tip's storage
  ## price with no reserve, and the price moves at each epoch's first block:
  ## a spend priced on one epoch's tip and selected in the next epoch is
  ## removed when the price rose (ISSUES.md 220). That includes a spend sent
  ## in a new epoch before its first block, priced on the last epoch's tip.
  ## So a spend that must land is sent with room before the change and its
  ## node's tip in the epoch; at f = 1/2 and 1 s slots, eight slots hold
  ## about four blocks.
  waitFor(
    "room in the epoch",
    60.0,
    proc(): bool =
      let t =
        inst.typed("time_info", BlockchainTimeInfoRequest(), BlockchainTimeInfoResponse)
      if t.kind != BlockchainTimeInfoResponseKind.Ok or t.arm_Ok.eras.len != 1:
        return false
      let spe = t.arm_Ok.eras[0].slots_per_epoch
      let now = t.arm_Ok.current_slot
      if spe - now mod spe < room:
        return false
      let tip = (if tipOf == nil: inst.tipSlot else: tipOf())
      tip div spe == now div spe,
  )

template unavailableCode*(r: untyped): string =
  ## A response's `unavailable` code, or "" for any other arm. `r` is
  ## evaluated once: a call written in place is made once.
  block:
    let x = r
    (if x.kind == typeof(x.kind).Unavailable: x.arm_Unavailable.code else: "")

proc transfer*(
    inst: Instance, id: seq[byte], src, dst: seq[byte], amount: uint64
): BlockchainTransferFundsResponse =
  inst.typed(
    "transfer_funds",
    BlockchainTransferFundsRequest(
      request_id: id,
      change_public_key: src,
      funding_public_keys: @[src],
      recipient_public_key: dst,
      amount: amount,
    ),
    BlockchainTransferFundsResponse,
  )

proc withdraw*(inst: Instance, id: seq[byte]): BlockchainBlendWithdrawResponse =
  inst.typed(
    "blend_withdraw",
    BlockchainBlendWithdrawRequest(request_id: id),
    BlockchainBlendWithdrawResponse,
  )

proc keystoreKey*(stateDir, title: string): seq[byte] =
  ## A public key of the keystore by its title, from its `public_keys`
  ## section: the library's own file, read as data.
  var inPublic = false
  for raw in readFile(stateDir / "keystore.yaml").splitLines:
    if raw.len > 0 and raw[0] != ' ':
      inPublic = raw.strip == "public_keys:"
      continue
    let line = raw.strip
    if inPublic and line.startsWith(title & ": "):
      let h = line[title.len + 2 .. ^1].strip
      doAssert h.len == 64, title & ": " & h
      for i in 0 ..< 32:
        result.add byte(parseHexInt(h[2 * i .. 2 * i + 1]))
      return
  doAssert false, "no " & title & " in the keystore"

type Wallet* = object
  ## The devnet keystore's wallet keys by role (`keystore.yaml`'s titles,
  ## the library's own): what each service pays from or into decides which a
  ## suite may spend.
  stake*: seq[byte] ## `Stake`: most of the funds, the leader's stake; spent
  ## on short epochs only, where its change ages within one epoch
  sdp*: seq[byte] ## `SdpFunding`: one note; pays SDP declarations
  leader*: seq[byte] ## `LeaderFunding`: one note; pays leader claims' fees
  blendZk*: seq[byte] ## `BlendZk`: its note is locked by the genesis declaration
  powClaim*: seq[byte] ## `PoWClaim`: where PoW claims pay
  empty*: seq[seq[byte]] ## wallet keys holding nothing at the first read,
  ## `PoWClaim` last

proc wallet*(inst: Instance): Wallet =
  let dir = inst.stateDir
  result = Wallet(
    stake: keystoreKey(dir, "Stake"),
    sdp: keystoreKey(dir, "SdpFunding"),
    leader: keystoreKey(dir, "LeaderFunding"),
    blendZk: keystoreKey(dir, "BlendZk"),
    powClaim: keystoreKey(dir, "PoWClaim"),
  )
  var last: seq[seq[byte]]
  for k in inst.addresses:
    if inst.notesOf(k).len == 0:
      if k == result.powClaim:
        last.add k
      else:
        result.empty.add k
  result.empty.add last

proc spendReport*(stateDir: string): Table[string, string] =
  ## `lcn-test-hooks.spends`, written at destroy: the record writes, then one
  ## line per method with its library call times.
  let p = stateDir / "lcn-test-hooks.spends"
  if not fileExists(p):
    return
  let lines = readFile(p).strip.splitLines
  for kv in lines[0].splitWhitespace:
    let x = kv.split('=', 1)
    if x.len == 2:
      result[x[0]] = x[1]
  for line in lines[1 ..^ 1]:
    let x = line.split('=', 1)
    if x.len == 2:
      result["call:" & x[0]] = x[1]

proc callTimes*(report: Table[string, string], name: string): seq[float] =
  for x in report.getOrDefault("call:" & name).split(','):
    if x.len > 0:
      result.add parseFloat(x)

proc writeTimes*(report: Table[string, string]): seq[float] =
  ## Each record write's time, in order.
  for x in report.getOrDefault("write_ms").split(','):
    if x.len > 0:
      result.add parseFloat(x)

proc summary*(xs: seq[float]): string =
  ## n, median, 95th percentile and maximum, for the figures sent to planning.
  if xs.len == 0:
    return "n=0"
  let s = xs.sorted
  proc at(q: float): float =
    s[min(s.high, int(q * float(s.len - 1) + 0.5))]

  "n=" & $s.len & " p50=" & formatFloat(at(0.5), ffDecimal, 2) & " p95=" &
    formatFloat(at(0.95), ffDecimal, 2) & " max=" & formatFloat(s[^1], ffDecimal, 2)

proc tripwire*(issue, what: string) =
  ## A limit of the library that a suite asserts (G479): the day a library
  ## bump lifts it, the check fails, and this says what to change.
  echo "TRIPWIRE (ISSUES.md ",
    issue, "): ", what,
    " The library changed: update this test, the limit in README.md, the comment",
    " at the method in blockchain_module.cddl and CONFORMANCE's row."
