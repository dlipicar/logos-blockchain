## The contract's typed values written back as the library's JSON, the forms
## jreads.nim reads: the core block and transaction of the bindings' reads
## (ISSUES.md 214), the node API's for the rest (stepN-5-plan.md §4.2, T13). It is the reader's
## inverse, written apart from it: T13 renders what the module read from a
## golden and compares the two trees, so a member the mapping put in the wrong
## field, or read as hex where the library writes integers, shows. `sameJson`
## is that comparison: objects in any order, arrays of integers as their
## values.

import std/[sequtils, strutils]
import results
import ../../generated/blockchain_module_types
import ../../ljson

export results

const hexDigits = "0123456789abcdef"

func hexs(b: openArray[byte]): string =
  result = "\""
  for x in b:
    result.add hexDigits[int(x shr 4)]
    result.add hexDigits[int(x and 0xf)]
  result.add '"'

func ints(b: openArray[byte]): string =
  "[" & b.mapIt($it).join(",") & "]"

func str(s: string): string =
  ## The strings these shapes hold (multiaddrs, peer ids) need no escape.
  "\"" & s & "\""

func obj(members: openArray[(string, string)]): string =
  result = "{"
  for i, (k, v) in members:
    if i > 0:
      result.add ','
    result.add "\"" & k & "\":" & v
  result.add '}'

func arr(items: openArray[string]): string =
  "[" & items.join(",") & "]"

func serviceType(s: string): string =
  doAssert s == "blend", s
  str("BN")

func renderNote(n: BlockchainNote): string =
  obj({"value": $n.value, "pk": hexs(n.public_key)})

func renderHeader*(h: BlockchainHeader): string =
  let p = h.leader_proof
  obj(
    {
      "parent_block": hexs(h.parent),
      "slot": $h.slot,
      "body_root": hexs(h.body_root),
      "proof_of_leadership": obj(
        {
          "proof": hexs(p.proof),
          "entropy_contribution": hexs(p.entropy_contribution),
          "leader_key": hexs(p.leader_key),
          "voucher_cm": hexs(p.voucher_cm),
        }
      ),
    }
  )

func groth16Hex(g: BlockchainGroth16Proof): string =
  obj({"pi_a": hexs(g.pi_a), "pi_b": hexs(g.pi_b), "pi_c": hexs(g.pi_c)})

func groth16Ints(g: BlockchainGroth16Proof): string =
  obj({"pi_a": ints(g.pi_a), "pi_b": ints(g.pi_b), "pi_c": ints(g.pi_c)})

func hexList(l: seq[seq[byte]]): string =
  arr(l.mapIt(hexs(it)))

func renderOp*(o: BlockchainOp): string =
  type K = BlockchainOpKind
  let (code, payload) =
    case o.kind
    of K.blockchain_Transfer_op:
      let p = o.arm_blockchain_Transfer_op
      (
        0x00,
        obj({"inputs": hexList(p.inputs), "outputs": arr(p.outputs.map(renderNote))}),
      )
    of K.blockchain_Channel_config_op:
      let p = o.arm_blockchain_Channel_config_op
      (
        0x10,
        obj(
          {
            "channel": hexs(p.channel_id),
            "parent": hexs(p.parent),
            "keys": hexList(p.keys),
            "posting_timeframe": $p.posting_timeframe,
            "posting_timeout": $p.posting_timeout,
            "configuration_threshold": $p.configuration_threshold,
            "transfer_threshold": $p.transfer_threshold,
          }
        ),
      )
    of K.blockchain_Channel_inscribe_op:
      let p = o.arm_blockchain_Channel_inscribe_op
      (
        0x11,
        obj(
          {
            "channel_id": hexs(p.channel_id),
            "inscription": hexs(p.inscription),
            "parent": hexs(p.parent),
            "signer": hexs(p.signer),
          }
        ),
      )
    of K.blockchain_Channel_deposit_op:
      let p = o.arm_blockchain_Channel_deposit_op
      (
        0x12,
        obj(
          {
            "channel_id": hexs(p.channel_id),
            "inputs": hexList(p.inputs),
            "metadata": ints(p.metadata),
          }
        ),
      )
    of K.blockchain_Channel_withdraw_op:
      let p = o.arm_blockchain_Channel_withdraw_op
      (0x13, obj({"channel_id": hexs(p.channel_id), "inputs": hexList(p.inputs)}))
    of K.blockchain_Channel_transfer_op:
      let p = o.arm_blockchain_Channel_transfer_op
      (
        0x14,
        obj(
          {
            "channel_id": hexs(p.channel_id),
            "inputs": hexList(p.inputs),
            "outputs": arr(p.outputs.map(renderNote)),
          }
        ),
      )
    of K.blockchain_Sdp_declare_op:
      let p = o.arm_blockchain_Sdp_declare_op
      (
        0x20,
        obj(
          {
            "service_type": serviceType(p.service_type),
            "locators": arr(p.locators.map(str)),
            "provider_id": hexs(p.provider_id),
            "zk_id": hexs(p.zk_id),
            "service_note_id": hexs(p.service_note_id),
          }
        ),
      )
    of K.blockchain_Sdp_withdraw_op:
      let p = o.arm_blockchain_Sdp_withdraw_op
      (0x21, obj({"declaration_id": hexs(p.declaration_id), "nonce": $p.nonce}))
    of K.blockchain_Sdp_active_op:
      let p = o.arm_blockchain_Sdp_active_op
      let a = p.activity
      (
        0x22,
        obj(
          {
            "declaration_id": hexs(p.declaration_id),
            "nonce": $p.nonce,
            "metadata": obj(
              {
                "Blend": obj(
                  {
                    "epoch": $a.epoch,
                    "signing_key": hexs(a.signing_key),
                    "proof_of_quota": obj(
                      {
                        "key_nullifier": hexs(a.key_nullifier),
                        "proof": groth16Ints(a.quota_proof),
                      }
                    ),
                    "proof_of_selection":
                      obj({"selection_randomness": hexs(a.selection_randomness)}),
                  }
                )
              }
            ),
          }
        ),
      )
    of K.blockchain_Leader_claim_op:
      let p = o.arm_blockchain_Leader_claim_op
      (
        0x30,
        obj(
          {
            "rewards_root": hexs(p.rewards_root),
            "voucher_nullifier": hexs(p.voucher_nullifier),
            "pk": hexs(p.public_key),
          }
        ),
      )
    of K.blockchain_Pow_claim_op:
      let p = o.arm_blockchain_Pow_claim_op
      (
        0x40,
        obj(
          {
            "epoch_nonce": hexs(p.epoch_nonce),
            "block_hash": ints(p.block_hash),
            "public_key": hexs(p.public_key),
          }
        ),
      )
  obj({"opcode": $code, "payload": payload})

func renderProof*(p: BlockchainOpProof): string =
  type K = BlockchainOpProofKind
  case p.kind
  of K.blockchain_Ed25519_proof:
    obj({"Ed25519Sig": hexs(p.arm_blockchain_Ed25519_proof.signature)})
  of K.blockchain_Zk_proof:
    obj({"ZkSig": groth16Hex(p.arm_blockchain_Zk_proof.signature)})
  of K.blockchain_Zk_and_ed25519_proof:
    let z = p.arm_blockchain_Zk_and_ed25519_proof
    obj(
      {
        "ZkAndEd25519Sigs": obj(
          {
            "zk_sig": groth16Hex(z.zk_signature),
            "ed25519_sig": hexs(z.ed25519_signature),
          }
        )
      }
    )
  of K.blockchain_Leader_claim_proof:
    obj({"PoC": obj({"proof": hexs(p.arm_blockchain_Leader_claim_proof.proof)})})
  of K.blockchain_Channel_multi_sig_proof:
    let sigs = p.arm_blockchain_Channel_multi_sig_proof.signatures
    obj(
      {
        "ChannelMultiSigProof":
          obj({"signatures": obj(sigs.mapIt(($it.key_index, hexs(it.signature))))})
      }
    )
  of K.blockchain_No_proof:
    obj({"None": "null"})

func renderTransaction*(t: BlockchainTransactionData): string =
  obj(
    {
      "mantle_tx": obj(
        {"fork_digest": hexs(t.fork_digest), "ops": arr(t.ops.mapIt(renderOp(it.op)))}
      ),
      "ops_proofs": arr(t.ops.mapIt(renderProof(it.proof))),
    }
  )

func renderBlock*(b: BlockchainBlockData): string =
  ## The core block the bindings' reads give (ISSUES.md 214).
  var members = @[("header", renderHeader(b.header))]
  members.add ("signature", hexs(b.signature))
  members.add (
    "uncle_headers",
    arr(
      b.uncles.mapIt(
        obj({"header": renderHeader(it.header), "signature": hexs(it.signature)})
      )
    ),
  )
  members.add ("transactions", arr(b.transactions.map(renderTransaction)))
  obj(members)

func renderUtxo(u: BlockchainUtxo): string =
  obj(
    {
      "op_id": ints(u.op_id),
      "output_index": $u.output_index,
      "note": renderNote(u.note),
    }
  )

func renderEvent(e: BlockchainBlockEventItem): string =
  type K = BlockchainBlockEventItemKind
  func tx(hash, opId: seq[byte], tag, payload: string): string =
    obj(
      {
        "Tx": obj(
          {"tx_hash": hexs(hash), "op_id": ints(opId), "payload": obj({tag: payload})}
        )
      }
    )

  case e.kind
  of K.blockchain_Sdp_note_unlocked:
    let v = e.arm_blockchain_Sdp_note_unlocked
    obj(
      {
        "Header": obj(
          {
            "SdpNoteUnlocked": obj(
              {
                "note_id": hexs(v.note_id),
                "service_type": serviceType(v.service_type),
                "declaration_id": hexs(v.declaration_id),
              }
            )
          }
        )
      }
    )
  of K.blockchain_Sdp_reward_distributed:
    let v = e.arm_blockchain_Sdp_reward_distributed
    obj(
      {
        "Header": obj(
          {
            "SdpRewardDistributed": obj(
              {"service_type": serviceType(v.service_type), "utxo": renderUtxo(v.utxo)}
            )
          }
        )
      }
    )
  of K.blockchain_Deposit:
    let v = e.arm_blockchain_Deposit
    tx(
      v.tx_hash,
      v.op_id,
      "Deposit",
      obj(
        {
          "channel_id": hexs(v.channel_id),
          "amount": $v.amount,
          "metadata": ints(v.metadata),
          "notes": arr(
            v.notes.mapIt(
              obj(
                {
                  "note_id": hexs(it.note_id),
                  "value": $it.value,
                  "pk": hexs(it.public_key),
                }
              )
            )
          ),
        }
      ),
    )
  of K.blockchain_Leader_reward_claimed:
    let v = e.arm_blockchain_Leader_reward_claimed
    tx(
      v.tx_hash,
      v.op_id,
      "LeaderRewardClaimed",
      obj({"voucher_nullifier": hexs(v.voucher_nullifier), "utxo": renderUtxo(v.utxo)}),
    )
  of K.blockchain_Pow_reward_claimed:
    let v = e.arm_blockchain_Pow_reward_claimed
    tx(
      v.tx_hash,
      v.op_id,
      "PoWRewardClaimed",
      obj({"pow_nullifier": hexs(v.pow_nullifier), "utxo": renderUtxo(v.utxo)}),
    )

func renderBlockEvents*(l: seq[BlockchainBlockEventItem]): string =
  arr(l.map(renderEvent))

func renderChannelState*(c: BlockchainChannelStateResponseAROkMap): string =
  obj(
    {
      "accredited_keys": hexList(c.accredited_keys),
      "configuration_threshold": $c.configuration_threshold,
      "tip_message": hexs(c.tip_message),
      "config_tip_hash": hexs(c.config_tip_hash),
      "tip_slot": $c.tip_slot,
      "tip_sequencer": $c.tip_sequencer,
      "tip_sequencer_starting_slot": $c.tip_sequencer_starting_slot,
      "posting_timeframe": $c.posting_timeframe,
      "posting_timeout": $c.posting_timeout,
      "transfer_threshold": $c.transfer_threshold,
    }
  )

func renderBlendInfo*(b: BlockchainBlendInfoResponseAROkMap): string =
  var core = "null"
  if b.core.isSome:
    let c = b.core.get
    core = obj(
      {
        "current_epoch_peers":
          arr(c.current_epoch_peers.mapIt(arr([str(it.peer_id), $it.healthy]))),
        "old_epoch_peers":
          if c.old_epoch_peers.isSome:
            arr(c.old_epoch_peers.get.map(str))
          else:
            "null",
      }
    )
  obj({"node_id": str(b.node_id), "core_info": core})

func renderLibEvent*(l: BlockchainLibEvent): string =
  obj({"height": $l.height, "header_id": hexs(l.header_id)})

# The comparison -------------------------------------------------------------------

proc sameJson*(a, b: JNode, at = "$"): Result[void, string] =
  ## Equal trees: objects as sets of members, arrays in order, an array of
  ## small integers equal to the same integers written out.
  if a.kind != b.kind:
    return err(at & ": " & $a.kind & " against " & $b.kind)
  case a.kind
  of jNull:
    discard
  of jBool:
    if a.b != b.b:
      return err(at & ": " & $a.b & " against " & $b.b)
  of jNum:
    if a.num != b.num:
      return err(at & ": " & a.num & " against " & b.num)
  of jStr:
    if a.s != b.s:
      return err(at & ": \"" & a.s & "\" against \"" & b.s & "\"")
  of jArr:
    let la = ?a.list(at)
    let lb = ?b.list(at)
    if la.len != lb.len:
      return err(at & ": " & $la.len & " items against " & $lb.len)
    for i in 0 ..< la.len:
      ?sameJson(la[i], lb[i], at & "[" & $i & "]")
  of jObj:
    if a.keys.len != b.keys.len:
      return err(at & ": members " & $a.keys & " against " & $b.keys)
    for i, k in a.keys:
      let j = b.keys.find(k)
      if j < 0:
        return err(at & ": `" & k & "` only on one side")
      ?sameJson(a.vals[i], b.vals[j], at & "." & k)
  ok()

proc sameJson*(a, b: string): Result[void, string] =
  sameJson(?parseStrict(a), ?parseStrict(b))

# Numbers in a text ----------------------------------------------------------------

type NumberAt* = object
  path*: string
  first*, last*: int ## the literal's bytes in the text

proc numbers*(n: JNode, at = "$"): seq[NumberAt] =
  ## Every number literal outside an array of small integers (bytes): the
  ## places a `u64`, or a narrower integer, sits.
  case n.kind
  of jNum:
    result.add NumberAt(path: at, first: n.first, last: n.last)
  of jArr:
    if not n.packed:
      for i, e in n.items:
        result.add numbers(e, at & "[" & $i & "]")
  of jObj:
    for i, k in n.keys:
      result.add numbers(n.vals[i], at & "." & k)
  else:
    discard

proc withNumber*(text: string, at: NumberAt, literal: string): string =
  text[0 ..< at.first] & literal & text[at.last .. ^1]
