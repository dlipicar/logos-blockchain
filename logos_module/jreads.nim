## v2's reads whose library answer is JSON, into the contract's types
## (logos-core-nim tier5-plans/stepN-5-plan.md §4.2, §4.9; DECISIONS G470).
##
## The shapes are the library's serde types at e0d79cc25: the core block and
## transaction its reads answer (`Block`, `SignedOps`: no header `id`, no
## transaction `hash`, ISSUES.md 214), block events, channel state, Blend's
## network info and the two subscriptions' payloads (the node API's form, with
## the id and the hashes). Each reader takes exactly the members its type has: a missing,
## extra or malformed member fails the whole value closed, and the caller
## answers `unmapped` (a value) or drops the event (a payload). Bytes are
## bytes; every `u64` is read from its literal up to 2^64-1 (ljson.nim).

{.push raises: [], gcsafe.}

import std/algorithm
import results
import ./generated/blockchain_module_types
import ./ljson

export results

const
  maxOpsPerTx* = 255 ## the library's `MAX_OPS_PER_TX`
  maxUncles* = 255
  maxTransactions* = 65535 ## `BlockTransactions` is u16-bounded
  maxNotes* = 255

type R[T] = Result[T, string]

# Members --------------------------------------------------------------------------

proc at(what, key: string): string =
  what & "." & key

proc member(n: JNode, key, what: string): R[JNode] =
  n.field(key, what)

proc u64At(n: JNode, key, what: string): R[uint64] =
  (?n.member(key, what)).u64(what.at(key))

proc u32At(n: JNode, key, what: string): R[uint32] =
  (?n.member(key, what)).u32(what.at(key))

proc u16At(n: JNode, key, what: string): R[uint16] =
  (?n.member(key, what)).u16(what.at(key))

proc u8At(n: JNode, key, what: string): R[uint8] =
  (?n.member(key, what)).u8(what.at(key))

proc hexAt(n: JNode, key, what: string, size: int): R[seq[byte]] =
  (?n.member(key, what)).hexBytes(what.at(key), size)

proc hex32At(n: JNode, key, what: string): R[seq[byte]] =
  n.hexAt(key, what, 32)

proc textAt(n: JNode, key, what: string): R[string] =
  (?n.member(key, what)).text(what.at(key))

proc listAt(n: JNode, key, what: string, bound: int): R[seq[JNode]] =
  let l = ?(?n.member(key, what)).list(what.at(key))
  if l.len > bound:
    return err(what.at(key) & " has " & $l.len & " items, past " & $bound)
  ok(l)

proc bytesAt(n: JNode, key, what: string, size = -1): R[seq[byte]] =
  (?n.member(key, what)).byteArray(what.at(key), size)

proc hex32List(n: JNode, key, what: string, bound: int): R[seq[seq[byte]]] =
  var l: seq[seq[byte]]
  for i, e in ?n.listAt(key, what, bound):
    l.add ?e.hex32(what.at(key) & "[" & $i & "]")
  ok(l)

proc serviceType(n: JNode, key, what: string): R[string] =
  ## The library's one service type, "BN": Blend.
  let s = ?n.textAt(key, what)
  if s != "BN":
    return err(what.at(key) & " is an unknown service type `" & s & "`")
  ok("blend")

proc locators(n: JNode, key, what: string): R[seq[string]] =
  var l: seq[string]
  for i, e in ?n.listAt(key, what, 8):
    let s = ?e.text(what.at(key) & "[" & $i & "]")
    if s.len == 0 or s.len > 512:
      return err(what.at(key) & "[" & $i & "] is " & $s.len & " bytes")
    l.add s
  if l.len == 0:
    return err(what.at(key) & " is empty")
  ok(l)

# Notes, proofs of the header ------------------------------------------------------

proc readNote(n: JNode, what: string): R[BlockchainNote] =
  ?n.only(["value", "pk"], what)
  let value = ?n.u64At("value", what)
  let public_key = ?n.hex32At("pk", what)
  ok(BlockchainNote(value: value, public_key: public_key))

proc notesAt(n: JNode, key, what: string): R[seq[BlockchainNote]] =
  var l: seq[BlockchainNote]
  for i, e in ?n.listAt(key, what, maxNotes):
    l.add ?e.readNote(what.at(key) & "[" & $i & "]")
  ok(l)

proc readLeaderProof(n: JNode, what: string): R[BlockchainLeaderProof] =
  ?n.only(["proof", "entropy_contribution", "leader_key", "voucher_cm"], what)
  let proof = ?n.hexAt("proof", what, 128)
  let entropy_contribution = ?n.hex32At("entropy_contribution", what)
  let leader_key = ?n.hex32At("leader_key", what)
  let voucher_cm = ?n.hex32At("voucher_cm", what)
  ok(
    BlockchainLeaderProof(
      proof: proof,
      entropy_contribution: entropy_contribution,
      leader_key: leader_key,
      voucher_cm: voucher_cm,
    )
  )

proc readHeader*(n: JNode, what: string): R[BlockchainHeader] =
  ## The core header (`Header`), which has no `id`.
  ?n.only(["slot", "parent_block", "body_root", "proof_of_leadership"], what)
  let parent = ?n.hex32At("parent_block", what)
  let slot = ?n.u64At("slot", what)
  let body_root = ?n.hex32At("body_root", what)
  let leader_proof = ?(?n.member("proof_of_leadership", what)).readLeaderProof(
    what.at("proof_of_leadership")
  )
  ok(
    BlockchainHeader(
      parent: parent, slot: slot, body_root: body_root, leader_proof: leader_proof
    )
  )

# Operations -----------------------------------------------------------------------

proc readGroth16Hex(n: JNode, what: string): R[BlockchainGroth16Proof] =
  ## A ZK signature: three hex strings.
  ?n.only(["pi_a", "pi_b", "pi_c"], what)
  let pi_a = ?n.hexAt("pi_a", what, 32)
  let pi_b = ?n.hexAt("pi_b", what, 64)
  let pi_c = ?n.hexAt("pi_c", what, 32)
  ok(BlockchainGroth16Proof(pi_a: pi_a, pi_b: pi_b, pi_c: pi_c))

proc readGroth16Ints(n: JNode, what: string): R[BlockchainGroth16Proof] =
  ## A proof of quota's proof: three arrays of integers.
  ?n.only(["pi_a", "pi_b", "pi_c"], what)
  let pi_a = ?n.bytesAt("pi_a", what, 32)
  let pi_b = ?n.bytesAt("pi_b", what, 64)
  let pi_c = ?n.bytesAt("pi_c", what, 32)
  ok(BlockchainGroth16Proof(pi_a: pi_a, pi_b: pi_b, pi_c: pi_c))

proc readActivity(n: JNode, what: string): R[BlockchainBlendActivityProof] =
  ## `ActivityMetadata`, externally tagged, with Blend its one variant.
  ?n.only(["Blend"], what)
  let w = what.at("Blend")
  let a = ?n.member("Blend", what)
  ?a.only(["epoch", "signing_key", "proof_of_quota", "proof_of_selection"], w)
  let q = ?a.member("proof_of_quota", w)
  let qw = w.at("proof_of_quota")
  ?q.only(["key_nullifier", "proof"], qw)
  let s = ?a.member("proof_of_selection", w)
  let sw = w.at("proof_of_selection")
  ?s.only(["selection_randomness"], sw)
  let epoch = ?a.u32At("epoch", w)
  let signing_key = ?a.hex32At("signing_key", w)
  let key_nullifier = ?q.hex32At("key_nullifier", qw)
  let quota_proof = ?(?q.member("proof", qw)).readGroth16Ints(qw.at("proof"))
  let selection_randomness = ?s.hex32At("selection_randomness", sw)
  ok(
    BlockchainBlendActivityProof(
      epoch: epoch,
      signing_key: signing_key,
      key_nullifier: key_nullifier,
      quota_proof: quota_proof,
      selection_randomness: selection_randomness,
    )
  )

proc readOp*(n: JNode, what: string): R[BlockchainOp] =
  ## `{opcode, payload}`: the opcode alone picks the payload's shape.
  ?n.only(["opcode", "payload"], what)
  let code = ?n.u8At("opcode", what)
  let p = ?n.member("payload", what)
  let w = what.at("payload")
  case code
  of 0x00:
    ?p.only(["inputs", "outputs"], w)
    let inputs = ?p.hex32List("inputs", w, maxNotes)
    let outputs = ?p.notesAt("outputs", w)
    ok(
      BlockchainOp(
        kind: BlockchainOpKind.blockchain_Transfer_op,
        arm_blockchain_Transfer_op:
          BlockchainTransferOp(inputs: inputs, outputs: outputs),
      )
    )
  of 0x10:
    ?p.only(
      [
        "channel", "parent", "keys", "posting_timeframe", "posting_timeout",
        "configuration_threshold", "transfer_threshold",
      ],
      w,
    )
    let channel_id = ?p.hex32At("channel", w)
    let parent = ?p.hex32At("parent", w)
    let keys = ?p.hex32List("keys", w, 65535)
    let posting_timeframe = ?p.u32At("posting_timeframe", w)
    let posting_timeout = ?p.u32At("posting_timeout", w)
    let configuration_threshold = ?p.u16At("configuration_threshold", w)
    let transfer_threshold = ?p.u16At("transfer_threshold", w)
    ok(
      BlockchainOp(
        kind: BlockchainOpKind.blockchain_Channel_config_op,
        arm_blockchain_Channel_config_op: BlockchainChannelConfigOp(
          channel_id: channel_id,
          parent: parent,
          keys: keys,
          posting_timeframe: posting_timeframe,
          posting_timeout: posting_timeout,
          configuration_threshold: configuration_threshold,
          transfer_threshold: transfer_threshold,
        ),
      )
    )
  of 0x11:
    ?p.only(["channel_id", "inscription", "parent", "signer"], w)
    let channel_id = ?p.hex32At("channel_id", w)
    let inscription = ?p.hexAt("inscription", w, -1)
    let parent = ?p.hex32At("parent", w)
    let signer = ?p.hex32At("signer", w)
    ok(
      BlockchainOp(
        kind: BlockchainOpKind.blockchain_Channel_inscribe_op,
        arm_blockchain_Channel_inscribe_op: BlockchainChannelInscribeOp(
          channel_id: channel_id,
          inscription: inscription,
          parent: parent,
          signer: signer,
        ),
      )
    )
  of 0x12:
    ?p.only(["channel_id", "inputs", "metadata"], w)
    let channel_id = ?p.hex32At("channel_id", w)
    let inputs = ?p.hex32List("inputs", w, maxNotes)
    let metadata = ?p.bytesAt("metadata", w)
    ok(
      BlockchainOp(
        kind: BlockchainOpKind.blockchain_Channel_deposit_op,
        arm_blockchain_Channel_deposit_op: BlockchainChannelDepositOp(
          channel_id: channel_id, inputs: inputs, metadata: metadata
        ),
      )
    )
  of 0x13:
    ?p.only(["channel_id", "inputs"], w)
    let channel_id = ?p.hex32At("channel_id", w)
    let inputs = ?p.hex32List("inputs", w, maxNotes)
    ok(
      BlockchainOp(
        kind: BlockchainOpKind.blockchain_Channel_withdraw_op,
        arm_blockchain_Channel_withdraw_op:
          BlockchainChannelWithdrawOp(channel_id: channel_id, inputs: inputs),
      )
    )
  of 0x14:
    ?p.only(["channel_id", "inputs", "outputs"], w)
    let channel_id = ?p.hex32At("channel_id", w)
    let inputs = ?p.hex32List("inputs", w, maxNotes)
    let outputs = ?p.notesAt("outputs", w)
    ok(
      BlockchainOp(
        kind: BlockchainOpKind.blockchain_Channel_transfer_op,
        arm_blockchain_Channel_transfer_op: BlockchainChannelTransferOp(
          channel_id: channel_id, inputs: inputs, outputs: outputs
        ),
      )
    )
  of 0x20:
    ?p.only(["service_type", "locators", "provider_id", "zk_id", "service_note_id"], w)
    let service_type = ?p.serviceType("service_type", w)
    let locators = ?p.locators("locators", w)
    let provider_id = ?p.hex32At("provider_id", w)
    let zk_id = ?p.hex32At("zk_id", w)
    let service_note_id = ?p.hex32At("service_note_id", w)
    ok(
      BlockchainOp(
        kind: BlockchainOpKind.blockchain_Sdp_declare_op,
        arm_blockchain_Sdp_declare_op: BlockchainSdpDeclareOp(
          service_type: service_type,
          locators: locators,
          provider_id: provider_id,
          zk_id: zk_id,
          service_note_id: service_note_id,
        ),
      )
    )
  of 0x21:
    ?p.only(["declaration_id", "nonce"], w)
    let declaration_id = ?p.hex32At("declaration_id", w)
    let nonce = ?p.u64At("nonce", w)
    ok(
      BlockchainOp(
        kind: BlockchainOpKind.blockchain_Sdp_withdraw_op,
        arm_blockchain_Sdp_withdraw_op:
          BlockchainSdpWithdrawOp(declaration_id: declaration_id, nonce: nonce),
      )
    )
  of 0x22:
    ?p.only(["declaration_id", "nonce", "metadata"], w)
    let declaration_id = ?p.hex32At("declaration_id", w)
    let nonce = ?p.u64At("nonce", w)
    let activity = ?(?p.member("metadata", w)).readActivity(w.at("metadata"))
    ok(
      BlockchainOp(
        kind: BlockchainOpKind.blockchain_Sdp_active_op,
        arm_blockchain_Sdp_active_op: BlockchainSdpActiveOp(
          declaration_id: declaration_id, nonce: nonce, activity: activity
        ),
      )
    )
  of 0x30:
    ?p.only(["rewards_root", "voucher_nullifier", "pk"], w)
    let rewards_root = ?p.hex32At("rewards_root", w)
    let voucher_nullifier = ?p.hex32At("voucher_nullifier", w)
    let public_key = ?p.hex32At("pk", w)
    ok(
      BlockchainOp(
        kind: BlockchainOpKind.blockchain_Leader_claim_op,
        arm_blockchain_Leader_claim_op: BlockchainLeaderClaimOp(
          rewards_root: rewards_root,
          voucher_nullifier: voucher_nullifier,
          public_key: public_key,
        ),
      )
    )
  of 0x40:
    ?p.only(["epoch_nonce", "block_hash", "public_key"], w)
    let epoch_nonce = ?p.hex32At("epoch_nonce", w)
    let block_hash = ?p.bytesAt("block_hash", w, 32)
    let public_key = ?p.hex32At("public_key", w)
    ok(
      BlockchainOp(
        kind: BlockchainOpKind.blockchain_Pow_claim_op,
        arm_blockchain_Pow_claim_op: BlockchainPowClaimOp(
          epoch_nonce: epoch_nonce, block_hash: block_hash, public_key: public_key
        ),
      )
    )
  else:
    err(what & " has an opcode the mapping does not know: " & $code)

proc keyIndex(s: string, what: string): R[uint16] =
  ## A `u16` map key: decimal digits, no leading zero.
  if s.len == 0 or s.len > 5 or (s.len > 1 and s[0] == '0'):
    return err(what & " has a key that is not a u16: `" & s & "`")
  var v = 0
  for c in s:
    if c notin {'0' .. '9'}:
      return err(what & " has a key that is not a u16: `" & s & "`")
    v = v * 10 + (ord(c) - ord('0'))
  if v > 65535:
    return err(what & " has a key past 65535: `" & s & "`")
  ok(uint16(v))

proc readProof*(n: JNode, what: string): R[BlockchainOpProof] =
  ## An `OpProof`: an object with one member, its variant's name.
  ?n.expect(jObj, what)
  if n.keys.len != 1:
    return err(what & " has " & $n.keys.len & " members, not one")
  let tag = n.keys[0]
  let v = n.vals[0]
  let w = what.at(tag)
  case tag
  of "Ed25519Sig":
    let signature = ?v.hexBytes(w, 64)
    ok(
      BlockchainOpProof(
        kind: BlockchainOpProofKind.blockchain_Ed25519_proof,
        arm_blockchain_Ed25519_proof: BlockchainEd25519Proof(signature: signature),
      )
    )
  of "ZkSig":
    let signature = ?v.readGroth16Hex(w)
    ok(
      BlockchainOpProof(
        kind: BlockchainOpProofKind.blockchain_Zk_proof,
        arm_blockchain_Zk_proof: BlockchainZkProof(signature: signature),
      )
    )
  of "ZkAndEd25519Sigs":
    ?v.only(["zk_sig", "ed25519_sig"], w)
    let zk_signature = ?(?v.member("zk_sig", w)).readGroth16Hex(w.at("zk_sig"))
    let ed25519_signature = ?v.hexAt("ed25519_sig", w, 64)
    ok(
      BlockchainOpProof(
        kind: BlockchainOpProofKind.blockchain_Zk_and_ed25519_proof,
        arm_blockchain_Zk_and_ed25519_proof: BlockchainZkAndEd25519Proof(
          zk_signature: zk_signature, ed25519_signature: ed25519_signature
        ),
      )
    )
  of "PoC":
    ?v.only(["proof"], w)
    let proof = ?v.hexAt("proof", w, 128)
    ok(
      BlockchainOpProof(
        kind: BlockchainOpProofKind.blockchain_Leader_claim_proof,
        arm_blockchain_Leader_claim_proof: BlockchainLeaderClaimProof(proof: proof),
      )
    )
  of "ChannelMultiSigProof":
    ?v.only(["signatures"], w)
    let s = ?v.member("signatures", w)
    let sw = w.at("signatures")
    ?s.expect(jObj, sw)
    var sigs: seq[BlockchainChannelSignature]
    for i, k in s.keys:
      let key_index2 = ?keyIndex(k, sw)
      let signature = ?s.vals[i].hexBytes(sw.at(k), 64)
      sigs.add BlockchainChannelSignature(key_index: key_index2, signature: signature)
    # The library's map is ordered by index; the contract says so too.
    sigs.sort(
      proc(a, b: BlockchainChannelSignature): int =
        cmp(a.key_index, b.key_index)
    )
    ok(
      BlockchainOpProof(
        kind: BlockchainOpProofKind.blockchain_Channel_multi_sig_proof,
        arm_blockchain_Channel_multi_sig_proof:
          BlockchainChannelMultiSigProof(signatures: sigs),
      )
    )
  of "None":
    if not v.isNull:
      return err(w & " is not null")
    ok(
      BlockchainOpProof(
        kind: BlockchainOpProofKind.blockchain_No_proof,
        arm_blockchain_No_proof: BlockchainNoProof(),
      )
    )
  else:
    err(what & " is a proof the mapping does not know: `" & tag & "`")

# Transactions and blocks ----------------------------------------------------------

proc readTransaction*(n: JNode, what: string): R[BlockchainTransactionData] =
  ## The core signed transaction (`SignedOps`): `mantle_tx`, which has no
  ## `hash`, and the proofs.
  ?n.only(["mantle_tx", "ops_proofs"], what)
  let m = ?n.member("mantle_tx", what)
  let mw = what.at("mantle_tx")
  ?m.only(["fork_digest", "ops"], mw)
  let ops = ?m.listAt("ops", mw, maxOpsPerTx)
  let proofs = ?n.listAt("ops_proofs", what, maxOpsPerTx)
  if ops.len != proofs.len:
    return err(what & " has " & $ops.len & " ops and " & $proofs.len & " proofs")
  var signed = newSeqOfCap[BlockchainSignedOp](ops.len)
  for i in 0 ..< ops.len:
    let op = ?ops[i].readOp(mw & ".ops[" & $i & "]")
    let proof = ?proofs[i].readProof(what & ".ops_proofs[" & $i & "]")
    signed.add BlockchainSignedOp(op: op, proof: proof)
  let fork_digest = ?m.hex32At("fork_digest", mw)
  ok(BlockchainTransactionData(fork_digest: fork_digest, ops: signed))

proc readFunded*(n: JNode, what: string): R[BlockchainWalletFundTxResponseAROkMap] =
  ## `WalletFundResponseBody` (N-5.2): the tip it was funded at, the funded
  ## `Ops` (the caller's operations, then the fee transfer), and the fee
  ## transfer's proof, null when no transfer was needed.
  ?n.only(["tip", "funded_tx", "transfer_proof"], what)
  let tip = ?n.hex32At("tip", what)
  let m = ?n.member("funded_tx", what)
  let mw = what.at("funded_tx")
  ?m.only(["fork_digest", "ops"], mw)
  let fork_digest = ?m.hex32At("fork_digest", mw)
  var ops: seq[BlockchainOp]
  for i, o in ?m.listAt("ops", mw, maxOpsPerTx):
    ops.add ?o.readOp(mw & ".ops[" & $i & "]")
  let p = ?n.member("transfer_proof", what)
  var proof = Opt.none(BlockchainOpProof)
  if not p.isNull:
    proof = Opt.some(?p.readProof(what.at("transfer_proof")))
  ok(
    BlockchainWalletFundTxResponseAROkMap(
      tip: tip, fork_digest: fork_digest, ops: ops, transfer_proof: proof
    )
  )

proc readUncle(n: JNode, what: string): R[BlockchainUncle] =
  ?n.only(["header", "signature"], what)
  let header = ?(?n.member("header", what)).readHeader(what.at("header"))
  let signature = ?n.hexAt("signature", what, 64)
  ok(BlockchainUncle(header: header, signature: signature))

proc readBlock*(n: JNode, what: string): R[BlockchainBlockData] =
  ## The core block (`Block`): header, signature, uncles, transactions.
  ?n.only(["header", "signature", "uncle_headers", "transactions"], what)
  let signature = ?n.hexAt("signature", what, 64)
  var uncles: seq[BlockchainUncle]
  for i, u in ?n.listAt("uncle_headers", what, maxUncles):
    uncles.add ?u.readUncle(what & ".uncle_headers[" & $i & "]")
  let txs = ?n.listAt("transactions", what, maxTransactions)
  var t = newSeqOfCap[BlockchainTransactionData](txs.len)
  for i, x in txs:
    t.add ?x.readTransaction(what & ".transactions[" & $i & "]")
  let header2 = ?(?n.member("header", what)).readHeader(what.at("header"))
  ok(
    BlockchainBlockData(
      header: header2, signature: signature, uncles: uncles, transactions: t
    )
  )

proc blockSlot*(n: JNode): R[uint64] =
  ## A block's slot alone, for the `unmapped` entry of a block the rest of
  ## whose shape the mapping cannot read.
  let h = ?n.member("header", "block")
  h.u64At("slot", "block.header")

# Block events ---------------------------------------------------------------------

proc readUtxo(n: JNode, what: string): R[BlockchainUtxo] =
  ?n.only(["op_id", "output_index", "note"], what)
  let op_id = ?n.bytesAt("op_id", what, 32)
  let output_index = ?n.u64At("output_index", what)
  let note = ?(?n.member("note", what)).readNote(what.at("note"))
  ok(BlockchainUtxo(op_id: op_id, output_index: output_index, note: note))

proc readHeaderEvent(n: JNode, what: string): R[BlockchainBlockEventItem] =
  ?n.expect(jObj, what)
  if n.keys.len != 1:
    return err(what & " has " & $n.keys.len & " members, not one")
  let v = n.vals[0]
  let w = what.at(n.keys[0])
  case n.keys[0]
  of "SdpNoteUnlocked":
    ?v.only(["note_id", "service_type", "declaration_id"], w)
    let note_id = ?v.hex32At("note_id", w)
    let service_type = ?v.serviceType("service_type", w)
    let declaration_id = ?v.hex32At("declaration_id", w)
    ok(
      BlockchainBlockEventItem(
        kind: BlockchainBlockEventItemKind.blockchain_Sdp_note_unlocked,
        arm_blockchain_Sdp_note_unlocked: BlockchainSdpNoteUnlocked(
          note_id: note_id, service_type: service_type, declaration_id: declaration_id
        ),
      )
    )
  of "SdpRewardDistributed":
    ?v.only(["service_type", "utxo"], w)
    let service_type = ?v.serviceType("service_type", w)
    let utxo = ?(?v.member("utxo", w)).readUtxo(w.at("utxo"))
    ok(
      BlockchainBlockEventItem(
        kind: BlockchainBlockEventItemKind.blockchain_Sdp_reward_distributed,
        arm_blockchain_Sdp_reward_distributed:
          BlockchainSdpRewardDistributed(service_type: service_type, utxo: utxo),
      )
    )
  else:
    err(what & " is a header event the mapping does not know: `" & n.keys[0] & "`")

proc readTxEvent(n: JNode, what: string): R[BlockchainBlockEventItem] =
  ?n.only(["tx_hash", "op_id", "payload"], what)
  let txHash = ?n.hex32At("tx_hash", what)
  let opId = ?n.bytesAt("op_id", what, 32)
  let p = ?n.member("payload", what)
  let pw = what.at("payload")
  ?p.expect(jObj, pw)
  if p.keys.len != 1:
    return err(pw & " has " & $p.keys.len & " members, not one")
  let v = p.vals[0]
  let w = pw.at(p.keys[0])
  case p.keys[0]
  of "Deposit":
    ?v.only(["channel_id", "amount", "metadata", "notes"], w)
    var notes: seq[BlockchainDepositNote]
    for i, e in ?v.listAt("notes", w, maxNotes):
      let ew = w & ".notes[" & $i & "]"
      ?e.only(["note_id", "value", "pk"], ew)
      let note_id = ?e.hex32At("note_id", ew)
      let value = ?e.u64At("value", ew)
      let public_key = ?e.hex32At("pk", ew)
      notes.add BlockchainDepositNote(
        note_id: note_id, value: value, public_key: public_key
      )
    let channel_id = ?v.hex32At("channel_id", w)
    let amount = ?v.u64At("amount", w)
    let metadata = ?v.bytesAt("metadata", w)
    ok(
      BlockchainBlockEventItem(
        kind: BlockchainBlockEventItemKind.blockchain_Deposit,
        arm_blockchain_Deposit: BlockchainDeposit(
          tx_hash: txHash,
          op_id: opId,
          channel_id: channel_id,
          amount: amount,
          metadata: metadata,
          notes: notes,
        ),
      )
    )
  of "LeaderRewardClaimed":
    ?v.only(["voucher_nullifier", "utxo"], w)
    let voucher_nullifier = ?v.hex32At("voucher_nullifier", w)
    let utxo = ?(?v.member("utxo", w)).readUtxo(w.at("utxo"))
    ok(
      BlockchainBlockEventItem(
        kind: BlockchainBlockEventItemKind.blockchain_Leader_reward_claimed,
        arm_blockchain_Leader_reward_claimed: BlockchainLeaderRewardClaimed(
          tx_hash: txHash, op_id: opId, voucher_nullifier: voucher_nullifier, utxo: utxo
        ),
      )
    )
  of "PoWRewardClaimed":
    ?v.only(["pow_nullifier", "utxo"], w)
    let pow_nullifier = ?v.hex32At("pow_nullifier", w)
    let utxo = ?(?v.member("utxo", w)).readUtxo(w.at("utxo"))
    ok(
      BlockchainBlockEventItem(
        kind: BlockchainBlockEventItemKind.blockchain_Pow_reward_claimed,
        arm_blockchain_Pow_reward_claimed: BlockchainPowRewardClaimed(
          tx_hash: txHash, op_id: opId, pow_nullifier: pow_nullifier, utxo: utxo
        ),
      )
    )
  else:
    err(pw & " is a transaction event the mapping does not know: `" & p.keys[0] & "`")

proc readBlockEvents*(n: JNode, maxItems: int): R[seq[BlockchainBlockEventItem]] =
  ## `Events`: a list of `{"Header": …}` and `{"Tx": …}`.
  let l = ?n.list("events")
  if l.len > maxItems:
    return err("events has " & $l.len & " items, past " & $maxItems)
  var r = newSeqOfCap[BlockchainBlockEventItem](l.len)
  for i, e in l:
    let w = "events[" & $i & "]"
    ?e.expect(jObj, w)
    if e.keys.len != 1:
      return err(w & " has " & $e.keys.len & " members, not one")
    case e.keys[0]
    of "Header":
      r.add ?e.vals[0].readHeaderEvent(w & ".Header")
    of "Tx":
      r.add ?e.vals[0].readTxEvent(w & ".Tx")
    else:
      return err(w & " is an event the mapping does not know: `" & e.keys[0] & "`")
  ok(r)

# Channels -------------------------------------------------------------------------

proc readChannelState*(n: JNode): R[BlockchainChannelStateResponseAROkMap] =
  const w = "channel state"
  ?n.only(
    [
      "accredited_keys", "configuration_threshold", "tip_message", "config_tip_hash",
      "tip_slot", "tip_sequencer", "tip_sequencer_starting_slot", "posting_timeframe",
      "posting_timeout", "transfer_threshold",
    ],
    w,
  )
  let keys = ?n.hex32List("accredited_keys", w, 65535)
  if keys.len == 0:
    return err(w & ".accredited_keys is empty")
  let configuration_threshold = ?n.u16At("configuration_threshold", w)
  let tip_message = ?n.hex32At("tip_message", w)
  let config_tip_hash = ?n.hex32At("config_tip_hash", w)
  let tip_slot = ?n.u64At("tip_slot", w)
  let tip_sequencer = ?n.u16At("tip_sequencer", w)
  let tip_sequencer_starting_slot = ?n.u64At("tip_sequencer_starting_slot", w)
  let posting_timeframe = ?n.u32At("posting_timeframe", w)
  let posting_timeout = ?n.u32At("posting_timeout", w)
  let transfer_threshold = ?n.u16At("transfer_threshold", w)
  ok(
    BlockchainChannelStateResponseAROkMap(
      accredited_keys: keys,
      configuration_threshold: configuration_threshold,
      tip_message: tip_message,
      config_tip_hash: config_tip_hash,
      tip_slot: tip_slot,
      tip_sequencer: tip_sequencer,
      tip_sequencer_starting_slot: tip_sequencer_starting_slot,
      posting_timeframe: posting_timeframe,
      posting_timeout: posting_timeout,
      transfer_threshold: transfer_threshold,
    )
  )

# Blend ----------------------------------------------------------------------------

proc peerId(n: JNode, what: string): R[string] =
  let s = ?n.text(what)
  if s.len == 0 or s.len > 128:
    return err(what & " is " & $s.len & " bytes")
  ok(s)

proc readBlendInfo*(
    n: JNode, maxItems: int
): R[Opt[BlockchainBlendInfoResponseAROkMap]] =
  ## `Option<NetworkInfo>`: none when the library's Blend core did not answer.
  const w = "blend info"
  if n.isNull:
    return ok(Opt.none(BlockchainBlendInfoResponseAROkMap))
  ?n.only(["node_id", "core_info"], w)
  let node_id = ?(?n.member("node_id", w)).peerId(w.at("node_id"))
  var r = BlockchainBlendInfoResponseAROkMap(node_id: node_id)
  let c = ?n.member("core_info", w)
  if not c.isNull:
    let cw = w.at("core_info")
    ?c.only(["current_epoch_peers", "old_epoch_peers"], cw)
    var core: BlockchainBlendCoreInfo
    for i, p in ?c.listAt("current_epoch_peers", cw, maxItems):
      let pw = cw & ".current_epoch_peers[" & $i & "]"
      let t = ?p.list(pw)
      if t.len != 2:
        return err(pw & " is not a [peer, healthy] pair")
      let peer_id = ?t[0].peerId(pw & "[0]")
      let healthy = ?t[1].boolean(pw & "[1]")
      core.current_epoch_peers.add BlockchainBlendPeer(
        peer_id: peer_id, healthy: healthy
      )
    # The library's order is a map's: not stable. The contract's is the peer's.
    core.current_epoch_peers.sort(
      proc(a, b: BlockchainBlendPeer): int =
        cmp(a.peer_id, b.peer_id)
    )
    let o = ?c.member("old_epoch_peers", cw)
    if not o.isNull:
      var old: seq[string]
      for i, p in ?c.listAt("old_epoch_peers", cw, maxItems):
        old.add ?p.peerId(cw & ".old_epoch_peers[" & $i & "]")
      core.old_epoch_peers = Opt.some(old)
    r.core = Opt.some(core)
  ok(Opt.some(r))

# Subscriptions --------------------------------------------------------------------

type ProcessedBlock* = object
  ## One processed-block payload, as each event needs it. They fail apart:
  ## v1's event reads what it always read, and a block whose transaction hashes
  ## the mapping cannot read drops only `new_block_event`.
  progress*: R[BlockchainChainProgressEvent]
  newBlock*: R[BlockchainNewBlockEvent]

proc readProcessedBlock*(text: string): R[ProcessedBlock] =
  ## `ApiProcessedBlockEvent`: the block and the chain state after it. Only the
  ## members the two events carry are read, each strictly: the header's id,
  ## parent and slot, the transactions (their count, and their hashes), and
  ## the chain state. v1's event took any other member as it came; so do both.
  let root = ?parseStrict(text)
  const w = "processed block"
  let blk = ?root.member("block", w)
  let bw = w.at("block")
  let h = ?blk.member("header", bw)
  let hw = bw.at("header")
  let txs = ?blk.listAt("transactions", bw, maxTransactions)
  let id = ?h.hex32At("id", hw)
  let parent = ?h.hex32At("parent_block", hw)
  let slot = ?h.u64At("slot", hw)
  # Each event is read on its own, so one failing leaves the other.
  proc progress(): R[BlockchainChainProgressEvent] =
    let tip = ?root.hex32At("tip", w)
    let tip_slot = ?root.u64At("tip_slot", w)
    let lib = ?root.hex32At("lib", w)
    let lib_slot = ?root.u64At("lib_slot", w)
    ok(
      BlockchainChainProgressEvent(
        header_id: id,
        parent_id: parent,
        slot: slot,
        transactions: uint32(txs.len),
        tip: tip,
        tip_slot: tip_slot,
        lib: lib,
        lib_slot: lib_slot,
      )
    )

  proc newBlock(): R[BlockchainNewBlockEvent] =
    var hashes = newSeqOfCap[seq[byte]](txs.len)
    for i, t in txs:
      let tw = bw & ".transactions[" & $i & "]"
      let tx = ?t.member("mantle_tx", tw)
      let hash = ?tx.hex32At("hash", tw.at("mantle_tx"))
      hashes.add hash
    ok(
      BlockchainNewBlockEvent(
        header_id: id, parent_id: parent, slot: slot, transactions: hashes
      )
    )

  ok(ProcessedBlock(progress: progress(), newBlock: newBlock()))

proc readLibBlock*(text: string): R[BlockchainLibEvent] =
  ## `BlockInfo`: `{height, header_id}`.
  let root = ?parseStrict(text)
  const w = "LIB block"
  ?root.only(["height", "header_id"], w)
  let header_id2 = ?root.hex32At("header_id", w)
  let height2 = ?root.u64At("height", w)
  ok(BlockchainLibEvent(header_id: header_id2, height: height2))

{.pop.}
