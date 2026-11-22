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
- **Placement** (G421): `hosted_dynamic` with placement `process` only. One
  node per process.
- **Logs** go to standard error only: no file sink, no remote exporter.

## The state directory

```
<state_dir>/keystore.yaml          0600; made at the first _init by the library, never rewritten
<state_dir>/node/                  the library's state (RocksDB and the rest)
<state_dir>/run/user_config.yaml   0600; rewritten at every _init; no secret
<state_dir>/run/deployment.yaml    0600; with deployment.sha256, the bytes checked, which the library reads
```

The keys are the library's own (`generate_user_config`), never made in Nim.
A keystore placed before the first start is used as is. Copying a state
directory copies the node's identity and its funds.

## Building

The SDK comes from a logos-core-nim checkout until it has a nimble file
(N-3.4): `config.nims` puts `$LCN_CORE/sdk/src` and the `--path:` lines of
`$LCN_CORE/nimble.paths` (or `$LCN_NIMBLE_PATHS`) on the path. Such a path
dependency has no lock.

- `nimble rustlib`: the test archive outside Nix, in `build/rustlib`
  (`lib/`, `include/`, `nix-support/native-static-libs`). In Nix:
  `logos-blockchain-c-static` (release) and `logos-blockchain-c-static-test`
  (LTO off, with the `lcn-test-hooks` feature).
- `nimble kit`: `generated/` again, with `LCN_GEN` naming `lcn-gen`.
- `nimble lib`: the module library, orc, release, with `LBM_LIB` naming the
  release archive's directory.

`-d:lbmLib=<dir>` names the archive's directory; the link line takes the
system libraries from its `nix-support/native-static-libs` (or
`-d:lbmNativeLibs`). On Linux the link adds `-z noexecstack` (spike F1).

## Tests

`nimble test`, or one suite: `nim c -r --mm:<orc|refc> [-d:release] tests/<suite>.nim`.
The module has no `nimble.lock` until the SDK is a package (N-3.4), so nimble
takes the `requires` from core's installed packages:
`nimble --offline --nimbleDir:$LCN_CORE/nimbledeps test`. In Nix, each suite
and memory manager is a check (`blockchain-module-<suite>-<orc|refc|orcrelease>`).

| Variable | What |
|---|---|
| `LCN_CORE` | the logos-core-nim checkout |
| `LBM_LIB_TEST` | the test archive's directory (with `lcn-test-hooks`) |
| `LBM_LIB` | the release archive's directory, for T1 (or `LBM_ARTIFACT`, a built library) |
| `LCN_GEN` | `lcn-gen`, for T2 (default `$LCN_CORE/build/tools/lcn-gen`) |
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
  T6 `test_devnet`, T7 `test_threads`, T8 `test_failure`, T11 `test_ports`,
  and `test_units`.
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
