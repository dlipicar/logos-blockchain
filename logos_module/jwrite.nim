## The contract's typed operations, proofs and transactions, as the JSON the
## library's parser reads (logos-core-nim tier5-plans/stepN-5-plan.md §4.2;
## N-5.2): `wallet_fund_tx`'s request and `submit_signed_transaction`'s
## transaction. The inverse of `jreads.nim`, member for member, so a value
## read from the library and written back is the library's own text up to
## member order and spacing; `test_units` checks the round trip for every
## operation and proof kind.
##
## Bytes go as the library's serde writes them: hex (lowercase) for hashes,
## keys, ids and signatures; arrays of integers for a deposit's metadata, a
## PoW claim's block hash and a proof of quota.

{.push raises: [], gcsafe.}

import std/strutils
import ./generated/blockchain_module_types
import ./ljson

func jstr(s: string): string =
  result = "\""
  for c in s:
    case c
    of '"':
      result.add "\\\""
    of '\\':
      result.add "\\\\"
    of '\x00' .. '\x1F', '\x7F':
      result.add "\\u" & toHex(ord(c), 4).toLowerAscii
    else:
      result.add c
  result.add '"'

func jhex(b: openArray[byte]): string =
  result = "\""
  for x in b:
    result.add toHex(x).toLowerAscii
  result.add '"'

func jints(b: openArray[byte]): string =
  result = "["
  for i, x in b:
    if i > 0:
      result.add ','
    result.add $x
  result.add ']'

func jlist(items: openArray[string]): string =
  "[" & items.join(",") & "]"

func jobj(members: openArray[(string, string)]): string =
  var parts: seq[string]
  for (k, v) in members:
    parts.add jstr(k) & ":" & v
  "{" & parts.join(",") & "}"

func hexList(l: openArray[seq[byte]]): string =
  var parts: seq[string]
  for b in l:
    parts.add jhex(b)
  jlist(parts)

func notes(l: openArray[BlockchainNote]): string =
  var parts: seq[string]
  for n in l:
    parts.add jobj({"value": renderU64(n.value), "pk": jhex(n.public_key)})
  jlist(parts)

func groth16Hex(p: BlockchainGroth16Proof): string =
  jobj({"pi_a": jhex(p.pi_a), "pi_b": jhex(p.pi_b), "pi_c": jhex(p.pi_c)})

func groth16Ints(p: BlockchainGroth16Proof): string =
  jobj({"pi_a": jints(p.pi_a), "pi_b": jints(p.pi_b), "pi_c": jints(p.pi_c)})

func wire(code: int, payload: string): string =
  jobj({"opcode": $code, "payload": payload})

func renderOp*(op: BlockchainOp): string =
  ## `{opcode, payload}`, as `OpDe` reads it.
  case op.kind
  of BlockchainOpKind.blockchain_Transfer_op:
    let o = op.arm_blockchain_Transfer_op
    wire(0x00, jobj({"inputs": hexList(o.inputs), "outputs": notes(o.outputs)}))
  of BlockchainOpKind.blockchain_Channel_config_op:
    let o = op.arm_blockchain_Channel_config_op
    wire(
      0x10,
      jobj(
        {
          "channel": jhex(o.channel_id),
          "parent": jhex(o.parent),
          "keys": hexList(o.keys),
          "posting_timeframe": $o.posting_timeframe,
          "posting_timeout": $o.posting_timeout,
          "configuration_threshold": $o.configuration_threshold,
          "transfer_threshold": $o.transfer_threshold,
        }
      ),
    )
  of BlockchainOpKind.blockchain_Channel_inscribe_op:
    let o = op.arm_blockchain_Channel_inscribe_op
    wire(
      0x11,
      jobj(
        {
          "channel_id": jhex(o.channel_id),
          "inscription": jhex(o.inscription),
          "parent": jhex(o.parent),
          "signer": jhex(o.signer),
        }
      ),
    )
  of BlockchainOpKind.blockchain_Channel_deposit_op:
    let o = op.arm_blockchain_Channel_deposit_op
    wire(
      0x12,
      jobj(
        {
          "channel_id": jhex(o.channel_id),
          "inputs": hexList(o.inputs),
          "metadata": jints(o.metadata),
        }
      ),
    )
  of BlockchainOpKind.blockchain_Channel_withdraw_op:
    let o = op.arm_blockchain_Channel_withdraw_op
    wire(0x13, jobj({"channel_id": jhex(o.channel_id), "inputs": hexList(o.inputs)}))
  of BlockchainOpKind.blockchain_Channel_transfer_op:
    let o = op.arm_blockchain_Channel_transfer_op
    wire(
      0x14,
      jobj(
        {
          "channel_id": jhex(o.channel_id),
          "inputs": hexList(o.inputs),
          "outputs": notes(o.outputs),
        }
      ),
    )
  of BlockchainOpKind.blockchain_Sdp_declare_op:
    let o = op.arm_blockchain_Sdp_declare_op
    var locs: seq[string]
    for l in o.locators:
      locs.add jstr(l)
    wire(
      0x20,
      jobj(
        {
          # The contract's one service type, "blend", is the library's "BN".
          "service_type": jstr("BN"),
          "locators": jlist(locs),
          "provider_id": jhex(o.provider_id),
          "zk_id": jhex(o.zk_id),
          "service_note_id": jhex(o.service_note_id),
        }
      ),
    )
  of BlockchainOpKind.blockchain_Sdp_withdraw_op:
    let o = op.arm_blockchain_Sdp_withdraw_op
    wire(
      0x21,
      jobj({"declaration_id": jhex(o.declaration_id), "nonce": renderU64(o.nonce)}),
    )
  of BlockchainOpKind.blockchain_Sdp_active_op:
    let o = op.arm_blockchain_Sdp_active_op
    let a = o.activity
    let blend = jobj(
      {
        "epoch": $a.epoch,
        "signing_key": jhex(a.signing_key),
        "proof_of_quota": jobj(
          {"key_nullifier": jhex(a.key_nullifier), "proof": groth16Ints(a.quota_proof)}
        ),
        "proof_of_selection":
          jobj({"selection_randomness": jhex(a.selection_randomness)}),
      }
    )
    wire(
      0x22,
      jobj(
        {
          "declaration_id": jhex(o.declaration_id),
          "nonce": renderU64(o.nonce),
          "metadata": jobj({"Blend": blend}),
        }
      ),
    )
  of BlockchainOpKind.blockchain_Leader_claim_op:
    let o = op.arm_blockchain_Leader_claim_op
    wire(
      0x30,
      jobj(
        {
          "rewards_root": jhex(o.rewards_root),
          "voucher_nullifier": jhex(o.voucher_nullifier),
          "pk": jhex(o.public_key),
        }
      ),
    )
  of BlockchainOpKind.blockchain_Pow_claim_op:
    let o = op.arm_blockchain_Pow_claim_op
    wire(
      0x40,
      jobj(
        {
          "epoch_nonce": jhex(o.epoch_nonce),
          "block_hash": jints(o.block_hash),
          "public_key": jhex(o.public_key),
        }
      ),
    )

func renderProof*(p: BlockchainOpProof): string =
  ## An `OpProof`: one member, its variant's name.
  case p.kind
  of BlockchainOpProofKind.blockchain_Ed25519_proof:
    jobj({"Ed25519Sig": jhex(p.arm_blockchain_Ed25519_proof.signature)})
  of BlockchainOpProofKind.blockchain_Zk_proof:
    jobj({"ZkSig": groth16Hex(p.arm_blockchain_Zk_proof.signature)})
  of BlockchainOpProofKind.blockchain_Zk_and_ed25519_proof:
    let z = p.arm_blockchain_Zk_and_ed25519_proof
    jobj(
      {
        "ZkAndEd25519Sigs": jobj(
          {
            "zk_sig": groth16Hex(z.zk_signature),
            "ed25519_sig": jhex(z.ed25519_signature),
          }
        )
      }
    )
  of BlockchainOpProofKind.blockchain_Leader_claim_proof:
    jobj({"PoC": jobj({"proof": jhex(p.arm_blockchain_Leader_claim_proof.proof)})})
  of BlockchainOpProofKind.blockchain_Channel_multi_sig_proof:
    var sigs: seq[(string, string)]
    for s in p.arm_blockchain_Channel_multi_sig_proof.signatures:
      sigs.add ($s.key_index, jhex(s.signature))
    jobj({"ChannelMultiSigProof": jobj({"signatures": jobj(sigs)})})
  of BlockchainOpProofKind.blockchain_No_proof:
    jobj({"None": "null"})

func renderTransaction*(t: BlockchainTransactionData): string =
  ## `SignedOps`: `mantle_tx` (`fork_digest`, `ops`) and `ops_proofs`, in
  ## the transaction's order.
  var ops, proofs: seq[string]
  for s in t.ops:
    ops.add renderOp(s.op)
    proofs.add renderProof(s.proof)
  jobj(
    {
      "mantle_tx": jobj({"fork_digest": jhex(t.fork_digest), "ops": jlist(ops)}),
      "ops_proofs": jlist(proofs),
    }
  )

func renderFundRequest*(r: BlockchainWalletFundTxRequest): string =
  ## `WalletFundRequestBody`: the caller's operations in a builder with no
  ## inputs, no pending transfer and no channel proofs, which the wallet
  ## funds.
  var ops: seq[string]
  for o in r.ops:
    ops.add renderOp(o)
  let builder = jobj(
    {
      "mantle_tx": jobj({"ops": jlist(ops)}),
      "ledger_inputs": "[]",
      "pending_transfer": jobj({"inputs": "[]", "outputs": "[]"}),
      "channel_multi_sig_proofs": "{}",
    }
  )
  jobj(
    {
      "tip": (if r.tip.isSome: jhex(r.tip.get) else: "null"),
      "tx_builder": builder,
      "change_public_key": jhex(r.change_public_key),
      "funding_public_keys": hexList(r.funding_public_keys),
      "max_tx_fee": renderU64(r.max_tx_fee),
      "priority_fee_percent": renderU64(r.priority_fee_percent.get(0)),
    }
  )

{.pop.}
