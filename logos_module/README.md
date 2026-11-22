# The blockchain module

A Logos blockchain node run as a Logos Core module, through logos-core-nim's
Nim module kit (confined, configured, asynchronous). The design is
logos-core-nim's `tier5-plans/stepN-3-plan.md` (§3); its decisions are
DECISIONS G419–G424 and I118. This directory moves to the module's own
repository unchanged (§3.1).

## What it is

- **Contract v1** (`blockchain_module.cddl`, G424): `node_info`,
  `cryptarchia_info`, `network_info` and the event `chain_progress_event`.
  Each method's second arm is `unavailable` with a `code` and the module's own
  `reason`: v1 sends `node-stopped` and `library-error`, and `busy` when the
  module's job table is full. A consumer treats any other code as unavailable
  too.
- **Configuration** (`blockchain_config.cddl`, G422). A new value takes effect
  at the next start. `time.ntp_server` names the time server; `127.0.0.1:9` is
  the offline value: an IP literal, so no resolver is asked and nothing
  answers, and the node keeps its slot timer on the local clock with one
  warning each `update_interval`. `cryptarchia.prolonged_bootstrap_period`
  absent means the library's hour, during which a fresh node reports
  `bootstrapping` and does not lead; a lower value is logged once at start.
  `network.listen_host` takes IPv4 literals only (the library's limit).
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
  does both. Nothing in the module refuses another placement (NP-14 is open);
  `direct_dynamic` and an in-process host are unsupported.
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

The keys are the library's own (`generate_user_config`), never made in Nim.
A keystore placed before the first start is used as is. Copying a state
directory copies the node's identity and its funds.

## Under logosd

An operator instance in the daemon-config (logos-core-nim's `docs/DAEMON.md`;
T9 builds this one):

- `modules`: the instance with `implementation` `process_hosted_dynamic`
  (the library as its artifact, with its BLAKE3-256 hash), `primary_contract`
  the root of `blockchain_module.cddl`, `configuration` the declaration of
  `blockchain_config.cddl` (root `blockchain_config.root`, no default),
  `provisioned_configuration` the value, and a `state_assignment`: the state
  directory is `<session>/state/modules/<assignment>/`;
- `permissions.initial`: the module's entry holds
  `logos-core-nim.host-ambient` (constraints the empty map). Without it (no
  entry, or an entry that lacks it) the instance has no permission and its
  start is refused `NOT_AUTHORISED` (`authority-denied`, G110);
- for `logosctl call`, `subscribe` and `describe`: a rule granting `lcn_call`
  `provider-access` (discover, establish-route, renew-route, call,
  subscribe-event) on the contract's root, and one granting the instance its
  own `publish-event`;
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
  (LTO off, with the `lcn-test-hooks` feature).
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
| `LBM_LIB_TEST` | the test archive's directory (with `lcn-test-hooks`) |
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
  T11 `test_ports`, T20 `test_prover_log`, and `test_units`.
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

Built only with `-d:lcnTestHooks` (and the archive's `lcn-test-hooks`
feature); a release artifact holds neither (T1). The module reads
`<state_dir>/lcn-test-hooks`, lines of `key=value`:

- `watchdog_ms=<n>`: the liveness check's period (default 5000);
- `network_slow_ms=<n>`: `network_info` sleeps that long on its worker
  before the library's call (T7);
- `stop_file=1`: a file `<state_dir>/lcn-test-stop` makes the next watchdog
  tick stop the inner node's services (`lb_test_stop_services`, T8);
- `swap_deployment=<path>`: with `deployment.sha256` set, that file's bytes
  replace `deployment.file` after the check and the copy, before the library
  starts (T5).

At destroy the glue writes its counters to `<state_dir>/lcn-test-hooks.report`
and, 200 ms later, what a late post saw to `<state_dir>/lcn-test-hooks.late`
(through a temporary name and a rename, so the file appears complete).
The first processed block's JSON, as the library serialized it, goes to
`<state_dir>/lcn-test-hooks.first-block.json` (T6).
