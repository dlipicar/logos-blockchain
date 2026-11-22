# The blockchain module

A Logos blockchain node run as a Logos Core module, through logos-core-nim's
Nim module kit (confined, configured, asynchronous). The design is
logos-core-nim's `tier5-plans/stepN-3-plan.md` (§3) and, for v2,
`tier5-plans/stepN-5-plan.md`; its decisions are DECISIONS G419–G424, I118,
G469–G476 and I133. The library is wrapped as it is, patched only where it
would keep the module from being built, started and stopped under the Runtime
or from meeting a [SPEC] MUST (the owner's rule of 2026-11-22); its limits are
stated below. This directory moves to the module's own repository unchanged
(§3.1).

## What it is

- **Contract v1** (`contracts/v1.cddl`, frozen at the commit
  `contracts/v1.freeze` names; G424): `node_info`, `cryptarchia_info`,
  `network_info` and the event `chain_progress_event`. Each method's second
  arm is `unavailable` with a `code` and the module's own `reason`: v1 sends
  `node-stopped` and `library-error`, and `busy` when the module's job table
  is full. A consumer treats any other code as unavailable too.
- **Contract v2** (`blockchain_module.cddl`, G469), extending v1: the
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
  (`libenv.nim`, from its clap attributes) at its calls, in place of the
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
- **Policy classes** (`policy-classes.json`, format 1,
  `logos-core-nim.policy-classes.v1`: provisional, [IMPL] under G476 as
  revised). This module owns the format; N-6a's node-profile generator (G140)
  adapts to it when its plan is made. Each entry lists, for one class and one
  contract, the names of methods and events exactly as the schema declares
  them, with the namespace (`blockchain.node_info`; an event keeps its
  `_event`). The generator builds the scopes from them, for every subject that
  holds any class: a `discover` scope with no access per contract; per
  contract, one scope with the union of the classes the subject holds
  (establish-route, renew-route and call, and subscribe-event when the union
  has events), with a provider selector naming `blockchain_module`; and the
  instance's own `publish-event` from the module's record, not from this file.
  The classes: `chain-read` (the chain, blocks, transactions, time,
  deployment, channels, and the events), `node-status` (network, metrics, PoW
  and Blend status, Blend's view of the network), `wallet-read` (addresses,
  balances, notes, vouchers, rewards, `participation_data`), `spend` and
  `keys` (empty until N-5.2 and N-5.3). Every class is local by default; the
  file can only forbid, with `"remote": "never"` (spend and keys), and the
  generator refuses to grant a never-remote class to a subject that names a
  Runtime. Paths in `contracts` are relative to the file; the generator reads
  it from the installed package, at the paths its manifest declares. A
  contract's root is `schemaRoot(buildSchema(text, pinnedContext()))` over the
  document's bytes, the procedure `lcn-gen` uses for the kit, and a name's is
  `declarationRoot` of the declaration that schema finds by it (the kit
  carries the documents, not a root constant, so T12 compares against the
  binding the Runtime accepts); the generator sorts what it writes by those
  roots, so the order of names here carries no meaning (they are ascending for
  stable diffs). Parsing is closed: an unknown key, field or repeated pair of
  class and contract is refused. A v1 name sits in the same class under both
  roots. Once N-6a pins a class name, the class may gain names, a name never
  moves to a class more subjects hold, and a class's meaning never widens: a
  different grouping takes a new name.
- **Configuration** (`blockchain_config.cddl`, G422). A new value takes effect
  at the next start. `time.ntp_server` names the time server; `127.0.0.1:9` is
  the offline value: an IP literal, so no resolver is asked and nothing
  answers, and the node keeps its slot timer on the local clock with one
  warning each `update_interval`. `cryptarchia.prolonged_bootstrap_period`
  absent means the library's hour, during which a fresh node reports
  `bootstrapping` and does not lead; a value set is logged once at start.
  `network.listen_host` takes IPv4 literals only (the library's limit). The
  node runs one tokio worker per CPU, as the stock start builds its runtime;
  the configuration has no worker count (draft 3d, [IMPL]). An operator who
  needs fewer lists `TOKIO_WORKER_THREADS` in `module_host_env` (not one of
  the library's names, so `_init` allows it).
- **The deployment file** (G441). With `deployment.sha256` (the file's
  SHA-256, as `sha256sum` gives it), `_init` reads the file once, at most
  4 MiB, and refuses it unless it is self-contained: no `!include`, directive
  (a line starting with `%`), verbatim tag (`!<`), `%` in a tag, byte order
  mark or NUL byte, the spellings YAML has for the include tag. It hashes
  those bytes (BearSSL's SHA-256) and the library starts from the module's
  copy of them, `<state_dir>/run/deployment.yaml`, so a file changed after
  the check never reaches it. Without `sha256` the library reads the file
  named, with its includes. `fixtures/standalone-deployment-flat.yaml` is the
  library's standalone deployment made self-contained.
- **Life** (G423). `_init` starts the inner node and `_destroy` stops it.
  There is no `start`, `stop` or key method. An inner node that stops by
  itself makes every method answer `node-stopped`, and the module reports one
  failure to the Runtime (`report_failure`).
- **Placement** (G421): `hosted_dynamic` with placement `process` only, one
  node per process. The library's threads outlive `_destroy`, so a host must
  never unload the library and must end with `_exit` after the release,
  running no exit handlers beside those threads. logos-core-nim's Module Host
  does both. Run the module `hosted_dynamic`: in an embedder's own process
  (`direct_dynamic`, an in-process host), the library's signal handling, its
  HTTP API and any fault of the library all belong to the embedder, and under
  an embedder with an ordinary SIGINT handler the library's handler replaces
  it (below). The module does not check its placement at `_init`: the
  strategy is the deployment's choice, the kit's `ModuleInit` and the package
  manifest carry none, and no Runtime Control answer that would tell it is
  guaranteed during initialization (NP-14 is open). So this is a documented
  requirement, not a refusal; N-6a's node profile sets `hosted_dynamic`.
- **The HTTP API** (the owner's (b) of 2026-11-22). The module starts the
  node with the library's stock `start_lb_node`, which starts every service,
  the library's HTTP API among them. [IMPL] The module renders its address
  as `127.0.0.1:0`: loopback, on a port the system picks at each start, and
  the module's configuration has no setting for it. `cors_origins` and
  `allowed_hosts` keep the library's defaults (none). The API has no
  authentication; the library's own words (`browser_access.rs`) are that
  "whoever reaches it controls the node". So any local process of any user,
  other modules' hosts included, that finds the port can spend from the
  node's wallet, sign any payload (`sign_tx_ed25519`, `sign_tx_zk`), claim,
  post SDP declarations, add transactions, start and stop PoW mining and
  auto-claim, change the log filter and dial peers. None of that passes the
  Runtime, the policy classes or the Capability Authority. Web pages are
  refused by the API's `Origin` and `Host` checks, which always admit an IP
  literal and `localhost` for `Host`. No setting turns the API off
  (ISSUES.md 215 asks the library for one, and for an authenticated or
  Unix-socket option). Run the node only on a machine where every local user
  is trusted. The 53 routes, from
  the library's route table (`nodes/node/binary/src/api/routes.rs`), beside
  the API's own documentation (`/swagger-ui`, `/api-docs/openapi.json`):
  - Reads (33): `GET` `/version`, `/chain/id`, `/chain/fork`,
    `/cryptarchia/info`, `/time/info`, `/cryptarchia/headers`,
    `/cryptarchia/lib-stream`, `/cryptarchia/events/blocks/stream`,
    `/cryptarchia/blocks_range`, `/cryptarchia/blocks`,
    `/cryptarchia/blocks/{id}`, `/cryptarchia/blocks/{id}/events`,
    `/cryptarchia/transaction/{id}`, `/network/info`, `/blend/info`,
    `/blend/transactions/pending`, `/blend/rewards`, `/blend/status`,
    `/mempool/view`, `/channel/{id}`, `/mantle/metrics`,
    `/mantle/sdp/declarations`, `/mantle/sdp/snapshot`,
    `/mantle/sdp/finalized/declaration/{declaration_id}`,
    `/mantle/sdp/finalized/declarations/{service_type}`,
    `/mantle/gas-prices`, `/mantle/limits`, `/pow/status`,
    `/pow/rewards/claimable`, `/leader/claim/vouchers`,
    `/leader/aged-notes`, `/wallet/{public_key}/balance`; and `POST`
    `/mantle/status` (the mempool status of transactions).
  - Spending and signing (14), all `POST`:
    `/wallet/transactions/transfer-funds`, `/wallet/fund`,
    `/wallet/sign/ed25519`, `/wallet/sign/zk`, `/channel/deposit`,
    `/leader/claim`, `/pow/claim`, `/sdp/declaration`, `/sdp/activity`,
    `/sdp/withdrawal`, `/sdp/set-declaration-id`, `/blend/join`,
    `/mempool/add/tx`, `/blend/transactions/disperse`.
  - Node control (6): `POST` `/network/dial_peer`; `PUT`
    `/pow/mining/start`, `/pow/mining/stop`, `/pow/auto-claim/start`,
    `/pow/auto-claim/stop` and `/admin/tracing/filter`.
  None manages keys: the library has no key endpoint.
- **Signals** (the owner's (b); G340's exception). The stock start runs the
  library's `SystemSig` service: async-ctrlc's handler takes the process's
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
<state_dir>/keystore.yaml          0600; made at the first _init by the library, never rewritten
<state_dir>/node/                  the library's state (RocksDB and the rest)
<state_dir>/run/user_config.yaml   0600; rewritten at every _init; no secret
<state_dir>/run/deployment.yaml    0600; with deployment.sha256, the bytes checked, which the library reads
<state_dir>/prover/                0700; the process's working directory while the node runs
<state_dir>/prover/MyLogFile.log   on Linux, rapidsnark's log, emptied in place past 1 MiB
```

The keys are the library's own (`generate_user_config`), never made in Nim. A
keystore placed before the first start is used as is. Copying a state
directory copies the node's identity and its funds.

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
  the root of `blockchain_module.cddl`, `extends` the root of
  `contracts/v1.cddl` (v2 extends v1, and the Runtime compares the sets, G393:
  without it the start ends `initialization-failed`, "the extended contracts
  differ from the expected ones"), `configuration` the declaration of
  `blockchain_config.cddl` (root `blockchain_config.root`, no default),
  `provisioned_configuration` the value, and a `state_assignment`: the state
  directory is `<session>/state/modules/<assignment>/`;
- `permissions.initial`: the module's entry holds
  `logos-core-nim.host-ambient` (constraints the empty map). Without it (no
  entry, or an entry that lacks it) the instance has no permission and its
  start is refused `NOT_AUTHORISED` (`authority-denied`, G110);
- for `logosctl call`, `subscribe` and `describe`: a rule granting `lcn_call`
  `provider-access` (discover, establish-route, renew-route, call,
  subscribe-event) on v2's root and on v1's (the Runtime describes a provider
  only if every one of its contracts may be discovered, RUNTIME l.428; without
  v1's every call is `NOT_AUTHORISED`), and one granting the instance its own
  `publish-event` on v2's root;
- `runtime.module_host_env`, when set, names none of the library's variables
  (I133: the start would be refused, naming it);
- `runtime.module_host`, and a session directory short enough for the
  provider's endpoint, `<session>/run/ep/<8 hex>/logos_blockchain_module.sock`
  (at most 75 bytes on macOS, 79 on Linux, G58);
- `runtime.shutdown_grace_ms`: 20000 is the node profile's figure (G423). The
  module's destroy takes milliseconds, so the default `stop_deadline_ms`
  (10 s) holds.

## Building

The SDK is the nimble package `logos_sdk`, required by name and one minor
version (`blockchain_module.nimble`; core's DECISIONS G434). Until the
repository split's extraction gives it an address, it is installed from a
logos-core-nim checkout, and the module has no `nimble.lock`: a lock cannot name
the SDK yet. The lock comes at the extraction (N-3.4's second half). Nimble
0.26 or later, with `--useSystemNim` on every command (G436).

- **Installed:** `tools/install_sdk.sh CORE_CHECKOUT`, in core's dev shell. It
  installs the SDK from a copy of the checkout's HEAD commit with no `origin`
  into `nimbledeps/`, and runs `nimble setup -l`, which writes `nimble.paths`.
  `config.nims` includes that file. The SDK's dependencies, the same six
  packages the module needs, are copied from the checkout's own installs, as
  its `nimble.lock` names them, so nothing is fetched. The script records the
  commit in `nimbledeps/logos_sdk.core-commit`. One SDK revision per Nimble
  directory: to change it, remove `nimbledeps/` and `nimble.paths` and run the
  script again. `test_units` checks that one SDK is installed, that
  `nimble.paths` names it, that `nimbledeps/bin/lcn-gen` comes from it, and that
  `LCN_CORE`, when set, is at the recorded commit.
- **From a checkout** (a path dependency, as the Nix build does): with no
  `nimble.paths`, `config.nims` puts `$LCN_CORE/sdk/src` and the `--path:` lines
  of `$LCN_CORE/nimble.paths` (or `$LCN_NIMBLE_PATHS`) on the path.

- `nimble rustlib`: the test archive outside Nix, in `build/rustlib`
  (`lib/`, `include/`, `nix-support/native-static-libs`). In Nix:
  `logos-blockchain-c-static` (release) and `logos-blockchain-c-static-test`
  (LTO off). Both are the library as it is, with the same entries.
- `nimble kit`: `generated/` again, with the installed SDK's `lcn-gen`
  (`nimbledeps/bin/lcn-gen`), or the one `LCN_GEN` names.
- `nimble lib`: the module library, orc, release, with `LBM_LIB` naming the
  release archive's directory.

`-d:lbmLib=<dir>` names the archive's directory; the link line takes the
system libraries from its `nix-support/native-static-libs` (or
`-d:lbmNativeLibs`). On Linux the link adds `-z noexecstack` (spike F1).

## Tests

`nimble --useSystemNim --offline -l test` once the SDK is installed (Building),
or one suite: `nim c -r --mm:<orc|refc> [-d:release] tests/<suite>.nim`, with the
SDK installed or `LCN_CORE` set. In Nix, each suite and memory manager is a
check (`blockchain-module-<suite>-<orc|refc|orcrelease>`), with the SDK from the
logos-core-nim input.

| Variable | What |
|---|---|
| `LCN_CORE` | the logos-core-nim checkout: T9's logosd and test support, and the SDK when it is not installed. With the SDK installed, the checkout it came from |
| `LBM_LIB_TEST` | the test archive's directory (LTO off) |
| `LBM_LIB` | the release archive's directory, for T1 (or `LBM_ARTIFACT`, a built library) |
| `LCN_GEN` | `lcn-gen`, for T2 (default the installed SDK's, else `$LCN_CORE/build/tools/lcn-gen`) |
| `LBM_BUILD_DIR` | where the module libraries are built (default `build/kit`) |
| `LBM_SCRATCH` | where the state directories go (default the temporary directory) |

- The suites build the module as a test-hook kit library, strict about
  destroy (DECISIONS G438), and load it as a Runtime does, with
  `logos_sdk/testing/kitruntime` standing in for the Runtime.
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
  T11 `test_ports`, T12 `test_contract_v2` (v2 against v1, the freeze, the
  policy classes), T13 `test_reads` (the goldens, the full `u64` range, the
  `unmapped` entries, `blocks`' paging, and every read on the devnet), T14
  `test_events_v2`, T20 `test_prover_log`, and `test_units`.
- `tests/golden/` (G470) holds the library's own text of each JSON read and of
  the first processed and LIB blocks, captured on the devnet by
  `tests/capture_golden.nim` (run as a suite is, never edited by hand; a
  library bump reruns it). T13 maps each and compares field by field.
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
  `runtime/hostsup.nim` l.89-100), so T9 cannot see it. It
  builds core's logosd, logosctl, Module Host and `lcn_call` in `$LCN_CORE`
  with the suite's memory manager and mode (`LCN_LOGOSD`, `LCN_LOGOSCTL`,
  `LCN_TEST_MODULE_HOST` and `LCN_CALL_LIBRARY` may name prebuilt ones). Its
  Nix check runs core's packaged ones (an orc release logosd and logosctl,
  `lcn_call`, and the Module Host from a copy, since the sandbox's store is
  owned by nobody, which G272 refuses for a host). Its session directory is
  under `TMPDIR` when the endpoint's path fits, else under `/tmp`. Under refc
  it skips: a refc logosd refuses the routes of a contract that marks a
  payload (G277), and the packaged logosd and host are orc builds.
- `fixtures/standalone-deployment-flat.yaml` (G441): the library's
  `nodes/node/standalone-deployment-config.yaml` with `era/schedule/0.yaml`'s
  content inlined under `eras: 0:`, made by `nim r fixtures/flatten.nim` from
  the files as of library commit 47f87124c (the last to change either).
  `test_units` checks it against the two files, so a change to them fails
  until it is made again. The suites that set `sha256` use it.
- The devnet's keystore is made at test time: a keystore the library
  generated, with each title the standalone config holds replaced by that
  config's key (`tests/support/lbtest.nim`, `devnetKeystore`). The deployment
  is `nodes/node/standalone-deployment-config.yaml`, used in place.

### Test hooks

The module's own, built only with `-d:lcnTestHooks`; a release artifact holds
none (T1), and the library has no hook of ours. The module reads
`<state_dir>/lcn-test-hooks`, lines of `key=value`:

- `watchdog_ms=<n>`: the liveness check's period (default 5000);
- `network_slow_ms=<n>`: `network_info` sleeps that long on its worker
  before the library's call (T7);
- `swap_deployment=<path>`: with `deployment.sha256` set, that file's bytes
  replace `deployment.file` after the check and the copy, before the library
  starts (T5);
- `prover_log_bound=<n>`: the prover log's bound in bytes (T20);
- `fail_start_mining=1`: the configured mining start fails (T4);
- `capture_dir=<path>`: the glue writes the library's text of each JSON read
  and of each processed and LIB block there, `<seq>-<name>.json` (the golden
  capture, T13);
- `metrics_bound=<n>`: `open_metrics`' bound in bytes; `metrics_off=1`: the
  user configuration turns the library's metrics off (T13);
- `block_stream_faults=<end>,<malformed>`, `lib_stream_faults=<end>,<malformed>`:
  the glue ends a stream at that payload, or makes one malformed (T14).

At destroy the glue writes its counters to `<state_dir>/lcn-test-hooks.report`
and, 200 ms later, what a late post saw to `<state_dir>/lcn-test-hooks.late`
(through a temporary name and a rename, so the file appears complete).
The first processed block's JSON, as the library serialized it, goes to
`<state_dir>/lcn-test-hooks.first-block.json` (T6).
