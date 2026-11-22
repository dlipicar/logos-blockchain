## The blockchain module: a Logos blockchain node as a Logos Core module, through
## logos-core-nim's confined, configured kit with the asynchronous API
## (tier5-plans/stepN-3-plan.md §3; DECISIONS G419-G424).
##
## Threads (§3.5, G420): every entry below runs on the kit's module thread.
## The library's blocking calls run on the glue's workers (`lbglue.c`), each a
## job the handler awaits; workers and the library's own threads reach this
## thread only through the kit's poster, with an id as the payload.
##
## Life (§3.6, G423): `initModule` starts the inner node and `destroyModule`
## stops it; the module has no `start`, `stop` or `generate_user_config`. An
## inner node that stops by itself makes every method answer `unavailable`
## with `node-stopped`, and the module reports one failure to the Runtime.
##
## Placement (§3.7, G421): `hosted_dynamic` with placement `process` only. The
## module cannot see its placement, so it does not check it. [IMPL] It relies
## on owning its process for one thing: while the node runs, the process works
## in `<state_dir>/prover/`, where rapidsnark's Linux logger writes
## `MyLogFile.log`, which the watchdog keeps under a bound.

{.push raises: [], gcsafe.}

import std/[atomics, json, os, strutils, tables]
import logos_sdk/kit/rcclient
import ./generated/blockchain_module_kit
import ./[deployment, digest, events, keystore, lbffi, userconfig]

when defined(lcnTestHooks):
  import logos_sdk/base/testhooks
  testHooksMarker("blockchain_module")

const
  watchdogInterval = 5_000 ## [IMPL] ms between liveness checks (§3.5)
  maxReason = 512 ## RUNTIME l.3462-3472; the contract's `reason`
  logPrefix = "[blockchain_module] "
  codeNodeStopped = "node-stopped"
  codeLibraryError = "library-error"
  codeBusy = "busy"

type Node = ref object
  services: ModuleServices
  stateDir, configPath: string
  pending: Table[uint64, Future[JobResult]] ## module thread only
  watch: Future[void]
  watchMs: int
  stopped: bool ## the inner node stopped by itself
  rcCall: LogosAsyncCall ## `report_failure`, once
  rcPrepared: bool
  version, commit, peerId: string
  resubscribes, eventsDropped, eventsPublished: int
  priorDir: string ## the working directory `_init` found; empty once restored
  proverLog: string ## `<state_dir>/prover/MyLogFile.log`
  logBound: int
  logEmptied: int
  logRefused: bool ## the log's refusal is logged once
  when defined(lcnTestHooks):
    stopFile: string
    swapDeployment: string

var
  current {.threadvar.}: Node ## the instance, on its module thread
  reportOutcome: Atomic[int] ## `report_failure`'s completion code, -1 before it

proc log(s: string) =
  try:
    stderr.writeLine(logPrefix & s)
  except IOError:
    discard

func clip(s: string, n = maxReason): string =
  ## At most `n` bytes, cut before a UTF-8 continuation byte.
  if s.len <= n:
    return s
  var at = n
  while at > 0 and (ord(s[at]) and 0xC0) == 0x80:
    dec at
  s[0 ..< at]

proc libraryText(r: JobResult): string =
  r.message

# Jobs ------------------------------------------------------------------------------

proc onDone(payload: pointer) {.cdecl, gcsafe, raises: [].} =
  ## Posted by a worker; runs on the module thread. The glue's closed mark is
  ## tested first, inside `lbgTake`.
  let id = cast[uint64](payload)
  var r: LbgResult
  if lbgTake(id, addr r) != 1:
    return
  {.cast(gcsafe).}:
    let m = current
    if m.isNil:
      return
    var f: Future[JobResult]
    if m.pending.pop(id, f) and not f.finished():
      f.complete(r.toJobResult)

proc run(
    m: Node, kind: cint, text = "", text2 = "", threads = 0'u16
): Future[Result[JobResult, InvocationFailure]] {.async: (raises: []).} =
  ## One library call on a worker. A cancelled caller leaves its job to the
  ## glue: removed while queued, abandoned while running (§3.5).
  let id = lbgSubmit(
    kind,
    (if text.len > 0: cstring(text) else: nil),
    (if text2.len > 0: cstring(text2) else: nil),
    threads,
  )
  if id == 0:
    return err(failure(ecNotReady, codeBusy))
  let f = newFuture[JobResult]("blockchain job")
  m.pending[id] = f
  try:
    return ok(await f)
  except CancelledError:
    m.pending.del(id)
    lbgCancel(id)
    return err(failure(ecCancelled, "cancelled"))
  except CatchableError as e:
    m.pending.del(id)
    lbgCancel(id)
    return err(moduleError(e.msg))

# Failure of the inner node (§3.6) -----------------------------------------------------

proc rcComplete(
    userData: pointer,
    result: LogosResult,
    responseCbor: ptr UncheckedArray[uint8],
    responseCborLen: csize_t,
    owner: LogosResponseOwner,
) {.cdecl, gcsafe, raises: [].} =
  ## On a Runtime thread: the outcome is kept, the response released.
  ## [G339] That thread registers with this library's Nim runtime before it
  ## allocates: under orc this sets up the thread's allocator, without which
  ## copying the status's message faults (a Module Host's pool thread that had
  ## run no entry of this library; T8's stub completes the same way).
  callbackEnter()
  var (code, copy) = readCompletion(result, responseCbor, responseCborLen, owner)
  copy.free()
  reportOutcome.store(ord(code))

proc nodeStopped(m: Node, library: string) =
  ## Once: every method answers `node-stopped` from now on, and the Runtime
  ## hears of it through `report_failure` (RUNTIME l.3654; no grant, l.3466).
  if m.stopped:
    return
  m.stopped = true
  let reason = clip("the blockchain node stopped by itself: " & library)
  log(reason)
  let req = LogosNSRuntimeControlReportFailureRequest(reason: Opt.some(reason))
  let prepared =
    prepare(m.services.runtimeControl, "report_failure", req, rcComplete, nil, m.rcCall)
  if prepared.isErr:
    log("report_failure was not prepared: " & $prepared.error)
    return
  m.rcPrepared = true
  submit(m.rcCall)

proc refusal(m: Node, r: JobResult): (string, string) =
  ## The contract's `code` and the module's own `reason` for a refused call;
  ## the library's message goes to the log (§3.6, "Library text").
  if r.code == StatusNodeStopped or r.code == -2:
    m.nodeStopped(r.libraryText)
    (codeNodeStopped, "the node has stopped")
  else:
    log("the library refused a call (" & $r.code & "): " & r.libraryText)
    (codeLibraryError, "the library refused the call")

template unavailableAs(T: typedesc, theCode, theReason: string): untyped =
  T(
    kind: typeof(T().kind).Unavailable,
    arm_Unavailable: typeof(T().arm_Unavailable)(code: theCode, reason: theReason),
  )

# Events --------------------------------------------------------------------------

proc resubscribe(m: Node) {.async: (raises: []).} =
  let r = await m.run(lbgSubscribe)
  if r.isOk and r.get.code != StatusOk:
    discard m.refusal(r.get)

proc onEvent(payload: pointer) {.cdecl, gcsafe, raises: [].} =
  ## Posted by the subscription's callback; runs on the module thread.
  let id = cast[uint64](payload)
  var json: cstring
  var ended: cint
  if lbgTakeEvent(id, addr json, addr ended) != 1:
    return
  {.cast(gcsafe).}:
    let m = current
  if ended != 0:
    # The library ends a lagging consumer's stream; a stopped node's too.
    if not m.isNil and not m.stopped:
      inc m.resubscribes
      log("the block stream ended; subscribing again (" & $m.resubscribes & ")")
      asyncSpawn m.resubscribe()
    return
  let text = $json
  lbgFreeEvent(json)
  if m.isNil:
    return
  let event = parseProcessedBlock(text)
  if event.isErr:
    inc m.eventsDropped
    log("a processed block was dropped (" & $m.eventsDropped & "): " & event.error)
    return
  let published = m.services.publish(event.get)
  if published.isErr:
    inc m.eventsDropped
    log("an event was not published: " & $published.error.code)
  else:
    inc m.eventsPublished

# The watchdog (§3.5) ----------------------------------------------------------------

proc boundProverLog(m: Node) =
  ## [IMPL] rapidsnark's log, emptied in place past its bound (keystore.nim).
  let r = boundLog(m.proverLog, m.logBound)
  if r.isErr:
    if not m.logRefused:
      m.logRefused = true
      log("the prover's log is not bounded: " & r.error)
  elif r.get:
    inc m.logEmptied
    log(
      "the prover's " & proverLogName & " passed " & $m.logBound &
        " bytes and was emptied (" & $m.logEmptied & ")"
    )

proc leaveProverDir(m: Node) =
  ## The working directory `_init` found, again (an in-process host's, or a
  ## test's, after the node is gone).
  if m.priorDir.len > 0:
    try:
      setCurrentDir(m.priorDir)
    except OSError as e:
      log("cannot return to " & m.priorDir & ": " & e.msg)
    m.priorDir = ""

proc watchdog(m: Node) {.async: (raises: [CancelledError]).} =
  while not m.stopped:
    await sleepAsync(chronos.milliseconds(m.watchMs))
    m.boundProverLog()
    when defined(lcnTestHooks):
      if m.stopFile.len > 0 and fileExists(m.stopFile):
        try:
          removeFile(m.stopFile)
        except OSError:
          discard
        let s = await m.run(lbgStopServices)
        if s.isOk:
          log("test hook: services stopped (" & $s.get.code & ")")
    let r = await m.run(lbgCryptarchia)
    if r.isErr and r.error.code == ecCancelled:
      return
    if r.isOk and (r.get.code == StatusNodeStopped or r.get.code == -2):
      m.nodeStopped(r.get.libraryText)

# initModule (§3.6) ------------------------------------------------------------------

proc buildVersion(m: Node) =
  ## `node_info`'s version and commit: the library's own build information.
  let r = getBuildVersionInfo()
  if r.error.code != StatusOk:
    freeOperationStatus(r.error)
    m.version = "unknown"
    return
  let text = $r.value
  discard freeCstring(r.value)
  try:
    let j = parseJson(text)
    m.version = clip(j{"version"}.getStr("unknown"), 64)
    m.commit = clip(j{"commit"}.getStr(""), 64)
  except CatchableError:
    m.version = "unknown"
  if m.version.len == 0:
    m.version = "unknown"

when defined(lcnTestHooks):
  proc readTestHooks(m: Node) =
    ## [D27] `<state_dir>/lcn-test-hooks`, read only by test-hook builds:
    ## `watchdog_ms=<n>`, `network_slow_ms=<n>`, `stop_file=1` (a file
    ## `<state_dir>/lcn-test-stop` then stops the inner node's services at the
    ## next watchdog tick, T8), `swap_deployment=<path>` (with `sha256` set,
    ## that file's bytes replace `deployment.file` after the check, T5),
    ## `prover_log_bound=<n>` (bytes, T20).
    let path = m.stateDir / "lcn-test-hooks"
    if not fileExists(path):
      return
    let text =
      try:
        readFile(path)
      except IOError:
        return
    for raw in text.splitLines:
      let kv = raw.strip.split('=', 1)
      if kv.len != 2:
        continue
      try:
        case kv[0]
        of "watchdog_ms":
          m.watchMs = parseInt(kv[1])
        of "network_slow_ms":
          lbgTestConfigure(uint32(parseInt(kv[1])))
        of "stop_file":
          if kv[1] == "1":
            m.stopFile = m.stateDir / "lcn-test-stop"
        of "swap_deployment":
          m.swapDeployment = kv[1]
        of "prover_log_bound":
          m.logBound = parseInt(kv[1])
        else:
          discard
      except ValueError:
        discard

proc teardown(m: Node) =
  var report: LbgDestroyReport
  lbgDestroy(addr report)
  m.pending.clear()
  m.leaveProverDir()
  current = nil

proc initModule(
    _: type Node, init: ModuleInit, config: BlockchainConfigRoot
): Future[Result[Node, InvocationFailure]] {.async: (raises: []).} =
  type R = Result[Node, InvocationFailure]
  # 1. What the schema cannot say.
  if init.stateDir.isNone or not init.stateDir.get.isAbsolute:
    return R.err(moduleError("the blockchain module needs an absolute state directory"))
  let sd = init.stateDir.get
  let checked = check(config)
  if checked.isErr:
    return R.err(moduleError(clip("configuration: " & checked.error)))
  var deployment = ""
  var pinned = Opt.none(string) ## the checked bytes, with `sha256` set
  if config.deployment.kind ==
      BlockchainConfigRootDeploymentChoiceKind.blockchain_config_Deployment_file:
    let d = config.deployment.arm_blockchain_config_Deployment_file
    deployment = d.file
    if not fileExists(deployment):
      return R.err(
        moduleError(clip("deployment.file is not a readable file: " & deployment))
      )
    if d.sha256.isSome:
      # [G441] Read once and bounded; refused unless self-contained; those
      # bytes hashed (BearSSL), and the library gets a copy of them (step 4).
      let bytes = readBounded(deployment)
      if bytes.isErr:
        return
          R.err(moduleError(clip("deployment.file cannot be read: " & bytes.error)))
      let contained = selfContained(bytes.get)
      if contained.isErr:
        return R.err(
          moduleError(
            clip(
              "deployment.file must be self-contained when deployment.sha256 is set: " &
                contained.error
            )
          )
        )
      if @(sha256(bytes.get)) != d.sha256.get:
        return R.err(moduleError("deployment.file does not match deployment.sha256"))
      pinned = Opt.some(bytes.get)
  # 2. The state directory.
  let laid = layOut(sd)
  if laid.isErr:
    return R.err(moduleError(clip(laid.error)))
  let m = Node(
    services: init.services,
    stateDir: sd,
    watchMs: watchdogInterval,
    proverLog: proverLogPath(sd),
    logBound: proverLogBound,
  )
  m.configPath = userConfigPath(sd)
  reportOutcome.store(-1)
  # One live instance per process (G111): a second is refused untouched.
  if lbgSetup(cast[pointer](init.services.poster), onDone, onEvent, cstring(sd)) != 0:
    return R.err(moduleError("another blockchain node is live in this process"))
  current = m
  when defined(lcnTestHooks):
    m.readTestHooks()
  # [IMPL] The process works in `<state_dir>/prover/` (G421: the node owns
  # its process). rapidsnark's Linux logger opens `MyLogFile.log` in the
  # working directory at its first line, never at load, so the file is the
  # instance's, and the watchdog bounds it. Every path the module hands the
  # library is absolute. A log an earlier process left is bounded now.
  let prior =
    try:
      getCurrentDir()
    except OSError:
      ""
  try:
    setCurrentDir(proverDir(sd))
  except OSError as e:
    m.teardown()
    return R.err(moduleError(clip("cannot work in " & proverDir(sd) & ": " & e.msg)))
  m.priorDir = prior
  m.boundProverLog()
  # 3. The keystore: the library's own, made at the first start, else loaded;
  # the same call names the library's config version.
  let kg = makeKeygenDir(sd)
  if kg.isErr:
    m.teardown()
    return R.err(moduleError(clip(kg.error)))
  let existing = hasKeystore(sd)
  let gen = await m.run(
    lbgGenConfig,
    kg.get / generatedConfig,
    (if existing: keystorePath(sd) else: keystoreName),
  )
  if gen.isErr or gen.get.code != StatusOk:
    let why = (if gen.isErr: gen.error.message.get("") else: gen.get.libraryText)
    removeKeygenDir(kg.get)
    m.teardown()
    return R.err(moduleError(clip("the keystore cannot be used: " & why)))
  if not existing:
    let installed = installKeystore(kg.get, sd)
    if installed.isErr:
      removeKeygenDir(kg.get)
      m.teardown()
      return R.err(moduleError(clip(installed.error)))
  let version = configVersion(kg.get)
  removeKeygenDir(kg.get)
  if version.isErr:
    m.teardown()
    return R.err(moduleError(clip(version.error)))
  # 4. The user configuration.
  let rendered = render(config, sd, version.get)
  let written = writePrivate(m.configPath, rendered.yaml)
  if written.isErr:
    m.teardown()
    return R.err(moduleError(clip(written.error)))
  # [G441] The checked deployment, 0600 in the 0700 run/; without `sha256`
  # the library reads the file named, and a copy an earlier start left goes.
  let copyPath = deploymentCopyPath(sd)
  if pinned.isSome:
    let copied = writePrivate(copyPath, pinned.get)
    if copied.isErr:
      m.teardown()
      return R.err(moduleError(clip(copied.error)))
    when defined(lcnTestHooks):
      if m.swapDeployment.len > 0:
        # T5: the source changes after the check, before the library starts.
        try:
          copyFile(m.swapDeployment, deployment)
        except CatchableError as e:
          log("swap_deployment: " & e.msg)
    deployment = copyPath
  else:
    discard tryRemoveFile(copyPath)
  if rendered.bootstrapPeriod.isSome:
    let lowered = uint64(rendered.bootstrapPeriod.get)
    let default = defaultProlongedBootstrapPeriodSecs()
    if lowered < default:
      log(
        "cryptarchia.prolonged_bootstrap_period is " & $lowered &
          " s, below the library's default of " & $default & " s"
      )
  m.buildVersion()
  # 5. The node, on a worker.
  let started =
    await m.run(lbgStart, m.configPath, deployment, config.runtime_threads.get(0'u16))
  if started.isErr or started.get.code != StatusOk:
    let why =
      (if started.isErr: started.error.message.get("")
      else: started.get.libraryText)
    m.teardown()
    return R.err(moduleError(clip("the node did not start: " & why)))
  let peer = await m.run(lbgPeerId, m.configPath)
  if peer.isErr or peer.get.code != StatusOk:
    let why = (if peer.isErr: peer.error.message.get("")
    else: peer.get.libraryText)
    m.teardown()
    return R.err(moduleError(clip("the node's peer id is unknown: " & why)))
  m.peerId = peer.get.text
  # 6. Events and the watchdog.
  let sub = await m.run(lbgSubscribe)
  if sub.isErr or sub.get.code != StatusOk:
    let why = (if sub.isErr: sub.error.message.get("") else: sub.get.libraryText)
    m.teardown()
    return R.err(moduleError(clip("the node's block stream did not open: " & why)))
  m.watch = m.watchdog()
  R.ok(m)

# destroyModule (§3.6): no posted callback is awaited -----------------------------------

proc destroyModule(m: Node): Future[void] {.async: (raises: []).} =
  # 1. The watchdog.
  if not m.watch.isNil:
    await m.watch.cancelAndWait()
  # A report still in flight is ended before the binding goes away.
  if m.rcPrepared:
    release(m.rcCall)
    m.rcPrepared = false
  # 2-6. The closed mark, the queue, the running jobs, the node, the workers.
  var report: LbgDestroyReport
  lbgDestroy(addr report)
  log(
    "destroy: abandoned=" & $report.abandoned & " wait_ms=" & $report.wait_ms &
      " shutdown_ms=" & $report.shutdown_ms & " total_ms=" & $report.total_ms
  )
  if report.shutdown_code != StatusOk and report.shutdown_code != StatusNodeStopped:
    log("shutdown_node: " & report.shutdown_message.text)
  m.pending.clear()
  m.leaveProverDir()
  current = nil

# The methods (§3.2) -----------------------------------------------------------------

func headerId(a: array[32, uint8]): BlockchainHeaderId =
  @a

proc cryptarchia_info(
    m: Node, request: BlockchainCryptarchiaInfoRequest, inv: Invocation
): Future[Result[BlockchainCryptarchiaInfoResponse, InvocationFailure]] {.
    async: (raises: [])
.} =
  type T = BlockchainCryptarchiaInfoResponse
  if m.stopped:
    return ok(unavailableAs(T, codeNodeStopped, "the node has stopped"))
  let r = await m.run(lbgCryptarchia)
  if r.isErr:
    if r.error.code == ecNotReady:
      return ok(unavailableAs(T, codeBusy, "the module is busy"))
    return err(r.error)
  if r.get.code != StatusOk:
    let (code, reason) = m.refusal(r.get)
    return ok(unavailableAs(T, code, reason))
  let mode =
    case r.get.mode
    of stateBootstrapping:
      BlockchainCryptarchiaInfoResponseAROkModeChoice(
        kind: BlockchainCryptarchiaInfoResponseAROkModeChoiceKind.Bootstrapping
      )
    of stateOnline:
      BlockchainCryptarchiaInfoResponseAROkModeChoice(
        kind: BlockchainCryptarchiaInfoResponseAROkModeChoiceKind.Online
      )
    else:
      BlockchainCryptarchiaInfoResponseAROkModeChoice(
        kind: BlockchainCryptarchiaInfoResponseAROkModeChoiceKind.Other
      )
  ok(
    T(
      kind: BlockchainCryptarchiaInfoResponseKind.Ok,
      arm_Ok: BlockchainCryptarchiaInfoResponseAROkMap(
        mode: mode,
        tip: headerId(r.get.tip),
        lib: headerId(r.get.lib),
        slot: r.get.slot,
        height: r.get.height,
      ),
    )
  )

func saturated(n: uint64): uint32 =
  uint32(min(n, uint64(high(uint32))))

proc network_info(
    m: Node, request: BlockchainNetworkInfoRequest, inv: Invocation
): Future[Result[BlockchainNetworkInfoResponse, InvocationFailure]] {.
    async: (raises: [])
.} =
  type T = BlockchainNetworkInfoResponse
  if m.stopped:
    return ok(unavailableAs(T, codeNodeStopped, "the node has stopped"))
  let r = await m.run(lbgNetwork)
  if r.isErr:
    if r.error.code == ecNotReady:
      return ok(unavailableAs(T, codeBusy, "the module is busy"))
    return err(r.error)
  if r.get.code != StatusOk:
    let (code, reason) = m.refusal(r.get)
    return ok(unavailableAs(T, code, reason))
  ok(
    T(
      kind: BlockchainNetworkInfoResponseKind.Ok,
      arm_Ok: BlockchainNetworkInfoResponseAROkMap(
        peers: saturated(r.get.peers),
        connections: r.get.connections,
        pending_connections: r.get.pendingConnections,
        discovered_peers: saturated(r.get.discoveredPeers),
      ),
    )
  )

proc node_info(
    m: Node, request: BlockchainNodeInfoRequest, inv: Invocation
): Future[Result[BlockchainNodeInfoResponse, InvocationFailure]] {.async: (raises: []).} =
  type T = BlockchainNodeInfoResponse
  if m.stopped:
    return ok(unavailableAs(T, codeNodeStopped, "the node has stopped"))
  let r = await m.run(lbgNodeInfo)
  if r.isErr:
    if r.error.code == ecNotReady:
      return ok(unavailableAs(T, codeBusy, "the module is busy"))
    return err(r.error)
  if r.get.code != StatusOk:
    let (code, reason) = m.refusal(r.get)
    return ok(unavailableAs(T, code, reason))
  let chainId = r.get.text
  if chainId.len == 0:
    return ok(unavailableAs(T, codeLibraryError, "the node names no chain"))
  ok(
    T(
      kind: BlockchainNodeInfoResponseKind.Ok,
      arm_Ok: BlockchainNodeInfoResponseAROkMap(
        version: m.version, commit: m.commit, chain_id: chainId, peer_id: m.peerId
      ),
    )
  )

exportBlockchainModule(Node)
