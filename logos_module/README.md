# The blockchain module

A Logos blockchain node run as a Logos Core module, built as a native Rust
`cdylib` (`logos_module/rust/`) over `logos-sdk-rust` (confined, configured,
asynchronous). The design is logos-core-nim's `tier5-plans/stepN-3-plan.md` (§3)
and, for v2, `tier5-plans/stepN-5-plan.md`; its decisions are DECISIONS
G419–G424, I118, G469–G476, I133 and G1451–G1453. The node crates are wrapped
as they are, patched only where it would keep the module from being built, started and
stopped under the Runtime or from meeting a [SPEC] MUST (the owner's rule of
2026-11-22); its limits are stated below. This directory moves to the module's
own repository unchanged (§3.1).

## What it is

- **Contract v1** (`contracts/v1.cddl`, frozen at the commit
  `contracts/v1.freeze` names; G424): `node_info`, `cryptarchia_info`,
  `network_info` and the event `chain_progress_event`. Each method's second
  arm is `unavailable` with a `code` and the module's own `reason`: v1 sends
  `node-stopped` and `library-error`, and `busy` when the module's job table
  is full. A consumer treats any other code as unavailable too.
- **Contract v2** (`contracts/v2.cddl`, frozen at the commit
  `contracts/v2.freeze` names; G469), extending v1: the
  library's reads, typed (Q5 (a)), and the events `new_block_event` and
  `lib_event`. Its codes add `unmapped`, `too-large`, `metrics-off`,
  `not-declared` (`blend_rewards` on a node with no Blend declaration,
  [IMPL]) and `bad-request`. `balance` and `wallet_notes` name the block they
  read at (the request's `tip`, or the node's tip read first): a key the
  wallet holds with no notes reads 0 and no notes, and a key it does not hold
  answers `not-found` (I130). A key added to the node's keys after the
  wallet's first start never has the notes it received before the start that
  first loaded it counted: the wallet indexes the ledger at its first start
  only. A block, transaction, its events or a channel the node does
  not hold answers `not-found`. `blocks` reads immutable blocks only, 8 MiB of
  encoded blocks a call at most, with `next_slot` to continue; a block the
  mapping cannot read stands in the page as `unmapped`, with its slot.
  `open_metrics` gives the library's text whole, up to 256 KiB (G470). The
  block reads are the library's own (`get_block`, `get_blocks`,
  `get_transaction`) and answer its core form: a header carries no id and a
  transaction no hash, so the id or hash a request names is the key, and
  nothing names the blocks a `blocks` page returns or the transactions inside
  a block (ISSUES.md 214). The block's signature is given. The
  processed-blocks stream, which the events come from, has the ids and hashes.
- **Contract v3** (`contracts/v3.cddl`, frozen at the commit
  `contracts/v3.freeze` names; G469 as amended 2026-12-02, the owner's O1),
  extending v2 and v1: every declaration of v2 with its kind, name
  and body, the two mining toggles (Proof of work, below), and
  `lcn.metrics_source` under `_implements` (Metrics, below). What this
  document says v2 does not have, v3 does not have either.
- **Contract v4** (`blockchain_module.cddl`, frozen at the commit
  `contracts/v4.freeze` names; G1451):
  v3's declarations, none added or changed, and two more interfaces under
  `_implements`, `blockchain_public_read` and `blockchain_public_send` (For
  apps without a node, below). The descriptor names v1's, v2's and v3's roots
  under `extends` (INTERFACE l.1693-1711), so the module provides all four: a
  consumer, a route or a policy rule that names an earlier root keeps its
  exact view. **v4's root ends when one of the two interfaces grows:** the
  module then implements the interface's new root instead, and a contract that
  implements less does not extend v4 (COMMITMENT l.954-963). So name v3, v2 or
  v1 in a rule or a route, or the interface's own root, not v4's.
  `contracts/roots` records each text's root; T22 recomputes them, so a
  declaration changed in place fails.
- **For apps without a node** (`contracts/blockchain_public_read.cddl`,
  `contracts/blockchain_public_send.cddl`, both frozen with v4; G1452, G1453):
  what an operator can offer to
  callers it does not know. The contracts say what each answer means; this is
  how the module gives them.
  - The reads touch neither the wallet nor the keys, and none takes an address:
    an app reads what each block did to every note (`chain_effects`) and picks
    out its own. An answer holds at most 512 blocks or 4 MiB, one block at
    least, and `next_slot` says where to go on. Before it answers, the module
    checks that every block names the one before it and that the last one is
    the tip; if the chain moved meanwhile it reads again, once, and then
    answers `library-error`. It never leaves out a block.
  - They have two worker threads of their own and at most 32 calls waiting
    (then `busy`), so strangers do not take the workers of the operator's own
    calls. The module's one loop, which encodes every answer, is shared.
  - `chain_moved_event` comes once per block from when the node is online.
  - `send_transaction` checks a transaction as a block at the node's tip would,
    the cheap checks first and the proofs last, and beside the ones it handed
    on that are in no block yet. The node's own `submit_signed_transaction`
    looks at the shape only. One worker does this. What waits is kept in
    memory, so after a restart the module does not know of a conflict with a
    transaction from before it.
  - **Nothing can be handed in until the operator says what**
    (`public_send` in the configuration): the kinds of operations, the bytes
    and operations of one transaction, how many wait, and how many proofs are
    checked a second (a leader's claim counts as two, and before anything of it
    is checked). None of the five has a default.
  - How many wait and how many proofs are checked are totals over all callers,
    so one caller can use them up.
    One transaction can close sending for `max_operations` divided by
    `proofs_per_second`, in seconds: 25 seconds at 255 and 10, and twice that
    with "leader-claim" among the kinds. So keep `max_operations` small, and
    name "leader-claim" only where apps need it.
  - The same bytes again are `submitted` without another check while they wait.
    After a minute, and then after twice as long each time, they also make the
    node try to send them again. That helps only if no try before it found a
    peer: the network layer does not send the same transaction twice while it
    remembers it, a day by default.
  - From a chain upgrade to its first block the ledger still has the old rules
    and the network the new ones. `transaction_terms` then gives the new ones,
    and `send_transaction` answers "fork-pending". The first block of the new
    rules drops what was held.
  - A refusal's `reason` is a fixed sentence for its code. The library's own
    words go to the log, at most one line a second.
- **`deployment_info`** asks the library's `get_deployment_info` with the
  module's user configuration and the deployment the node started from: the
  module's checked copy with `deployment.sha256`, the file named without it
  (as that file is at the call), or the built-in one. That call loads the user
  configuration and the keystore, whose reader leaves copies of the secrets
  that nothing erases, so [IMPL] the answer is kept with the fork digest it was
  computed under. Each call asks the running node for its digest
  (`get_fork_digest`, no file read) and loads again only when it differs:
  four of the protocol names (blend, cryptarchia, chain_sync, mempool) carry
  it and change with the era. A loaded answer whose names do not carry the
  digest the node reported is answered but not kept, so the next call loads
  again. Once the node stopped, the kept answer is served. Calls meanwhile
  share one load. The module keeps no era schedule or clock of its own.
- **The environment** (I133). The library reads 24 variables of its own
  (`rust/src/libenv.rs`, from its clap attributes) at its calls, in place of the
  module's configuration, and its `generate_user_config` ends the process on
  a value it cannot parse (ISSUES.md 206, 213). `_init` refuses, naming the
  variable, when any of them is set, empty or not, before any library call.
  Under logosd a Module Host's environment is `runtime.module_host_env`'s
  allow-list, and empty without one: no `PATH`, `HOME` or `TMPDIR`, and the
  host starts in the Runtime's working directory. An operator must not list
  the library's names there. logosd's own environment is untouched and never
  reaches the host. Variables the library's dependencies read are not
  checked, such as tokio's `TOKIO_WORKER_THREADS`: one listed in
  `module_host_env` reaches the node.
- **`participation_data`** runs the library's `participate` on the module's
  own configuration in a private directory under the state directory, removed
  after. `participate` prints a `Written:` line to the process's standard
  output; when that cannot be written (a closed pipe), its `println!` panics,
  the bindings turn the panic into an error, and the call answers
  `unavailable`.
- **Spends** (N-5.2; plan §4.3, §4.4, Q1). The S methods are
  `transfer_funds`, `channel_deposit`, `channel_deposit_with_notes`,
  `leader_claim`, `pow_claim`, `blend_join_as_core_node`, `blend_withdraw`
  and `submit_signed_transaction`, each through the library's stock entry;
  `wallet_fund_tx` and `spend_status` go with them in the `spend` class.
  - **The request id.** Every S method but `submit_signed_transaction` takes
    `request_id`, 16 bytes the caller draws at random (a counter that restarts
    would reuse one); the module never makes one. Before the library is
    called the module writes the spend's record to `<state_dir>/spends.cbor`
    through `spends.cbor.tmp`, the file and its directory synced (on macOS
    with F_FULLFSYNC, to the medium), under the id and the request's digest:
    BLAKE3 over the method's name, a zero byte and the request's
    deterministic CBOR without `request_id`. A reused id with another request
    or another method answers `request-id-reused`; with the same one, a
    running spend answers `request-in-flight`, an interrupted one
    `request-interrupted`, and a finished one its recorded answer again, with
    no second spend. The writes run on the glue's store worker (§4.4's rule:
    on x86_64-linux they took p95 6.16 ms and up to 12.69, over its 5 ms),
    and only the encoding stays on the module thread, incremental: each
    record keeps its encoded bytes and only a changed one is encoded again
    (n5-2b: a full table encoded whole took p50 8.7 ms under refc on the
    Mac; the cache holds about the table's size once more, 175 KB at 1024
    records). One write runs at a time; a change made during it goes into
    the next. A spend waits for two writes to reach the medium, the
    `running` record before the library is called and the outcome before the
    answer, so it carries two writes' latency: each took p50 11–13 ms and
    p95 15–22 ms on the Mac with F_FULLFSYNC (n5-2b's T15), p95 3–4 ms on
    x86_64-linux. A record whose first write fails is dropped, so
    its id stays free in this process. If the outcome's write fails, the
    caller still gets the true outcome, and `spend_status` answers it while
    the process lives, but the file still says `running`: each processed
    block writes the whole table again until a write succeeds. A restart
    before that reads the spend `interrupted`: look at the chain.
  - **`spend_status`** answers `unknown` (no record), `running`,
    `interrupted` (the process that ran it ended first, the call panicked, or
    the node's answer was lost: the outcome is unknown, so look at the chain),
    `failed` with its code (nothing was spent), the method's own answer
    (`submitted`, `declared`, `withdrawn`), or `included` with the block once
    a processed block carried the transaction (seen while the node runs; the
    record keeps it across restarts). A caller of contract v2 gets the same
    answers: v2's frozen text names only the first of the three causes.
    The module knows a lost answer by the library's error texts (`REPLY_LOST`
    in `rust/src/spends.rs` [IMPL]): it happens when the node stops by itself
    during the spend, and a text it does not know still reads `failed`.
    `submitted` is not inclusion: the mempool took the transaction. One the
    ledger refuses is evicted by the next leader, and the module cannot see
    that, so its record stays `submitted`. The `transaction` read does not
    tell either (T19's probe): the mempool keeps a transaction's body in the
    node's store that the read looks in, and an evicted one stays there for
    the pool's `tx_ttl` from its admission (1 h by default) plus a grace, so
    the read finds pending, evicted and included transactions alike. The
    bindings have no read of a transaction's fate in the mempool
    (ISSUES.md 218).
  - **Records are kept at least ten minutes** after the spend ends, 1024 at
    most [IMPL]: with the table full of younger, running or interrupted ones a
    new spend answers `busy`. An interrupted record is never dropped, so each
    one takes a place for good: a request that always panics, retried under
    new ids, ends in `busy` for every spend until `spends.cbor` is removed with
    the instance stopped. Its records are then gone, and an id among them can
    spend again. An unreadable `spends.cbor` fails `_init`: the module will not
    spend without knowing what it spent.
  - **One at a time, never abandoned.** Spends run one after another on the long
    worker (8 queued at most, counting the spends still writing their first
    record; more answer `busy`, with no record, so the id stays free), and reads
    never wait for them. A cancelled spend answers CANCELLED at once: queued, it
    is removed and recorded `cancelled`; running, it completes and
    `spend_status` has its outcome. `_destroy` starts no new spend, records the
    queued ones `cancelled` and waits for the running one. A kill during a spend
    leaves its record `running`, which the next `_init` turns into
    `interrupted`. `_destroy` also waits for the records' writes. It has no
    timeout of its own (a write inside a sync cannot be cut short): the
    Runtime's bound applies.
  - **Codes:** `spend-refused` (the wallet cannot fund it, its "not enough
    funds" texts, which include notes held by a spend not yet in a block),
    `channel-unknown` (a deposit into a channel the node does not hold, refused
    before the library is called: a guard, not a guarantee), `no-rewards`
    (`pow_claim` with nothing to claim), `cancelled`, `busy`,
    `spend-record-failed` (the record could not be written; nothing was spent,
    and the id is free again in this process; a kill before the next write
    succeeds can leave it `running` on disk, which then reads `interrupted`, for
    a spend never sent), `unsupported` (refused because with this library the
    call cannot succeed: nothing attempted, no record, the id stays free; the
    reason names what to use), `node-stopped` and `library-error`.
  - **`wallet_fund_tx`** returns the caller's operations funded from the
    wallet, with the fee transfer appended and only that signed. The wallet
    holds the funding notes from that call until a block spends them or, for
    a transaction that never lands, enough immutable blocks pass; a restart
    drops the hold. So a caller who funds and never submits blocks those
    notes for that long. `submit_signed_transaction` takes the transaction
    with every proof in operation order; it has no request id (the
    transaction's hash names it).
  - **A new channel needs no signature.** Its configuration names the zero
    parent and no proof signatures: `wallet_fund_tx` with the
    `channel_config` operation, then `submit_signed_transaction` with an
    empty multi-signature for it and the wallet's proof for the fee (T19).
    Later configurations are signed by the channel's keys; this module has no
    channel signer.
  - **`pow_claim`** with `pow.auto_claim` false must name `claim_address`:
    the library then has no claim target of its own.
  - **The library's limits at 0.4.0.** Wrapped as they are (the owner's
    rule for module libraries) and kept in the contract (G479: what is
    specified but not yet delivered stays; what cannot be specified yet, like
    `remove_key`, is left out). Each sentence here, and its comment at the
    method in `blockchain_module.cddl`, goes at the bump that fixes it. T15,
    T18 and T19 assert them as tripwires that name what to change.
    - **`blend_join_as_core_node`** locks the note it stakes, and with this
      library the module cannot withdraw the declaration it made (next
      item). **Nothing else can either**: the library's HTTP API, whose
      `POST /sdp/withdrawal` was the way out, is never started (below). Do not
      join before the bump that fixes ISSUES.md 217, unless the stake may stay
      locked until then. On the standalone deployment Blend starts
      only once two declarations made after the start are active (the era's
      `minimum_network_size` is 2): its genesis time is fixed months back, so
      the genesis declaration has lapsed by the first block and its node
      cannot declare again (ISSUES.md 219; T18 runs three nodes for this).
    - **`blend_withdraw` fails with this library** (ISSUES.md 217): the
      entry asks the chain for the epoch state at the tip's own slot, which
      the ledger refuses. The call answers `library-error`, recorded failed.
      It is still a real attempt: if the tip moves to a block with a lower
      slot between the entry's two messages to the chain, the withdrawal is
      posted and the call answers `withdrawn`. That arm is tested without
      the library: T15 feeds the glue a stock successful result. The one
      field no live call has checked is `unlocks_at_epoch`, the value the
      broken helper computes; its first live check is the tripwire at the
      fixing bump. Each failed call holds one of the 1024 record places for
      ten minutes, as a refused transfer does.
    - **`channel_deposit` is refused** (G479 (b′), ISSUES.md 218). The
      library's entry builds a transfer whose outputs equal its inputs, so
      the transaction's balance is 0, under any gas cost. The mempool takes
      it and the entry answers `submitted`, then the leader evicts it at the
      next block. That answer would be false, so the module refuses every
      call with `unsupported` before calling the library, before the
      `channel-unknown` check and with no record. Use
      `channel_deposit_with_notes`, which lands. T19's tripwire calls the
      stock entry (the `channel_deposit_stock` hook): it asserts the
      `submitted` answer and no block holding the transaction, with a
      deposit with notes landing in the same blocks as the control. The
      guard goes at the bump that fixes the entry. The request has no fee
      limit: if the fix adds one, the module passes none, as for
      `transfer_funds` (G479).
    - **The spends the library funds itself carry no fee reserve**
      (ISSUES.md 220): `transfer_funds`, `channel_deposit_with_notes`,
      `blend_join_as_core_node` (its SDP declaration), and `wallet_fund_tx`
      without `priority_fee_percent`, pay the tip's storage price exactly.
      The ledger can move that price at each epoch's first block, by at most an
      eighth on this deployment, rounded up, so from the genesis price of 1
      a rise doubles it. A spend priced on one epoch's tip (near its end, or
      early in the next epoch before that epoch's first block) and selected
      after a rise is evicted; its record stays `submitted` (above), and its
      notes stay held as for any transaction that never lands
      (`wallet_fund_tx`, below). A `priority_fee_percent` on
      `wallet_fund_tx` is a reserve, which covers a rise no larger than it.
      The library's own comment there names 12% as its default and no
      guarantee at low prices: below a storage price of 8 every rise is one
      whole step, `100/p` percent of the storage cost (derived from the
      code, ISSUES.md 220). v2 has no reserve member for the other spends
      (G481: the accepted risk); if the library's fix adds an argument, v2
      cannot carry it and the module passes the library's default. A plain
      transfer cannot take a reserve through `wallet_fund_tx` either: a
      `transfer` operation needs an input the caller proves (the ledger
      refuses one with none), and the request has no member for the
      builder's own outputs, where `transfer_funds` puts its recipient.
      The suites send each spend that must land with eight slots left in
      the epoch and the funding node's tip in it (`epochRoom`): every
      eviction of a funded spend seen in N-5.2's runs (seven) fits this.
    - **After a removal, a second send is a second transaction.** The
      module cannot tell a removed spend from one still pending (above), and
      a removed one can still land: the funding node keeps its body and
      admits it again if it comes back (until `tx_ttl` from its first
      admission), and the other nodes it reached hold it until their own
      leaders drop it, so a block on a chain where it balances (another
      fork, or after the price falls, which it can only from 8 up) carries
      it. A send under a new id is funded apart: while the wallet holds the
      first one's notes (10 immutable blocks by default; a restart drops the
      hold) it uses others, so both may pay. Only one of the two can land
      when they spend the same note, and the wallet does not promise which
      notes it picks.
- **Keys** (N-5.3; plan §4.5, Q2 (c), G473). `generate_key { title,
  key_type }` has the library make a key in the node's keystore, and
  `add_placed_key { title, key_type }` adds the key the operator placed at
  `<state_dir>/key-import`. No request or answer carries a secret: an answer
  names the title and the public key (for `"zk"`, the wallet address). Both
  are local only (the `keys` class, below).
  - **They change the keystore the node reads at its start**, never the
    running node: every answer says `applies: "next-start"`. Until then,
    `balance` and `wallet_notes` of a `"zk"` key a key method added answer
    `unavailable` with `key-not-loaded`. From the next start the wallet holds
    it, but it indexes the ledger at its first start only, so notes the key
    received before that start are never counted (The state directory,
    below): a key that already holds funds goes in before a new instance's
    first start, and a generated key's address is not given out before the
    next start.
  - **The keystore is changed through a copy** [IMPL]. The library rewrites
    a keystore in place, with no sync and no mode of its own. The glue copies
    the keystore to `keystore.yaml.tmp` (0600 from its creation), has
    the library change the copy, syncs it and renames it over the keystore,
    then syncs the directory: a kill leaves the old keystore or the new one,
    and `_init` removes a copy a kill left. `ok` says the rename is on the
    medium. The directory's open is tried twice, its flush once [IMPL]: after
    a refused flush, a later success would not show that the rename reached
    the medium. One key method runs at a time; a cancelled one still queued
    never runs, and a running one finishes.
  - **`keystore-not-synced`** [IMPL] (Fable's freeze check, planning's ruling
    of 2026-11-23): the new keystore is in place, but its directory was not
    synced, so a power cut may bring the old one back. Nothing is undone: the
    title is taken, a zk key answers `key-not-loaded` as after `ok`, and no
    public key is given. After `generate_key`, the key is not used: make
    another under a new title. After `add_placed_key`, the placed file is
    kept, with the key, since it may be the key's only copy: after the next
    start, add it again; `title-exists` then means the key is in, and the
    file can go.
  - **Before giving a zk key's address out**, after the next start: once
    `known_addresses` shows the key, the wallet loaded it. Nothing shows an
    ed25519 key.
  - **A lost answer is not had again** (v2 has no listing of the keystore's
    titles and public keys; planning, 2026-11-23). A `generate_key` answer
    lost to a cancel while its job runs, a destroy, a transport failure or
    `keystore-not-synced` leaves its title taken, and no method gives its
    public key. The way round is a new title; the first key stays (v2 has no
    `remove_key`) and is harmless, since nobody has its address. So making
    keys through the module is not idempotent: an installer that must be
    safe to run twice places its keys (`add_placed_key`) or has them made at
    the first start.
  - **Refusals.** A title the keystore holds, the node's own keys' included,
    answers `title-exists`: the library would replace that key silently. A title
    is 1 to 64 of A-Z, a-z, 0-9, `_` and `-`, else `bad-request` [IMPL].
    `keystore-write-failed` [IMPL]: the keystore could not be read (a link in
    its place is not followed), copied, synced or renamed into place, and is
    unchanged. A keystore over 1 MiB [IMPL] makes every key method answer it,
    while the node still starts with that keystore. The library's own refusal
    answers `library-error` and is logged with its code only: its text could
    quote the keystore.
  - **`add_placed_key`'s order.** The title first, so a refused request never
    opens the file. Then the file, opened without following a link and
    without blocking (a FIFO), and checked on the open descriptor, never the
    name: a regular file, one link (a hard link would have another file read,
    then overwritten), mode 0600, the node's user, at most 256 bytes, else
    `key-file-unsafe` (no file: `key-file-missing`). Then its content: 64 hex
    digits and at most one trailing newline, as a shell writes it, else
    `key-file-malformed`; the module checks it, so the library's error text
    never sees it. A refusal after the file was read leaves it in place, and
    the reason says so. On success the file is overwritten with zeros, synced
    and removed, and the directory synced. An `ok` whose file could not be
    removed says so only in the log: check that `key-import` is gone after an
    add. `title-exists` on an add is answered before the file is opened, so
    the file stays where it is: after a kill between the rename and the
    removal it still holds the key, and the next add of it answers
    `title-exists`, so the file can go.
  - The library's `add_key` prints `Successfully added key '<title>' to the
    keystore.` to the process's standard output (the title, no secret);
    `generate_key` prints nothing.
  - **What is left on the medium.** Every secret at rest in the state
    directory is protected by file modes only. Each key method writes a new
    keystore and renames it over the old one, whose blocks, with every
    secret, are then free but not erased. The overwrite of `key-import` is
    best effort: an APFS local snapshot (Time Machine makes them by default)
    keeps the old blocks, ext4 under `data=journal` keeps a copy in its
    journal for a while, and an SSD writes the zeros to a new page and keeps
    the old one until it reclaims it. An operator who needs more puts the
    state directory on an encrypted volume. The key file is a plain file the
    operator made: their shell history and editor backups are theirs to
    mind. The library's keystore code leaves copies of the secrets in its
    memory that nothing erases, as at every start; the glue erases the
    buffers it reads the keystore and the placed key into.
  - `remove_key` is not in v2 (draft 3c): a removed key's funds would be
    lost, and the module cannot prove a key empty that a key method added
    after the wallet's first start.
- **Policy classes** (`policy-classes.json`, format 2,
  `logos-core-nim.policy-classes.v2`: provisional, [IMPL] under G476 as
  G1453 amends it). This module owns the format; N-6a's node-profile generator (G140)
  adapts to it when its plan is made. Each entry lists, for one class and one
  contract, the names of methods and events exactly as the schema declares
  them, with the namespace (`blockchain.node_info`; an event keeps its
  `_event`). The generator builds the scopes from them, for every subject that
  holds any class: a `discover` scope with no access per contract; per
  contract, a call scope (establish-route, renew-route, call) naming the
  methods of the union of the classes the subject holds, and, when the union
  has events, a subscription scope (establish-route, renew-route,
  subscribe-event) naming its events, each with a provider selector naming
  `blockchain_module`; and the instance's own `publish-event` from the
  module's record, not from this file. Two scopes, not one: a route that
  leaves an access list out asks for all of it, so a scope that names both
  lists covers neither of `lcn_call`'s routes (its call names only `methods`,
  its subscription only `subscribe_events`; CA's containment, the core's
  `listCovers`; T9).
  The classes: `chain-read` (the chain, blocks, transactions, time,
  deployment, channels, and the events), `node-status` (network, metrics, PoW
  and Blend status, Blend's view of the network), `wallet-read` (addresses,
  balances, notes, vouchers, rewards, `participation_data`), `spend`,
  `keys` (`generate_key`, `add_placed_key`) and, in v3 only, `pow-mining`
  (`pow_start_mining`, `pow_stop_mining`; the owner's O4): a subject that may
  turn mining on and off need not hold `spend`. Two more are for callers the
  operator does not know: `public-read` and `public-send`, all of
  `blockchain_public_read` and all of `blockchain_public_send`. Every class is
  local by default. `"remote": "never"` (spend, keys and, [IMPL], pow-mining)
  forbids: the generator refuses to grant such a class to a subject that names
  a Runtime. `"remote": "public"` stands on the classes of the contracts under
  `interfaces` and nowhere else: only those may reach a caller admitted
  without being known. v4 is under `contracts` with no class: a subject gets
  `discover` on its root and calls through v3's, v2's or v1's, or an
  interface's. `logosctl call` and `subscribe` choose the contract by the name
  (logosd 0.7.0, core's G1425): a name that only an interface declares goes to
  that interface's root, every other one to v4's. So for v4's own names they
  need `--contract` with v3's, v2's or v1's root when the rules come from the
  classes; without it the answer is `NOT_AUTHORISED` (T9). A `deny` on v4's root
  stops no method or event of an interface: it has to name the interface's
  root. Paths in `contracts` are relative to the file; the generator reads it
  from the installed package, at the paths its manifest declares. A contract's
  root is `schemaRoot(buildSchema(text,
  pinnedContext()))` over the document's bytes, the procedure `lcn-gen` uses
  for the kit (v3 and v4 name interfaces under `_implements`, so their schemas are
  built with those documents, as `acceptContractSet` does), and a name's is
  `declarationRoot` of the declaration that schema finds by it (the kit
  carries the documents, not a root constant, so T22 compares against the
  binding the Runtime accepts); the generator sorts what it writes by those
  roots, so the order of names here carries no meaning (they are ascending for
  stable diffs). Parsing is closed: an unknown key, field or repeated pair of
  class and contract is refused. A name sits in the same class under every
  root that has it. `lcn.metrics_source`'s methods are in no class here: they
  are granted on that interface's own root. Once N-6a pins a class name, the
  class may gain names, a name never moves to a class more subjects hold, and
  a class's meaning never widens: a different grouping takes a new name.
- **Configuration** (`blockchain_config.cddl`, schema v4; G422, G474). A new
  value takes effect at the next start. `time.ntp_server` names the time
  server; `127.0.0.1:9` is the offline value: an IP literal, so no resolver is
  asked and nothing answers, and the node keeps its slot timer on the local
  clock with one warning each `update_interval`.
  `cryptarchia.prolonged_bootstrap_period` absent means the library's hour,
  during which a fresh node reports `bootstrapping` and does not lead; a value
  set is logged once at start. `network.listen_host` takes IPv4 literals only
  (the library's limit). The node runs one tokio worker per CPU, as the
  library's own start builds its runtime; the configuration has no worker
  count (draft 3d, [IMPL]). An operator who needs fewer lists
  `TOKIO_WORKER_THREADS` in `module_host_env` (not one of the library's names,
  so `_init` allows it).
- **Configuration v4 and an existing instance.** v3 added `metrics` and v4
  adds `public_send`, both optional: the one reason for each new version.
  `contracts/config-v2.cddl` and `config-v3.cddl` keep the earlier ones as
  records (the `.freeze` files name all three commits, `contracts/roots` their
  roots). Every v2 or v3 value is a v4 value, but a configuration schema has no
  extension: a value retained under an earlier schema commitment is not eligible
  for startup under v4's (CONFIGURATION l.145-146), and a changed schema binding
  makes a new instance (l.255). The binding holds the schema's text, so an edit
  of a comment in `blockchain_config.cddl` changes it too (core's
  `bindingDigest`). So an instance that ran an earlier contract or schema is
  not moved in place: the Runtime refuses its changed record. **An operator
  with an earlier instance** replaces it (core's DAEMON.md, "Replacing an instance"):
  read its value (`logosctl config get`), stop logosd, back up `state/`, and
  configure an instance with its own id and state assignment, this
  `blockchain_config.cddl`'s declaration, the complete value as
  `provisioned_configuration`, the v4 record (Under logosd, below) and a
  `state_transfers` entry from the old instance. The keys, the chain state and
  the spend records go with the state directory. A rule or grant that names the
  old instance does not cover the new one.
- **Metrics** (`metrics.open_metrics`). Absent or true, the library collects
  its OpenMetrics, as it does by default at 0.4.0, and the module serves them
  by `open_metrics` (the text whole, up to 256 KiB) and by the interface
  `lcn.metrics_source` (v3), which an `openmetrics_module` collects from.
  False turns the library's collection off, and `open_metrics` answers
  `metrics-off`. Both give the library's own text, the two recorded exceptions
  to the rule that none leaves the module (G470, G756).
- **Proof of work** (`pow`, G474). `pow.mining` mines from the start (absent:
  false); `max_threads`, `max_tickets_per_block`, `auto_claim` and
  `claim_tick_seconds` go with it. `pow_start_mining` and `pow_stop_mining`
  (v3; the owner's O4) toggle the running node's mining. A toggle lasts until
  the next start and does not change the configuration: each start applies
  `pow.mining` again, a restart policy's after a crash too. `ok` says the node
  took the toggle, also when it changes nothing. `pow_status`'s `mining` is the
  running state, whoever changed it: the library also stops mining itself once
  every auto-claim target holds its threshold. To change what a start does,
  change the configuration.
- **The deployment file** (G441). With `deployment.sha256` (the file's
  SHA-256, as `sha256sum` gives it), `_init` reads the file once, at most
  4 MiB, and refuses it unless it is self-contained: no `!include`, directive
  (a line starting with `%`), verbatim tag (`!<`), `%` in a tag, byte order
  mark or NUL byte, the spellings YAML has for the include tag. It hashes
  those bytes (SHA-256) and the node starts from the module's copy of them,
  `<state_dir>/run/deployment.yaml`, so a file changed after the check never
  reaches it. Without `sha256` the node reads the file named, with its
  includes. `fixtures/standalone-deployment-flat.yaml` is the node's standalone
  deployment made self-contained.
- **Life** (G423). `_init` starts the inner node and `_destroy` stops it.
  There is no `start`, `stop` or key method. An inner node that stops by
  itself makes every method answer `node-stopped`, and the module reports one
  failure to the Runtime (`report_failure`).
- **Stopping with spends** (v2's D6 row: plan §4.7, Q4 (i), provisional
  until the mobile exploration). `_destroy` starts no new spend, records the
  queued ones `cancelled`, waits for the running one (its job holds the node
  pointer that `shutdown_node` frees), then stops the node. The slowest L
  call measured (N-5.2, short-epoch devnet) is 425 ms, a transfer on the
  Mac (M-series): there `leader_claim` took 193–390 ms, `pow_claim` 73–166
  ms and `blend_join_as_core_node` 183 ms; on x86_64-linux every L
  call took 47–115 ms. So the stop figure is the slowest L call plus 5 s, at
  least 10 s: 10 s, v1's. The shutdown budget adds the
  slowest L call to the drain, and `shutdown_grace_ms` 20000 holds. A spend
  cut by a kill answers `interrupted` in `spend_status`, as does one whose call
  panicked or whose answer from the node was lost: its outcome is unknown, so
  look at the chain.
- **Placement** (G421): `hosted_dynamic` with placement `process` only, one
  node per process. The library's threads outlive `_destroy`, so a host must
  never unload the library and must end with `_exit` after the release,
  running no exit handlers beside those threads. logos-core-nim's Module Host
  does both. Run the module `hosted_dynamic`: in an embedder's own process
  (`direct_dynamic`, an in-process host), the library's signal handling
  and any fault of the library all belong to the embedder, and under an
  embedder with an ordinary SIGINT handler the library's handler replaces it
  (below). The module does not check its placement at `_init`: the strategy is
  the deployment's choice, the kit's `ModuleInit` and the package manifest
  carry none, and no Runtime Control answer that would tell it is guaranteed
  during initialization (NP-14 is open). So this is a documented requirement,
  not a refusal; N-6a's node profile sets `hosted_dynamic`.
- **No HTTP API** (the owner's O5 of 2026-12-02, in place of the (b) of
  2026-11-22). The module starts the library's services itself
  (`rust/src/node.rs`, `start_lb_node`), from the list `lb_node`'s
  `get_services_to_start` gives, and leaves the HTTP API's out. That API has no
  authentication and passes neither the Runtime, the policy classes nor the
  Capability Authority, and no setting of the library turns it off (ISSUES.md
  215). No other service uses it. The node has no TCP listener (T4, T11). The
  library still reads the API's address, so the rendered user configuration
  names `127.0.0.1:0` [IMPL]; nothing binds it. There is no switch: no
  configuration member, environment variable or call starts it. What only the
  API offered is not available, the Blend withdrawal (above) included: the owner
  confirmed this on 2026-12-02, knowing that a stake stays locked until
  ISSUES.md 217 is fixed.
- **Signals** (the owner's (b); G340's exception). The start runs the library's
  `SystemSig` service: async-ctrlc's handler takes the process's
  SIGINT (SIGINT only: the library builds it without SIGTERM) at the first
  node's start and keeps it for the life of the process, `_destroy` included.
  A SIGINT to the Module Host then shuts the library down, and the module
  reports the stop to the Runtime as any stop of the inner node (T8). Every
  other disposition is left alone (T3). async-ctrlc takes SIGINT once per
  process: a second node started in the same process logs the library's
  error for its `SystemSig` and runs without it, so in-process suites that
  start several nodes have SIGINT handled by the first one only. logosd
  ends a Module Host with SIGKILL, which no handler sees.
- **The working directory** [IMPL]. While the node runs, the module's
  process works in `<state_dir>/prover/`: `_init` changes the directory before
  the node starts, and `_destroy` changes it back. On Linux, rapidsnark's
  prover (as the circuits' prebuilt archive ships it) logs every proof to
  `MyLogFile.log` in the working directory, about 1.4 KB a proof, unrotated;
  a node that leads every one-second slot writes some 120 MB a day. The
  watchdog empties the file in place once it passes 1 MiB, and `_init` does
  the same to one an earlier process left. The file holds the prover's phase
  names only, no key or witness. This is process placement only: the change
  is process-wide, which a process that hosts one node may make, and it is
  not a Runtime feature (a realization mechanism must not use process-global
  environment as per-instance state, RUNTIME l.1398). Every path the module
  gives the library is absolute. A link to the null device in its place would
  make a `copy` state transfer refuse the instance (a copy takes directories
  and regular files only), so the file is truncated instead. The logger opens
  the file once per process, at its first line: in-process suites that start
  several nodes keep writing to the first one's.
- **Logs** go to standard error, and on Linux rapidsnark's file above: no
  other file sink, no remote exporter.

## The state directory

```
<state_dir>/keystore.yaml          0600; made at the first _init by the library; rewritten by the key methods only
<state_dir>/keystore.yaml.tmp      0600; a key method's copy, renamed over the keystore; one a kill left goes at _init
<state_dir>/key-import             the operator's placed key, until add_placed_key takes it
<state_dir>/node/                  the library's state (RocksDB and the rest)
<state_dir>/run/user_config.yaml   0600; rewritten at every _init; no secret
<state_dir>/run/deployment.yaml    0600; with deployment.sha256, the bytes checked, which the library reads
<state_dir>/prover/                0700; the process's working directory while the node runs
<state_dir>/prover/MyLogFile.log   on Linux, rapidsnark's log, emptied in place past 1 MiB
<state_dir>/spends.cbor            0600; the spend records, rewritten (synced) at each change
<state_dir>/spends.cbor.tmp        0600; a write's new file, renamed over spends.cbor; one a kill left goes at _init
```

The keys are the node's own (`generate_user_config`), never made by hand. A
keystore placed before the first start is used as is. Copying a state
directory copies the node's identity and its funds.

**The keystore's mode is set, never checked** (the library's limit, wrapped
as it is: ISSUES.md 225). The 0600 above is what the module writes: the
first `_init` sets the generated keystore to 0600 before renaming it into
place, and a key method's copy is 0600 from its creation. No start checks
the mode of a keystore that is already there: not one placed before the
first start, nor one whose mode changed later. At every `_init` the module
passes the path to the library's `generate_user_config`, and the library
reads the file (`Keystore::load`: `read_to_string`) whatever its mode, its
owner or its links, and again when the node starts. A `keystore.yaml` at
0644 starts the node as it is, while every local user can read the node's
keys. Keep it 0600, owned by the node's user: the mode is the keystore's
only protection (above, "What is left on the medium"). The one key file the
module does check is `key-import`, at each `add_placed_key` (above).

The library's wallet indexes the ledger at its first start only (I131 (d): the
module wraps it as it is). So a key that already holds funds goes into the
keystore before the first start of a new instance, which then syncs the chain
in full; added after an instance's first start, its earlier notes are never
counted or spendable there. And a newly generated key's address is not given
out before the node's next start.

## Under logosd

An operator instance in the daemon-config (logos-core-nim's `docs/DAEMON.md`;
T9 builds this one):

- `modules`: the instance with `implementation` `process_hosted_dynamic`
  (the library as its artifact, with its BLAKE3-256 hash), `primary_contract`
  the root of `blockchain_module.cddl` (v4), `extends` the roots of
  `contracts/v1.cddl`, `v2.cddl` and `v3.cddl`, `implements` the roots of
  `lcn.metrics_source`, `blockchain_public_read` and `blockchain_public_send`
  (the Runtime compares the sets, G393: with one missing
  the start ends `initialization-failed`, such as "the extended contracts
  differ from the expected ones"), `configuration` the declaration of
  `blockchain_config.cddl` (root `blockchain_config.root`, no default),
  `provisioned_configuration` the value, and a `state_assignment`: the state
  directory is `<session>/state/modules/<assignment>/`;
- `permissions.initial`: the module's settings must hold
  `logos-core-nim.host-ambient` (constraints the empty map). The entry is
  optional: with none, logosd writes that module entry itself (core's
  DAEMON.md, "Permission settings"; G294). An entry that is present but lacks
  host-ambient leaves the instance no permission, and its start is refused
  `NOT_AUTHORISED` (`authority-denied`, G110);
- for `logosctl call`, `subscribe` and `describe`: a rule granting `lcn_call`
  `provider-access` (discover, establish-route, renew-route, call,
  subscribe-event) on each of these roots: v4's, v3's, v2's, v1's and the three
  interfaces' (the Runtime describes a provider only if every one of
  its contracts may be discovered, RUNTIME l.428; with one missing every call
  is `NOT_AUTHORISED`), and one granting the instance its own `publish-event`
  on each root that has events: v4's, v3's, v2's, v1's and
  `blockchain_public_read`'s (the decision names the contract the
  subscriber's route selected);
- `runtime.module_host_env`, when set, names none of the library's variables
  (I133: the start would be refused, naming it);
- `runtime.module_host`, and a session directory short enough for the
  provider's endpoint, `<session>/run/ep/<8 hex>/logos_blockchain_module.sock`
  (at most 75 bytes on macOS, 79 on Linux, G58);
- `runtime.shutdown_grace_ms`: 20000 is the node profile's figure (G423). The
  module's destroy waits for a running spend, at most the slowest L call
  (above, "Stopping with spends"), so the default `stop_deadline_ms` (10 s)
  holds.

## Building

The module is a native Rust crate (`logos_module/rust/`, package
`logos-blockchain-module`) built against `logos-sdk-rust` and the workspace's
blockchain node crates. Generated bindings live in `rust/src/generated/`
(produced from `blockchain_module.cddl`, `contracts/v1.cddl` to `v3.cddl`, the
two interfaces in `contracts/`, `blockchain_config.cddl` and
`logos-sdk-common`'s `lcn_metrics_source.cddl` via `lcn-common describe` + `logos-sdk-gen render
--async-api`) and are checked for freshness during the Nix release build.

- **Nix release package:** `nix build .#blockchain-module` builds the release
  `cdylib` (`lib/liblogos_blockchain_module.{so,dylib}` with fat LTO, debuginfo
  stripped, and the canonical 53-symbol export list enforced by
  `rust/build.rs`), plus, under `share/logos-blockchain-module/`, the contract,
  the configuration schema, the descriptor, the symbol lists,
  `policy-classes.json` and `contracts/` (the frozen texts, their freezes and
  the roots), from which an operator writes the module record and the rules.
- **Nix test-hooks package:** `nix build .#blockchain-module-test` builds the
  `ci-release` `cdylib` with `--features test-hooks`, used by the integration
  suites under `tests/`.
- **Cargo build / unit tests:** from the repository root,
  `cargo test --locked -p logos-blockchain-module --lib` runs the Rust unit
  tests (`logos_module/rust/src/tests.rs` and `public_tests.rs`), and
  `cargo build --locked --profile release -p logos-blockchain-module --lib`
  builds the native module locally (with `LBC_ROOT_DIR` and `RAPIDSNARK_LIB_DIR`
  set as in the flake's dev shell).

## Tests

Run all checks via Nix from the repository root:

```sh
nix flake check
```

This runs 28 checks (`logos_module/nix/blockchain-module.nix`):
- `blockchain-module-cargo-tests`: Rust unit tests (`rust/src/tests.rs`,
  including BLAKE3 vectors, `libenv` source pin, `SpendBook`, golden fixtures,
  and `BlocksPager`);
- `blockchain-module-rust-lint`: `logos-rust-lint` over `rust/src/` (enforcing
  `#![deny(unsafe_code)]`, with only `sys.rs` allowlisted for POSIX syscalls);
- `blockchain-module-binary-check`: `logos-module-check` on the release cdylib
  (export list, dynamic deps, glibc floor, placement);
- `blockchain-module-conform`: `lcn-conform check` against the release cdylib;
- `logos-blockchain-c-cargo-tests` and `logos-blockchain-utils-lcn-tests`;
- `blockchain-module-<suite>-orc`: all 22 by-path Nim integration, contract,
  and hosted suites under `tests/` driven against the native Rust cdylib.

To run a single Nim suite outside Nix (with `LBM_ARTIFACT`, `LBM_TEST_ARTIFACT`,
`LCN_SDK_COMMON`, `LCN_SDK`, `LCN_CORE`, `LCN_DAEMON`, and `LCN_NIMBLE_PATHS`
set as in `tests/config.nims`):

```sh
nim c -r --hints:off --mm:orc tests/<suite>.nim
```

| Variable | What |
|---|---|
| `LBM_ARTIFACT` | path to the release `liblogos_blockchain_module.{so,dylib}` (for T1 `test_artifact`) |
| `LBM_TEST_ARTIFACT` | path to the `--features test-hooks` `liblogos_blockchain_module.{so,dylib}` |
| `LCN_SDK_COMMON` / `LCN_SDK` | `logos-sdk-common` and `logos-sdk-nim` checkouts (`tests/config.nims`) |
| `LCN_CORE` / `LCN_DAEMON` | `logos-core-nim` and `logosd-nim` checkouts (T9 `test_hosted` and support) |
| `LCN_GEN` / `LCN_COMMON` / `LOGOS_SDK_GEN` | codegen tools for T2 `test_contract` |
| `LBM_SCRATCH` | where the state directories go (default the temporary directory) |

- The Nim suites load the prebuilt native Rust `cdylib` (`LBM_TEST_ARTIFACT`,
  built with `--features test-hooks`) as a Runtime does, with
  `logos_sdk/testing/kitruntime` standing in for the Runtime. The Nim type
  bindings used only by the test harness live in `tests/generated/`.
- Every configuration names `127.0.0.1:9` as the time server and static NAT
  with a loopback address: no test sends NTP to a public server, and the
  library's NAT traversal (a gateway lookup, autonat, PCP, NAT-PMP and UPnP
  mapping) stays off, so nothing goes to the LAN's router.
  `tests/support/loopback.nim` holds the rule; the suites' `start` refuses any
  other configuration before the node starts and checks the file the module
  wrote after it. The cargo tests' nodes (`logos-blockchain-c-cargo-tests`)
  are moved to loopback with static NAT the same way.
- On Linux, give T1 the module package's library (`LBM_ARTIFACT`, from
  `nix build .#blockchain-module`): a library linked in a Nix dev shell
  carries the shell's own `$out/lib` in its RUNPATH.
- A single node binds no blend port: blend binds only once its membership
  reaches the era's `minimum_network_size` (2 in the standalone deployment).
  T4 and T11 check the blend address in the configuration the module gives the
  library.
- The state directories must be on a POSIX file system: the suites check
  modes (an exFAT volume reports 0700 for every file).
- The suites: T1 `test_artifact`, T2 `test_contract`, T3 `test_signals`, T4
  `test_environment`, T5 `test_lifecycle` (with the ten-cycle thread plateau),
  T6 `test_devnet`, T7 `test_threads`, T8 `test_failure`, T9 `test_hosted`,
  T11 `test_ports`, T12 `test_contract_v2` (v2 against v1, both
  freezes), T13 `test_reads` (live reads, paging, `open_metrics` bounds,
  `deployment_info` era change), T14 `test_events_v2`, T15 `test_spending`, T16
  `test_long_calls`, T17 `test_keys`, T18 `test_two_nodes`, T19 `test_channels`,
  T20 `test_prover_log`, T21 `test_contract_v3` (v3 against v2 and v1,
  configuration v3 against v2, the freezes), T22 `test_contract_v4` (v4 against
  v3, the two interfaces, the recorded roots, configuration v4 against v3, the
  policy classes), T23 `test_public` (the two interfaces on a live devnet), and
  Cargo's `blockchain-module-cargo-tests` (`rust/src/tests.rs`).
- T15, T16, T18 and T19 run on the short-epoch deployment
  (`tests/support/spending.nim`, `shortEpochDeployment`): the flat
  standalone one with 12-slot epochs and a block every two slots or so,
  generated at test time, never edited by hand. The suites pick wallet keys
  by the keystore's titles: `Stake` holds most of the funds and is spent only
  on short epochs, where its change ages within an epoch; `LeaderFunding`
  pays leader claims' fees and `SdpFunding` SDP declarations, so a suite that
  claims or declares leaves them alone; `PoWClaim` is where PoW claims pay.
  T15 turns PoW auto-claim off, or the library claims the tickets itself and
  stops mining once its target holds enough.
- T18 runs the second node in a child process, the suite's own binary again
  with `LBM_NODE2` set (one node per process), driven over its standard input
  and output; its log is `node2.log` beside its state directory.
- T17's kill case runs its node in a child the same way (`LBM_KEYS_CHILD`),
  whose key job pauses before its rename and is killed there with SIGKILL;
  its log is `child.log` beside the state directory. The other-owner case of
  `key-file-unsafe` runs only as root.
- T19's channel key is RFC 8032's first test vector
  (`fixtures/channel-key.hex`), never used to sign.
- `tests/golden/` (G470) holds the library's own text of each JSON read and of
  the first processed and LIB blocks, captured on the devnet by
  `tests/capture_golden.nim` (run as a suite is, never edited by hand; a
  library bump reruns it). `rust/src/tests.rs` maps each and checks them.
- T20 runs the devnet from an empty working directory and checks it stays
  empty, that the prover's log is the instance's and stays under its bound
  (on Linux, where the logger exists), and that no `MyLogFile.log` grew where
  the suite started. It starts one node only: the logger opens its file once
  per process.
- T9 runs the supported placement: logosd realizes the module in a Module
  Host, and the case drives it with `logosctl` (start, wait, call, subscribe,
  describe, T8's failure and the restart policy's recovery, five stops). At
  each stop the Module Host ends orderly (its terminal lane-0 message read,
  released by the Runtime): the case checks the instance reaches `unloaded`
  with no failure, never `error`, that logosd logs no "ended unexpectedly",
  that no Module Host is left and that logosd exits 0. The host's exit status
  is recorded only inside the Runtime (`HostEnd.status`, core's
  `runtime/hostsup.nim` l.89-100), so T9 cannot see it. Its Nix check runs
  `logosd-nim`'s packaged `logosd`, `logosctl`, `lcn_call`, and Module Host
  (from a copy, since the sandbox's store is owned by nobody, which G272
  refuses for a host). Its session directory is under `TMPDIR` when the
  endpoint's path fits, else under `/tmp`.
- `fixtures/standalone-deployment-flat.yaml` (G441): the library's
  `nodes/node/standalone-deployment-config.yaml` with `era/schedule/0.yaml`'s
  content inlined under `eras: 0:`, made by `nim r fixtures/flatten.nim` from
  the files as of library commit 47f87124c (the last to change either). The
  suites that set `sha256` use it.
- The devnet's keystore is made at test time: a keystore the library
  generated, with each title the standalone config holds replaced by that
  config's key (`tests/support/lbtest.nim`, `devnetKeystore`). The deployment
  is `nodes/node/standalone-deployment-config.yaml`, used in place.

### Test hooks

The module's own, built only with Cargo feature `--features test-hooks`
(`nix build .#blockchain-module-test`); a release artifact holds none (T1),
and the node crates have no hook of ours. The module reads
`<state_dir>/lcn-test-hooks`, lines of `key=value`:

- `watchdog_ms=<n>`: the liveness check's period (default 5000);
- `network_slow_ms=<n>`: `network_info` sleeps that long on its worker
  before the library's call (T7);
- `swap_deployment=<path>`: with `deployment.sha256` set, that file's bytes
  replace `deployment.file` after the check and the copy, before the library
  starts (T5);
- `panic_job=network`, `=long`: `network_info`'s job, or every long job,
  panics on its worker: the call is answered `library-error`, a recorded spend
  `request-interrupted`, the worker goes on and `_destroy` returns (T7);
- `prover_log_bound=<n>`: the prover log's bound in bytes (T20);
- `fail_start_mining=1`: the configured mining start fails (T4);
- `capture_dir=<path>`: the glue writes the library's text of each JSON read
  and of each processed and LIB block there, `<seq>-<name>.json` (the golden
  capture, T13);
- `metrics_bound=<n>`: `open_metrics`' bound in bytes; `metrics_off=1`: the
  user configuration turns the library's metrics off (T13);
- `block_stream_faults=<end>,<malformed>`, `lib_stream_faults=<end>,<malformed>`:
  the glue ends a stream at that payload, or makes one malformed (T14).
- `long_slow_ms=<n>`: every long job sleeps that long on the long worker
  before the library's call (T7, T16);
- `spend_keep_ms=<n>`, `spend_cap=<n>`: the records' ten-minute minimum and
  the table's size (T15);
- `withdraw_stub=<64 hex>:<epoch>`: `blend_withdraw` gives the glue a stock
  successful `BlendWithdrawal` with that hash and `unlocks_at_epoch` in place
  of the library's call (T15, G479);
- `channel_deposit_stock=1`: `channel_deposit`'s guard is off, so the
  library's entry is called (T19's tripwire, G479);
- `key_pause_ms=<n>`: a key job, its new keystore copy written, creates
  `<state_dir>/lcn-test-hooks.key-paused` and sleeps that long before the
  rename (T17's kill).
- `key_dir_sync_fail=flush` or `=open`: after a key job's rename, the
  directory's flush fails (EIO), or its first open does (EMFILE), so the
  second is tried (T17).

At destroy the glue writes its counters to `<state_dir>/lcn-test-hooks.report`
and, 200 ms later, what a late post saw to `<state_dir>/lcn-test-hooks.late`
(through a temporary name and a rename, so the file appears complete).
The first processed block's JSON, as the library serialized it, goes to
`<state_dir>/lcn-test-hooks.first-block.json` (T6).
The spends' figures go to `<state_dir>/lcn-test-hooks.spends` at destroy: the
record writes (count, each one's time on the store worker, the encoding's
maximum on the module thread) and each spend method's library call times
(T15, Q4).
