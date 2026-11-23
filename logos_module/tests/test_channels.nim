## T19 (stepN-5-plan.md §7, §4.2, §4.5): a channel made through the caller's
## own transaction, and the deposits into it. `wallet_fund_tx` funds a
## channel configuration (a new channel: parent zero, so no signature; the
## key is RFC 8032's first test vector, fixtures/channel-key.hex), the
## caller assembles the proofs in op order (an empty multi-signature for the
## configuration, the wallet's transfer proof for the fee) and
## `submit_signed_transaction` sends it. Then the tripwire for the guard on
## `channel_deposit` by amount (G479 (b′), ISSUES.md 218): with the guard off,
## the library's entry answers `submitted` and no block holds the
## transaction, while a deposit with notes lands in the same blocks. Then a
## deposit of a named note raced against a transfer of the same note, in
## both orders: at most one of each pair lands, and the suite records which.

import std/[os, sequtils, strutils]
import unittest2
import ../generated/blockchain_module_types
import support/[lbtest, spending]

let module = loadModule(buildModule())
armReportStub()

type K = BlockchainSpendStatusResponseKind

const maxFee = 10_000_000'u64 ## [IMPL] far above a devnet fee

proc channelKey(): seq[byte] =
  for raw in readFile(flatDeployment.parentDir / "channel-key.hex").splitLines:
    let l = raw.strip
    if l.len == 64 and not l.startsWith("#"):
      for i in 0 ..< 32:
        result.add byte(parseHexInt(l[2 * i .. 2 * i + 1]))
  doAssert result.len == 32

proc channelState(inst: Instance, id: seq[byte]): BlockchainChannelStateResponse =
  inst.typed(
    "channel_state",
    BlockchainChannelStateRequest(channel_id: id),
    BlockchainChannelStateResponse,
  )

proc withNotes(
    inst: Instance, rid, channel: seq[byte], notes: seq[seq[byte]], payer: seq[byte]
): BlockchainChannelDepositWithNotesResponse =
  inst.typed(
    "channel_deposit_with_notes",
    BlockchainChannelDepositWithNotesRequest(
      request_id: rid,
      channel_id: channel,
      input_note_ids: notes,
      metadata: @[7'u8],
      change_public_key: payer,
      funding_public_keys: @[payer],
      max_tx_fee: maxFee,
    ),
    BlockchainChannelDepositWithNotesResponse,
  )

proc landed(inst: Instance, ids: openArray[seq[byte]]): seq[K] =
  for id in ids:
    result.add inst.statusKind(id)

suite "T19 channels":
  test "a channel by the caller's transaction, deposits into it, and a note raced":
    let dir = module.devnetStateDir("channels")
    writeFile(dir / "lcn-test-hooks", "channel_deposit_stock=1\n")
    var inst = module.start(dir, shortConfig()).expect("a start")
    check inst.waitOnline()
    let w = inst.wallet()
    check w.empty.len >= 2
    if w.empty.len < 2:
      discard inst.stop()
      return

    # The configuration, funded by the wallet and signed by the caller.
    let channel = rid() & rid()
    let config = BlockchainOp(
      kind: BlockchainOpKind.blockchain_Channel_config_op,
      arm_blockchain_Channel_config_op: BlockchainChannelConfigOp(
        channel_id: channel,
        parent: newSeq[byte](32),
        keys: @[channelKey()],
        posting_timeframe: 100,
        posting_timeout: 100,
        configuration_threshold: 1,
        transfer_threshold: 1,
      ),
    )
    check inst.epochRoom() # no priority_fee_percent: no reserve either
    let f = inst.typed(
      "wallet_fund_tx",
      BlockchainWalletFundTxRequest(
        ops: @[config],
        change_public_key: w.stake,
        funding_public_keys: @[w.stake],
        max_tx_fee: maxFee,
      ),
      BlockchainWalletFundTxResponse,
    )
    check f.kind == BlockchainWalletFundTxResponseKind.Ok
    if f.kind != BlockchainWalletFundTxResponseKind.Ok:
      echo "wallet_fund_tx: ", f.unavailableCode, " ", f.arm_Unavailable.reason
      discard inst.stop()
      return
    let funded = f.arm_Ok
    check funded.ops.len == 2 # the configuration, then the wallet's transfer
    check funded.ops[0].kind == BlockchainOpKind.blockchain_Channel_config_op
    check funded.transfer_proof.isSome
    var signed: seq[BlockchainSignedOp]
    for op in funded.ops:
      case op.kind
      of BlockchainOpKind.blockchain_Channel_config_op:
        signed.add BlockchainSignedOp(
          op: op,
          proof: BlockchainOpProof(
            kind: BlockchainOpProofKind.blockchain_Channel_multi_sig_proof,
            arm_blockchain_Channel_multi_sig_proof: BlockchainChannelMultiSigProof(),
          ),
        )
      else:
        signed.add BlockchainSignedOp(op: op, proof: funded.transfer_proof.get)
    let s = inst.typed(
      "submit_signed_transaction",
      BlockchainSubmitSignedTransactionRequest(
        transaction:
          BlockchainTransactionData(fork_digest: funded.fork_digest, ops: signed)
      ),
      BlockchainSubmitSignedTransactionResponse,
    )
    check s.kind == BlockchainSubmitSignedTransactionResponseKind.Submitted
    if s.kind != BlockchainSubmitSignedTransactionResponseKind.Submitted:
      echo "submit_signed_transaction: ",
        s.unavailableCode, " ", s.arm_Unavailable.reason
      discard inst.stop()
      return
    check waitFor(
      "the channel",
      120.0,
      proc(): bool =
        inst.channelState(channel).kind == BlockchainChannelStateResponseKind.Ok,
    )
    let cs = inst.channelState(channel)
    if cs.kind == BlockchainChannelStateResponseKind.Ok:
      check cs.arm_Ok.accredited_keys == @[channelKey()]
      check cs.arm_Ok.configuration_threshold == 1

    # The tripwire for the guard on `channel_deposit` (G479 (b′), ISSUES.md
    # 218), with the guard off (`channel_deposit_stock`): the library's entry
    # answers `submitted`, and five blocks later no block holds the
    # transaction. The control, a deposit with notes in the same blocks,
    # lands, so a chain that includes nothing fails here. Both are sent with
    # room in the epoch (`epochRoom`): the library funds the control at the
    # tip's storage price with no reserve, and sent near the change, the
    # next epoch's first block removed it with the stock one (framework.lan,
    # orc-release; ISSUES.md 220). No note is shared: the stock deposit from
    # the stake, the control's input LeaderFunding's note (this suite claims
    # nothing) and its fee from SdpFunding.
    let leaderNotes = inst.notesOf(w.leader)
    check leaderNotes.len >= 1
    check inst.epochRoom()
    let h0 = inst.height
    let d1 = rid()
    let d = inst.typed(
      "channel_deposit",
      BlockchainChannelDepositRequest(
        request_id: d1,
        channel_id: channel,
        funding_public_key: w.stake,
        amount: 5,
        metadata: @[1'u8, 2, 3],
      ),
      BlockchainChannelDepositResponse,
    )
    let dc = rid()
    let c = inst.withNotes(dc, channel, @[leaderNotes[0].id], w.sdp)
    check c.kind == BlockchainChannelDepositWithNotesResponseKind.Submitted
    check waitFor(
      "five blocks",
      120.0,
      proc(): bool =
        inst.height >= h0 + 5,
    )
    check inst.statusKind(dc) == K.Included # the control
    let k1 = inst.statusKind(d1)
    let fixed =
      "Remove the guard in channel_deposit (blockchain_impl.nim) and its hook."
    if d.kind != BlockchainChannelDepositResponseKind.Submitted:
      tripwire(
        "218",
        "the stock channel_deposit answered " & $d.kind & " " & d.unavailableCode &
          ", not submitted. " & fixed,
      )
    elif k1 != K.Submitted:
      tripwire(
        "218",
        "the stock channel_deposit's transaction is " & $k1 & ", not in no block. " &
          fixed,
      )
    check d.kind == BlockchainChannelDepositResponseKind.Submitted
    check k1 == K.Submitted
    # Planning's probe: does the node's `transaction` read still find an
    # evicted transaction? (A not-found would let a caller see the drop.)
    proc txKind(h: seq[byte]): BlockchainTransactionResponseKind =
      inst.typed(
        "transaction",
        BlockchainTransactionRequest(hash: h),
        BlockchainTransactionResponse,
      ).kind

    if d.kind == BlockchainChannelDepositResponseKind.Submitted:
      echo "the evicted deposit's transaction read, five blocks on: ",
        txKind(d.arm_Submitted.tx_hash)

    # One note each for two keys, then each note raced.
    let a = w.empty[0]
    let b = w.empty[1]
    let fa = rid()
    let fb = rid()
    check inst.epochRoom()
    check inst.transfer(fa, w.stake, a, 1_000_000).kind ==
      BlockchainTransferFundsResponseKind.Submitted
    check inst.waitIncluded(fa, 120.0)
    check inst.epochRoom()
    check inst.transfer(fb, w.stake, b, 1_000_000).kind ==
      BlockchainTransferFundsResponseKind.Submitted
    check inst.waitIncluded(fb, 120.0)
    let na = inst.notesOf(a)
    let nb = inst.notesOf(b)
    check na.len == 1 and nb.len == 1
    if na.len != 1 or nb.len != 1:
      discard inst.stop()
      return

    # The deposit first, then a transfer of the same note. All four with
    # room in the epoch: the winner of each pair must land.
    check inst.epochRoom()
    let da = rid()
    let ta = rid()
    let rda = inst.withNotes(da, channel, @[na[0].id], w.stake)
    let rta = inst.transfer(ta, a, w.stake, 1_000)
    echo "deposit first: deposit ",
      rda.kind, " ", rda.unavailableCode, "; transfer ", rta.kind, " ",
      rta.unavailableCode
    # The transfer first, then a deposit of the same note.
    let tb = rid()
    let db = rid()
    let rtb = inst.transfer(tb, b, w.stake, 1_000)
    # Its fee from `SdpFunding`: the stake's note is held by the first
    # pair's deposit until that lands.
    let rdb = inst.withNotes(db, channel, @[nb[0].id], w.sdp)
    echo "transfer first: transfer ",
      rtb.kind, " ", rtb.unavailableCode, "; deposit ", rdb.kind, " ",
      rdb.unavailableCode
    check rda.kind == BlockchainChannelDepositWithNotesResponseKind.Submitted
    check rtb.kind == BlockchainTransferFundsResponseKind.Submitted
    check waitFor(
      "one of each pair",
      120.0,
      proc(): bool =
        K.Included in inst.landed([da, ta]) and K.Included in inst.landed([tb, db]),
    )
    sleep(20_000) # some blocks more: the loser never lands
    let pa = inst.landed([da, ta])
    let pb = inst.landed([tb, db])
    echo "landed, deposit first: deposit ", pa[0], ", transfer ", pa[1]
    echo "landed, transfer first: transfer ", pb[0], ", deposit ", pb[1]
    check pa.count(K.Included) == 1
    check pb.count(K.Included) == 1
    if d.kind == BlockchainChannelDepositResponseKind.Submitted:
      echo "the evicted deposit's transaction read, at the end: ",
        txKind(d.arm_Submitted.tx_hash)
    discard inst.stop()
