## T9 (tier5-plans/stepN-3-plan.md §6): the supported placement. An orc logosd
## realizes the module `hosted_dynamic` in a Module Host (`process`; G421),
## with `logos-core-nim.host-ambient` in `permissions.initial`, a 5 s bootstrap
## period, and a session directory short enough for the provider's endpoint
## (`run/ep/<8 hex>/logos_blockchain_module.sock`) to fit `sun_path` (core's
## `tests/support/shortdir`; G58 as amended). Every `logosctl` reply is bounded
## by its `--timeout`, scaled for a loaded host.
##
## - `module start`, `module wait`, `call … cryptarchia_info`,
##   `subscribe … chain_progress --count 3` and `describe`, and the same read
##   through the views of v1 and v2, which v3 extends;
## - without host-ambient the start is refused `NOT_AUTHORISED`;
## - T8's failure path ends in `error`, and the orchestrator's restart policy
##   brings the instance back `ready`: SIGINT to the Module Host, which the
##   library's `SystemSig` service took at the start (the owner's (b) of
##   2026-11-22), shuts the library down for real, no hook;
## - over five stops, `logosctl module stop` ends each Module Host and the
##   instance is `unloaded`, never `error`. Threads left running at the
##   library's release would show there, in the supported placement.
##
## logosd, logosctl, the Module Host and `lcn_call` are core's test builds
## (`tests/support`, built in `LCN_CORE` with this suite's memory manager and
## mode; `LCN_LOGOSD`, `LCN_LOGOSCTL`, `LCN_TEST_MODULE_HOST` and
## `LCN_CALL_LIBRARY` may name prebuilt ones). Under refc the case skips: a
## refc logosd refuses the routes of a contract that marks a payload (G277),
## and the packaged logosd and host are orc builds.
##
## [IMPL] Each case's directory (`newCase`: the session, the node's state,
## logosd's logs; about 0.8 GB) goes when the case passes and stays when it
## fails, its path on standard error: the rule of core's `shortdir` since
## `ca1dda5`, which the core this suite builds against predates. A crash or a
## kill leaves it, `lbh<n>-<pid>`, for a manual clean-up.

import std/[json, monotimes, os, posix, strutils, times]
import unittest2
import logos_sdk_common/base/hex
import logos_sdk_common/crypto/blake3
import logos_sdk_common/iface/accept
import logos_sdk_common/contracts/rc_types
import logos_sdk/testing/kitbuild
import logos_daemon/[config, daemon_config_types, session, sessioninit]
from logos_core/authority/scopes import encode, sortSet
from logos_sdk_common/commitment/construct import buildSchema, pinnedContext
from logos_sdk_common/commitment/schema import SchemaModel, declarationRoot, find
from logos_core/permissions import HostAmbient, HostAmbientConstraints
import support/[clibuild, daemonbuild, daemonproc]
import logos_core/testing/[modulehostbuild, shortdir, slowdown]
import support/[lbtest, testhelpers]

const
  Hosted = "blockchain-1" ## the instance, and its state assignment
  ReplyMs = 120_000 * Slow
    ## [IMPL] each `logosctl` reply's `--timeout`: a start's `_init` on a
    ## loaded host, well under `startup_deadline_ms`' default 120 s times Slow
  RunMs = ReplyMs + 30_000 ## how long a `logosctl` run may take in all
  EventsMs = 180_000 * Slow
    ## three blocks after the 5 s bootstrap period: T6 waits 120 s for ten
  RetryMs = 3_000 ## the restart policy's first delay: long enough to see `error` first
  ShutdownGraceMs = 20_000 ## the node profile's `shutdown_grace_ms` (G423)
  StopMs = 3 * ShutdownGraceMs * Slow ## how long logosd's own exit may take
  SanitizerEnv =
    ["ASAN_OPTIONS", "LSAN_OPTIONS", "MSAN_OPTIONS", "TSAN_OPTIONS", "UBSAN_OPTIONS"]
  Unexpected = "the Module Host of " & Hosted & " ended unexpectedly"
    ## logosd's line for a host that ended without its terminal message
  LoweredLine =
    "[blockchain_module] cryptarchia.prolonged_bootstrap_period is 5 s, in place of"

when kitMm == "refc":
  suite "T9 hosted":
    test "skipped: a refc logosd refuses a contract that marks a payload (G277)":
      skip()
else:
  proc digestOfFile(path: string): seq[byte] =
    var h: Blake3Hasher
    h.init()
    let bytes = readFile(path)
    h.update(bytes.toOpenArrayByte(0, bytes.high))
    @(h.finish())

  # Core's programs first: `buildModule` sets `LCN_KIT_SWITCHES` for the
  # module's build, which `lcn_call`'s build would read too.
  let
    cliArt = cliArtifact()
    dExe = logosdProgram()
    ctlExe = logosctlProgram()
    hostExe = moduleHostProgram()
    lib = buildModule()
    metricsSourceText = readFile(
      getEnv("LCN_SDK_COMMON") / "logos_sdk_common" / "contracts" /
        "lcn_metrics_source.cddl"
    )
    metricsSourceRoot =
      @(acceptContractSet(metricsSourceText).expect("lcn_metrics_source").primary.root)
    publicReadText = readFile(moduleDir / "contracts" / "blockchain_public_read.cddl")
    publicSendText = readFile(moduleDir / "contracts" / "blockchain_public_send.cddl")
    publicReadRoot =
      @(acceptContractSet(publicReadText).expect("the public reads").primary.root)
    publicSendRoot =
      @(acceptContractSet(publicSendText).expect("the public sending").primary.root)
    contractRoot = @(
      acceptContractSet(
        readFile(moduleDir / "blockchain_module.cddl"),
        [metricsSourceText, publicReadText, publicSendText],
      )
      .expect("the blockchain_module contract set").primary.root
    ) ## recomputed from the contract's text (pins as data)
    v1Root = @(
      acceptContractSet(readFile(moduleDir / "contracts" / "v1.cddl"))
      .expect("contract v1").primary.root
    )
    v2Root = @(
      acceptContractSet(readFile(moduleDir / "contracts" / "v2.cddl"))
      .expect("contract v2").primary.root
    )
    v3Root = @(
      acceptContractSet(
        readFile(moduleDir / "contracts" / "v3.cddl"), [metricsSourceText]
      )
      .expect("contract v3").primary.root
    ) ## [G469, G393] v4 extends all three, so the record names them under `extends`
    interfaceRoots = @[metricsSourceRoot, publicReadRoot, publicSendRoot]
    keystore = devnetKeystore(loadModule(lib).firstKeystore())
      ## the devnet keystore, from a keystore the library generated in this
      ## process (T6): the node then holds the standalone deployment's stake

  var
    cases = 0
    caseDirs: seq[string] ## the current case's directories, ended by the teardown

  proc endCaseDirs(failed: bool) =
    ## The teardown's last statement, once logosd and its hosts are gone:
    ## removes the case's directories, or keeps them when it `failed`.
    for d in caseDirs:
      if failed:
        stderr.writeLine("kept for diagnosis: " & d)
      else:
        try:
          removeDir(d)
        except OSError as e:
          stderr.writeLine("cannot remove " & d & ": " & e.msg)
    caseDirs = @[]

  type Case = object
    dir: string ## the case's directory: the session is `dir/s`
    s: Session
    config: BlockchainConfigRoot

  proc newCase(): Case =
    inc cases
    result.dir = makeShortBase(
      "lbh" & $cases, deepest = "/s/run/ep/12345678/logos_blockchain_module.sock"
    )
    caseDirs.add result.dir
    result.s = Session(dir: result.dir / "s")
    result.config = testConfig()
    loopbackOnly(result.config).expect("T9's configuration on loopback")

  proc stateOf(c: Case): string =
    ## The instance's state directory (DAEMON.md §2; G143).
    c.s.modulesDir / Hosted

  proc ctl(c: Case, args: varargs[string]): Ran =
    let r = runOnce(
      ctlExe,
      @["--session-dir", c.s.dir, "--json", "--timeout", $ReplyMs] & @args,
      c.dir,
      timeoutMs = RunMs,
    )
    checkpoint(
      "logosctl " & args.join(" ") & ": " & $r.code & "\n" & r.stdout & r.stderr
    )
    r

  proc parsed(r: Ran): JsonNode =
    try:
      parseJson(r.stdout)
    except CatchableError:
      newJNull()

  proc entry(c: Case): JsonNode =
    ## The instance's `module ls` entry; null when it is not listed.
    let r = runOnce(
      ctlExe,
      ["--session-dir", c.s.dir, "--json", "--timeout", $ReplyMs, "module", "ls"],
      c.dir,
      timeoutMs = RunMs,
    )
    result = newJNull()
    if r.code == 0:
      for m in r.parsed{"result", "modules"}.getElems:
        if m{"instance"}.getStr == Hosted:
          return m

  proc state(c: Case): string =
    c.entry(){"state"}.getStr

  proc settlesAt(c: Case, want: string, ms = ReplyMs): bool =
    ## Whether the instance's state is `want` within `ms`, polled.
    let until = getMonoTime() + initDuration(milliseconds = ms)
    var seen = c.state
    while seen != want and getMonoTime() < until:
      sleep(50)
      seen = c.state
    if seen != want:
      checkpoint(Hosted & " is " & seen & ", not " & want)
    seen == want

  proc cliHostPids(log: string): seq[int] =
    ## The pids of `lcn_call`'s Module Hosts: logosd starts `lcn_call` in a
    ## host of the same program at the first `logosctl call`, and logs that
    ## host's lines as `logosd[<its pid>]: info: lcn_call: …`.
    for line in log.splitLines:
      if line.startsWith("logosd[") and "]: info: lcn_call: " in line:
        try:
          let pid = parseInt(line["logosd[".len ..< line.find(']')])
          if pid notin result:
            result.add(pid)
        except ValueError:
          discard

  proc moduleHosts(d: Child): seq[int] =
    ## The live Module Hosts that are not `lcn_call`'s: the blockchain
    ## module's.
    let cli = cliHostPids(d.errText)
    for pid in hostPids(hostExe):
      if pid notin cli:
        result.add(pid)

  proc gone(pids: proc(): seq[int], ms = 10_000 * Slow): bool =
    ## `pids` is empty within `ms`, polled; what is left is shown.
    let until = getMonoTime() + initDuration(milliseconds = ms)
    while pids().len > 0:
      if getMonoTime() >= until:
        for pid in pids():
          var detail = ""
          when defined(linux):
            try:
              detail = ": " & readFile("/proc/" & $pid & "/stat")
            except IOError:
              discard
          checkpoint("a Module Host is left: pid " & $pid & detail)
        return false
      sleep(20)
    true

  proc hostsGone(): bool =
    ## No Module Host of this build is left at all.
    gone(
      proc(): seq[int] =
        hostPids(hostExe)
    )

  proc moduleHostGone(d: Child): bool =
    gone(
      proc(): seq[int] =
        d.moduleHosts
    )

  proc hostGone(pid: int): bool =
    ## The Module Host `pid` has ended (another may have started since).
    gone(
      proc(): seq[int] =
        (if pid in hostPids(hostExe): @[pid] else: @[])
    )

  proc providerAccess(
      instance: string,
      actions: seq[LcnApAction],
      roots = @[contractRoot, v3Root, v2Root, v1Root] & interfaceRoots,
  ): LcnApRule =
    ## `actions` on each of `roots`: v4's, those it extends, its interfaces'.
    ## The Runtime describes a provider only if every one of its contracts may
    ## be discovered (RUNTIME l.428), and a name sits in the same policy class
    ## under every root (README, "Policy classes").
    var scopes: seq[LcnApScope]
    for root in roots:
      scopes.add LcnApScope(
        kind: LcnApScopeKind.lcn_Ap_provider_access,
        arm_lcn_Ap_provider_access: LcnApProviderAccess(
          contract: LcnApProviderAccessContractChoice(
            kind: LcnApProviderAccessContractChoiceKind.logos_Schema_commitment,
            arm_logos_Schema_commitment: SchemaCommitment(schema_root: root),
          ),
          actions: actions,
        ),
      )
    LcnApRule(
      kind: LcnApRuleKind.lcn_Ap_allow,
      arm_lcn_Ap_allow: LcnApAllow(
        subject: LcnApSubject(instances: Opt.some(@[instance])), scopes: scopes
      ),
    )

  proc declaration(): seq[byte] =
    ## [SPEC CONFIGURATION §2] The instance's `configuration_declaration`: the
    ## schema binding of `blockchain_config.cddl`, its roots recomputed from
    ## the text; no package default, no live reconfiguration (a new value
    ## takes effect at the next start).
    encode(
      LogosNSModuleConfigurationConfigurationDeclaration(
        schema: LogosNSModuleConfigurationSchemaBinding(
          document: readFile(moduleDir / "blockchain_config.cddl"),
          root: "blockchain_config.root",
          schema_commitment: configurationCommitment(),
        )
      )
    )
      .expect("the configuration declaration encodes")

  proc classRoots(class, version: string): (seq[LcnApDecl], seq[LcnApDecl]) =
    ## [README "Policy classes"] The roots of one class's methods and events
    ## under one contract, as the generator resolves them: the declaration
    ## the contract's schema finds by each name, from `policy-classes.json`.
    let file = moduleDir / "policy-classes.json"
    let doc = parseJson(readFile(file))
    let text = readFile(moduleDir / doc["contracts"][version].getStr)
    let schema: SchemaModel =
      if version == "v3":
        acceptContractSet(text, [metricsSourceText]).expect(version).primary.model
      else:
        buildSchema(text, pinnedContext()).expect(version)
    var methods, events: seq[LcnApDecl]
    for e in doc["classes"].items:
      if e["class"].getStr != class or e["contract"].getStr != version:
        continue
      for (member, into) in [("methods", addr methods), ("events", addr events)]:
        for n in e[member].items:
          let d = schema.find(n.getStr).expect(n.getStr)
          into[].add LcnApDecl(
            kind: LcnApDeclKind.Bstr, arm_Bstr: @(declarationRoot(schema, d))
          )
    sortSet(methods)
    sortSet(events)
    (methods, events)

  proc classAccess(instance: string, classes: seq[string]): seq[LcnApRule] =
    ## The scopes the README's generator builds for a subject holding
    ## `classes`: per contract, `discover` with no access; a call scope
    ## (establish-route, renew-route, call) whose access names the union's
    ## methods only; and, when the union has events, a subscription scope
    ## (establish-route, renew-route, subscribe-event) naming its events only.
    ## One list per scope: a route that leaves a list out asks for all of it,
    ## which a scope limiting that list does not contain (CA §2.7,
    ## `listCovers`), and `lcn_call`'s call route names its method only.
    proc limited(
        instance: string, root: seq[byte], actions: seq[LcnApActionKind], a: LcnApAccess
    ): LcnApRule =
      var acts: seq[LcnApAction]
      for k in actions:
        acts.add LcnApAction(kind: k)
      sortSet(acts)
      result = providerAccess(instance, acts, @[root])
      result.arm_lcn_Ap_allow.scopes[0].arm_lcn_Ap_provider_access.access = Opt.some(a)

    for (version, root) in [("v3", v3Root), ("v2", v2Root), ("v1", v1Root)]:
      var methods, events: seq[LcnApDecl]
      for cls in classes:
        let (m, e) = classRoots(cls, version)
        methods.add m
        events.add e
      sortSet(methods)
      sortSet(events)
      if methods.len == 0 and events.len == 0:
        continue
      result.add providerAccess(
        instance, @[LcnApAction(kind: LcnApActionKind.Discover)], @[root]
      )
      type A = LcnApActionKind
      if methods.len > 0:
        result.add limited(
          instance,
          root,
          @[A.Establish_route, A.Renew_route, A.Call],
          LcnApAccess(methods: Opt.some(methods)),
        )
      if events.len > 0:
        result.add limited(
          instance,
          root,
          @[A.Establish_route, A.Renew_route, A.Subscribe_event],
          LcnApAccess(subscribe_events: Opt.some(events)),
        )
    # v4 has no class of its own: `discover` only, as on the interfaces.
    result.add providerAccess(
      instance,
      @[LcnApAction(kind: LcnApActionKind.Discover)],
      @[contractRoot] & interfaceRoots,
    )

  proc daemonConfig(
      c: Case, ambient: bool, hostEnv: bool, classes: seq[string] = @[]
  ): LcnDaemonConfig =
    ## [DAEMON.md §3, §7a] The default configuration with the module as an
    ## operator instance (`process_hosted_dynamic`, not started), its
    ## configuration provisioned, its state assignment, its permission
    ## settings (host-ambient, or none), `lcn_call` granted its provider
    ## actions and the module its own `publish-event`, and a restart policy.
    result = defaultDaemonConfig("assigned-by-init")
    result.runtime.module_host = Opt.some(hostExe)
    # [I133] Without `hostEnv`, no list at all: the host's environment is empty.
    if hostEnv:
      result.runtime.module_host_env = Opt.some(@SanitizerEnv)
    result.runtime.shutdown_grace_ms = Opt.some(uint32(ShutdownGraceMs * Slow))
    when Slow > 1:
      result.runtime.stop_deadline_ms = Opt.some(uint32(10_000 * Slow))
    result.modules = Opt.some(
      @[
        LcnAppModule(
          instance: Hosted,
          module: moduleName,
          primary_contract: Opt.some(SchemaCommitment(schema_root: contractRoot)),
          implements: Opt.some(interfaceRoots.mapIt(SchemaCommitment(schema_root: it))),
          extends: Opt.some(
            @[
              SchemaCommitment(schema_root: v1Root),
              SchemaCommitment(schema_root: v2Root),
              SchemaCommitment(schema_root: v3Root),
            ]
          ),
          implementation: LcnAppImplementation(
            kind: LcnAppImplementationKind.Process_hosted_dynamic,
            arm_Process_hosted_dynamic: LcnAppImplementationARProcessHostedDynamicMap(
              artifact:
                LcnAppArtifact(id: moduleName, local_path: lib, hash: digestOfFile(lib))
            ),
          ),
          configuration: Opt.some(declaration()),
          provisioned_configuration:
            Opt.some(encode(c.config).expect("the configuration encodes")),
          state_assignment: Opt.some(Hosted),
        )
      ]
    )
    # [G110, plan §3.10] The module's own entry: host-ambient, as the node
    # profile has it, or nothing.
    result.permissions = Opt.some(
      LcnDcPermissions(
        initial: Opt.some(
          @[
            LcnAppInitialSettings(
              module: moduleName,
              permissions:
                if ambient:
                  @[
                    LcnAppPermissionSetting(
                      permission: HostAmbient, constraints: HostAmbientConstraints
                    )
                  ]
                else:
                  @[],
            )
          ]
        )
      )
    )
    var actions = @[
      LcnApAction(kind: LcnApActionKind.Discover),
      LcnApAction(kind: LcnApActionKind.Establish_route),
      LcnApAction(kind: LcnApActionKind.Renew_route),
      LcnApAction(kind: LcnApActionKind.Call),
      LcnApAction(kind: LcnApActionKind.Subscribe_event),
    ]
    sortSet(actions)
    # With `classes`, `lcn_call` holds those classes only (T9's class case).
    let cliRules =
      if classes.len == 0:
        @[providerAccess(CliInstance, actions)]
      else:
        classAccess(CliInstance, classes)
    result.policy.arm_Capability_authority.rules =
      cliRules &
      @[
        # [SPEC CA l.244-247] A delivery needs the provider's own
        # `publish-event` as well as the subscriber's `subscribe-event`.
        providerAccess(
          Hosted,
          @[LcnApAction(kind: LcnApActionKind.Publish_event)],
          @[contractRoot, v3Root, v2Root, v1Root, publicReadRoot],
        )
      ]
    sortSet(result.policy.arm_Capability_authority.rules)
    result.orchestration = Opt.some(
      LcnDcOrchestration(
        restart: Opt.some(
          LcnDcRestart(
            kind: LcnDcRestartKind.Backoff,
            arm_Backoff: LcnDcRestartARBackoffMap(
              initial_delay_ms: RetryMs,
              max_delay_ms: 4 * RetryMs,
              multiplier: 2,
              stable_ms: 10_000,
            ),
          )
        )
      )
    )
    result.cli = Opt.some(LcnDcCli(artifact: Opt.some(cliArt)))

  proc initCase(
      c: Case, ambient = true, hostEnv = true, classes: seq[string] = @[]
  ): Ran =
    ## `logosctl init` with the case's configuration; then the state directory
    ## (0700) with the devnet keystore (0600) and the module's test hooks (a
    ## 300 ms watchdog), before the first start.
    let path = c.dir / "config.cbor"
    writeFile(
      path,
      cast[string](c.daemonConfig(ambient, hostEnv, classes).encode.expect(
        "the daemon-config"
      )),
    )
    result = c.ctl("init", "--config", "@" & path)
    if result.code != 0:
      return
    for dir in [c.s.stateDir, c.s.modulesDir, c.stateOf]:
      if not dirExists(dir):
        createDir(dir)
      doAssert posix.chmod(cstring(dir), 0o700) == 0
    writeMode(c.stateOf / "keystore.yaml", keystore, 0o600)
    writeMode(c.stateOf / "lcn-test-hooks", "watchdog_ms=300\n", 0o600)

  proc launch(c: Case, env: openArray[(string, string)] = []): Child =
    result = spawnChild(dExe, ["--session-dir", c.s.dir], c.dir, "logosd", env)
    let until = getMonoTime() + initDuration(milliseconds = ReplyMs)
    while result.alive and getMonoTime() < until:
      # The socket's file is not a regular file, so the check is `status`.
      if runOnce(
        ctlExe,
        ["--session-dir", c.s.dir, "--timeout", "2000", "status"],
        c.dir,
        timeoutMs = 10_000,
      ).code == 0:
        return
      sleep(100)
    checkpoint("logosd did not answer:\n" & result.errText)
    fail()

  proc stopped(d: Child): int =
    result = stopChild(d, StopMs)
    if result != 0:
      checkpoint("logosd stderr:\n" & d.errText)

  proc startHosted(c: Case): bool =
    ## `module start`, then `module wait` for `ready`: the host's pid differs
    ## from logosd's, and the module wrote a loopback configuration.
    if c.ctl("module", "start", moduleName, "--instance", Hosted).code != 0:
      return false
    if c.ctl("module", "wait", moduleName, "--instance", Hosted, "--state", "ready").code !=
        0:
      return false
    renderedLoopbackOnly(readFile(c.stateOf / "run" / "user_config.yaml")).isOk

  proc stopHosted(c: Case, d: Child): bool =
    ## `module stop` (it answers `stopping`), then `module wait` for
    ## `unloaded`: no failure, and its Module Host gone.
    if c.ctl("module", "stop", moduleName, "--instance", Hosted).code != 0:
      return false
    if c.ctl("module", "wait", moduleName, "--instance", Hosted, "--state", "unloaded").code !=
        0:
      return false
    let e = c.entry()
    checkpoint("after the stop: " & $e)
    let failure = e{"failure"}
    e{"state"}.getStr == "unloaded" and (failure.isNil or failure.kind == JNull) and
      d.moduleHostGone

  suite "T9 hosted":
    teardown:
      killAll()
      endCaseDirs(testStatusIMPL == TestStatus.FAILED)

    test "[G421] the module in a Module Host under logosd: start, call, events, describe; T8's failure, then the restart policy; five stops, each unloaded":
      let c = newCase()
      check c.initCase().code == 0
      let d = c.launch()
      # Start: placed in a Module Host, not in logosd.
      check c.startHosted()
      let hosts = d.moduleHosts
      check hosts.len == 1
      if hosts.len == 1:
        check hosts[0] != int(d.pid)
      check fileMode(c.stateOf / "keystore.yaml") == 0o600
      # A call through lcn_call.
      let info = c.ctl("call", moduleName, "cryptarchia_info")
      check info.code == 0
      let res = info.parsed{"result"}
      check res{"status"}.getStr == "ok"
      check res{"mode"}.getStr in ["bootstrapping", "online", "other"]
      # Three chain_progress events, with rising slots.
      let sub = runOnce(
        ctlExe,
        [
          "--session-dir",
          c.s.dir,
          "--json",
          "--timeout",
          $ReplyMs,
          "subscribe",
          moduleName,
          "chain_progress",
          "--count",
          "3",
        ],
        c.dir,
        timeoutMs = EventsMs,
      )
      checkpoint("subscribe: " & $sub.code & "\n" & sub.stdout & sub.stderr)
      check sub.code == 0
      var slots: seq[int]
      for line in sub.stdout.splitLines:
        if line.strip.len == 0:
          continue
        try:
          let j = parseJson(line)
          check j{"event"}.getStr == "blockchain.chain_progress_event"
          slots.add(j{"data", "slot"}.getInt)
        except CatchableError:
          checkpoint("not JSON: " & line)
          fail()
      check slots.len == 3
      for i in 1 ..< slots.len:
        check slots[i] > slots[i - 1]
      # The contract, as discovery shows it.
      let described = c.ctl("describe", moduleName)
      check described.code == 0
      for name in ["cryptarchia_info", "node_info", "network_info", "chain_progress"]:
        check name in described.stdout
      # [G469] v1 and v2 stay exact contract views of the provider: a call and
      # the description through each, with that contract's methods only.
      check "pow_start_mining" in described.stdout
      # [G469] So does v3, whose methods are v4's.
      let third = c.ctl("call", moduleName, "node_info", "--contract", toHex(v3Root))
      check third.code == 0 and third.parsed{"result", "status"}.getStr == "ok"
      # The public interfaces, each on its own root: terms to read, and nothing
      # to send, since this configuration sets no `public_send`.
      let terms = c.ctl(
        "call", moduleName, "transaction_terms", "--contract", toHex(publicReadRoot)
      )
      check terms.code == 0 and terms.parsed{"result", "status"}.getStr == "ok"
      let offer =
        c.ctl("call", moduleName, "send_terms", "--contract", toHex(publicSendRoot))
      check offer.code == 0 and offer.parsed{"result", "kinds"}.len == 0
      let moved = runOnce(
        ctlExe,
        [
          "--session-dir",
          c.s.dir,
          "--json",
          "--timeout",
          $ReplyMs,
          "subscribe",
          moduleName,
          "chain_moved",
          "--contract",
          toHex(publicReadRoot),
          "--count",
          "1",
        ],
        c.dir,
        timeoutMs = EventsMs,
      )
      checkpoint("subscribe: " & $moved.code & "\n" & moved.stdout & moved.stderr)
      check moved.code == 0
      for root in [v1Root, v2Root]:
        let view = toHex(root)
        check view in described.stdout
        let older = c.ctl("call", moduleName, "cryptarchia_info", "--contract", view)
        check older.code == 0 and older.parsed{"result", "status"}.getStr == "ok"
        let seen = c.ctl("describe", moduleName, "--contract", view)
        check seen.code == 0
        check "cryptarchia_info" in seen.stdout
        check "pow_start_mining" notin seen.stdout
      # The module's standard error reaches logosd's log (G146): its one line
      # about the configured bootstrap period.
      check LoweredLine in d.errText
      # [N-5.3] A key method through lcn_call (the keys class): it answers at
      # once, for the next start, and the keystore stays 0600; the restart
      # below starts on the new keystore.
      let made =
        c.ctl("call", moduleName, "generate_key", "title=T9Key", "key_type=ed25519")
      check made.code == 0
      check made.parsed{"result", "status"}.getStr == "ok"
      check made.parsed{"result", "applies"}.getStr == "next-start"
      check made.parsed{"result", "title"}.getStr == "T9Key"
      check fileMode(c.stateOf / "keystore.yaml") == 0o600
      check "  T9Key: " in readFile(c.stateOf / "keystore.yaml")

      # T8's failure path: SIGINT to the Module Host, whose SystemSig shuts
      # the library down; the module reports its failure and the instance is
      # `error`, its host released.
      check hosts.len == 1
      if hosts.len == 1:
        check posix.kill(Pid(hosts[0]), SIGINT) == 0
      let settledErr = c.settlesAt("error", ms = 60_000 * Slow)
      if not settledErr:
        checkpoint("logosd stderr on failure:\n" & d.errText)
      check settledErr
      let failed = c.entry()
      checkpoint("in error: " & $failed)
      check failed{"failure"}.getStr == "reported-by-module"
      check failed{"reason"}.getStr.startsWith(
        "the blockchain node stopped by itself: "
      )
      # Its host ended with the release (the restart policy may already have
      # started the next one).
      if hosts.len == 1:
        check hostGone(hosts[0])
      # The restart policy recovers it: `ready` again, and it answers.
      let until = getMonoTime() + initDuration(milliseconds = ReplyMs)
      while c.state == "error" and getMonoTime() < until:
        sleep(50)
      check c.ctl(
        "module", "wait", moduleName, "--instance", Hosted, "--state", "ready"
      ).code == 0
      let again = c.ctl("call", moduleName, "cryptarchia_info")
      check again.code == 0 and again.parsed{"result", "status"}.getStr == "ok"
      let recovered = d.moduleHosts
      check recovered.len == 1 and recovered != hosts

      # Five stops (the plan's condition (d), planning's ruling (a)): each
      # Module Host ends orderly (its terminal lane-0 message read, released
      # by the Runtime). What is observable is asserted: the instance reaches
      # `unloaded` with no failure, never `error` (`module wait` exits 4 on an
      # `error` it sees, and an `error` leaves its failure in the entry);
      # logosd logs no "ended unexpectedly"; no Module Host is left;
      # logosd exits 0. The host's exit status is recorded only inside the
      # Runtime (`HostEnd.status`, core's `runtime/hostsup.nim` l.89-100), so
      # T9 cannot see it.
      for round in 1 .. 5:
        checkpoint("stop " & $round)
        check c.stopHosted(d)
        check Unexpected notin d.errText
        if round < 5:
          check c.startHosted()
      check d.stopped == 0
      check hostsGone()
      check Unexpected notin d.errText

    test "[I133] logosd's own environment holds every library name, malformed, and no module_host_env is configured: the hosted module starts, answers and stops":
      let c = newCase()
      check c.initCase(hostEnv = false).code == 0
      var env: seq[(string, string)]
      for name in libraryEnvNames:
        env.add (name, "not-a-value")
      let d = c.launch(env)
      check c.startHosted()
      let info = c.ctl("call", moduleName, "cryptarchia_info")
      check info.code == 0 and info.parsed{"result", "status"}.getStr == "ok"
      let deployment = c.ctl("call", moduleName, "deployment_info")
      checkpoint("deployment_info: " & deployment.stdout & deployment.stderr)
      check deployment.code == 0 and deployment.parsed{"result", "status"}.getStr == "ok"
      check c.stopHosted(d)
      check d.stopped == 0
      check hostsGone()
      check Unexpected notin d.errText

    test "[N-5.2] lcn_call holding chain-read only: a chain read and its event answer; a wallet read, two spends and a key method are refused NOT_AUTHORISED":
      let c = newCase()
      check c.initCase(classes = @["chain-read"]).code == 0
      let d = c.launch()
      check c.startHosted()
      # The classes are of the frozen contracts: a call names one of them.
      # Without `--contract` it goes to v4's root, on which nothing is granted.
      let view = toHex(v3Root)
      let info = c.ctl("call", moduleName, "cryptarchia_info", "--contract", view)
      checkpoint("cryptarchia_info: " & $info.code & " " & info.stdout & info.stderr)
      check info.code == 0 and info.parsed{"result", "status"}.getStr == "ok"
      let bare = c.ctl("call", moduleName, "cryptarchia_info")
      check bare.code == 4 and "NOT_AUTHORISED" in bare.stdout & bare.stderr
      # chain-read's event, through its subscription scope.
      let sub = runOnce(
        ctlExe,
        [
          "--session-dir",
          c.s.dir,
          "--json",
          "--timeout",
          $ReplyMs,
          "subscribe",
          moduleName,
          "chain_progress",
          "--contract",
          view,
          "--count",
          "1",
        ],
        c.dir,
        timeoutMs = EventsMs,
      )
      checkpoint("subscribe: " & $sub.code & "\n" & sub.stdout & sub.stderr)
      check sub.code == 0
      let id = "request_id=" & "00112233445566778899aabbccddeeff"
      for args in [
        @["call", moduleName, "known_addresses"],
        @["call", moduleName, "spend_status", id],
        @["call", moduleName, "leader_claim", id],
        @["call", moduleName, "generate_key", "title=T9Key", "key_type=zk"],
      ]:
        let r = c.ctl(args & @["--contract", view])
        check r.code == 4
        check "NOT_AUTHORISED" in r.stdout & r.stderr
      check c.stopHosted(d)
      check d.stopped == 0
      check hostsGone()
      check Unexpected notin d.errText

    test "[G110] [plan §3.10] without host-ambient in its permission settings, the hosted start is refused NOT_AUTHORISED and no Module Host runs":
      let c = newCase()
      check c.initCase(ambient = false).code == 0
      let d = c.launch()
      let r = c.ctl("module", "start", moduleName, "--instance", Hosted)
      check r.code == 4
      check "NOT_AUTHORISED" in r.stdout & r.stderr
      let e = c.entry()
      checkpoint("refused: " & $e)
      check e{"state"}.getStr == "unloaded"
      check "authority-denied" in $e{"failure"}
      check hostPids(hostExe).len == 0
      check not fileExists(c.stateOf / "run" / "user_config.yaml")
      check d.stopped == 0
