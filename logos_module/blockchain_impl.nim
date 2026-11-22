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
import
  ./[
    deployment, digest, jreads, keystore, lbffi, libenv, participation, reads,
    userconfig,
  ]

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
  codeUnmapped = "unmapped"
  codeTooLarge = "too-large"
  codeMetricsOff = "metrics-off"
  codeNotDeclared = "not-declared"
  codeBadRequest = "bad-request"
  maxMetrics = 256 * 1024 ## [IMPL] G470: `open_metrics`'s bound

type Node = ref object
  services: ModuleServices
  stateDir, configPath: string
  # The deployment the node started with, as its start read it: the checked
  # copy, the file named, or "" for the built-in one.
  deploymentPath: string
  deployAnswer: Opt[BlockchainDeploymentInfoResponse] ## the kept `Ok`
  deployDigest: string ## the fork digest (hex) it was computed under
  deployLoad: Future[void] ## a load in flight, else nil
  pending: Table[uint64, Future[JobResult]] ## module thread only
  waiting: Table[uint64, Future[void]] ## v2's reads, module thread only
  unmappedCount: int
  watch: Future[void]
  watchMs: int
  stopped: bool ## the inner node stopped by itself
  rcCall: LogosAsyncCall ## `report_failure`, once
  rcPrepared: bool
  version, commit, peerId: string
  resubscribes, eventsDropped, eventsPublished: int
  participations: int ## `participation_data`'s directories, numbered
  priorDir: string ## the working directory `_init` found; empty once restored
  proverLog: string ## `<state_dir>/prover/MyLogFile.log`
  logBound: int
  logEmptied: int
  logRefused: bool ## the log's refusal is logged once
  metricsBound: uint64 ## `open_metrics`' bound
  when defined(lcnTestHooks):
    swapDeployment: string
    failMining: bool
    metricsOff: bool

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
  ## Posted by a worker; runs on the module thread. A v2 read's waiter is
  ## woken, and its handler takes the result itself (`taken`). Otherwise the
  ## glue's closed mark is tested first, inside `lbgTake`.
  let id = cast[uint64](payload)
  {.cast(gcsafe).}:
    let w = current
    if not w.isNil:
      var f: Future[void]
      if w.waiting.pop(id, f):
        if not f.finished():
          f.complete()
        return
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
    m: Node, kind: cint, text = "", text2 = "", cls = lbgShort
): Future[Result[JobResult, InvocationFailure]] {.async: (raises: []).} =
  ## One library call on a worker of class `cls` (G471). A cancelled caller
  ## leaves its job to the glue: removed while queued, abandoned while running
  ## (§3.5).
  var args = LbgArgs()
  if text.len > 0:
    args.text = cstring(text)
  if text2.len > 0:
    args.text2 = cstring(text2)
  let id = lbgSubmitWith(kind, cls, addr args)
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

proc wait(
    m: Node, kind: cint, args: LbgArgs, cls = lbgShort
): Future[Result[uint64, InvocationFailure]] {.async: (raises: []).} =
  ## A v2 read: the job's id once it is done, for `taken`. Cancelled, its job
  ## is left to the glue as `run`'s is.
  var a = args
  let id = lbgSubmitWith(kind, cls, addr a)
  if id == 0:
    return err(failure(ecNotReady, codeBusy))
  let f = newFuture[void]("blockchain read")
  m.waiting[id] = f
  try:
    await f
    return ok(id)
  except CancelledError:
    m.waiting.del(id)
    lbgCancel(id)
    return err(failure(ecCancelled, "cancelled"))
  except CatchableError as e:
    m.waiting.del(id)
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

# v2's reads (stepN-5-plan.md §4.2, G470) --------------------------------------------

type
  NotFoundAs = enum
    nfRefused ## the library's NotFound is one more refusal
    nfArm ## the response's `not-found` arm
    nfMetricsOff ## `open_metrics`: the library's metrics are off
    nfNotDeclared ## `blend_rewards`: the node has no Blend declaration

  TakenState = enum
    tsOk
    tsNotFound
    tsRefused

  Taken[T] = object
    case state: TakenState
    of tsOk:
      value: T
    of tsNotFound:
      discard
    of tsRefused:
      code, reason: string

proc unmappedLog(m: Node, what: string) =
  inc m.unmappedCount
  log(
    "the library answered what the mapping cannot represent (" & $m.unmappedCount & "): " &
      what
  )

proc taken[T](
    m: Node,
    id: uint64,
    convert: proc(r: LbgResult): Result[T, ReadError] {.nimcall, gcsafe, raises: [].},
    notFound: NotFoundAs,
): Taken[T] =
  ## The done job's result, taken, mapped and released, in this plain proc
  ## (reads.nim: no `importc` struct in a case object).
  var r: LbgResult
  if lbgTake(id, addr r) != 1:
    return
      Taken[T](state: tsRefused, code: codeNodeStopped, reason: "the node is stopping")
  defer:
    lbgRelease(addr r)
  if r.code == StatusNotFound and notFound == nfArm:
    return Taken[T](state: tsNotFound)
  if r.code == StatusNotFound and notFound == nfMetricsOff:
    return Taken[T](
      state: tsRefused, code: codeMetricsOff, reason: "the node's metrics are off"
    )
  if r.code == StatusNotFound and notFound == nfNotDeclared:
    return Taken[T](
      state: tsRefused,
      code: codeNotDeclared,
      reason: "the node has no Blend declaration",
    )
  if r.code == lbgTooLarge:
    return Taken[T](
      state: tsRefused,
      code: codeTooLarge,
      reason: "the answer is over the module's bound",
    )
  if r.code != StatusOk:
    let (code, reason) = m.refusal(r.toJobResult)
    return Taken[T](state: tsRefused, code: code, reason: reason)
  let v = convert(r)
  if v.isErr:
    if v.error.code.len > 0:
      log("a read was refused: " & v.error.what)
      return Taken[T](state: tsRefused, code: v.error.code, reason: v.error.reason)
    if v.error.tooLarge:
      return Taken[T](
        state: tsRefused,
        code: codeTooLarge,
        reason: "the answer is over the module's bound",
      )
    m.unmappedLog(v.error.what)
    return Taken[T](
      state: tsRefused,
      code: codeUnmapped,
      reason: "the node answered what the module cannot represent",
    )
  Taken[T](state: tsOk, value: v.get)

proc serveRead[T, V](
    m: Node,
    jobKind: cint,
    args: LbgArgs,
    convert: proc(r: LbgResult): Result[V, ReadError] {.nimcall, gcsafe, raises: [].},
    notFound = nfRefused,
): Future[Result[T, InvocationFailure]] {.async: (raises: []).} =
  ## A v2 read's whole answer: `node-stopped` once the node stopped, `busy`
  ## with a full queue, the library's refusal, or the mapped value.
  if m.stopped:
    return ok(unavailableAs(T, codeNodeStopped, "the node has stopped"))
  let waited = await m.wait(jobKind, args)
  if waited.isErr:
    if waited.error.code == ecNotReady:
      return ok(unavailableAs(T, codeBusy, "the module is busy"))
    return err(waited.error)
  let t = taken[V](m, waited.get, convert, notFound)
  case t.state
  of tsOk:
    return ok(T(kind: typeof(T().kind).Ok, arm_Ok: t.value))
  of tsNotFound:
    when compiles(typeof(T().kind).Not_found):
      return ok(T(kind: typeof(T().kind).Not_found))
    else:
      return ok(unavailableAs(T, codeLibraryError, "the library refused the call"))
  of tsRefused:
    return ok(unavailableAs(T, t.code, t.reason))

# Events --------------------------------------------------------------------------

proc resubscribe(m: Node, kind: cint) {.async: (raises: []).} =
  let r = await m.run(kind)
  if r.isOk and r.get.code != StatusOk:
    discard m.refusal(r.get)

proc publishCounted[E](m: Node, event: E) =
  let published = m.services.publish(event)
  if published.isErr:
    inc m.eventsDropped
    log("an event was not published: " & $published.error.code)
  else:
    inc m.eventsPublished

proc dropped(m: Node, what, why: string) =
  inc m.eventsDropped
  log(what & " was dropped (" & $m.eventsDropped & "): " & why)

proc onEvent(payload: pointer) {.cdecl, gcsafe, raises: [].} =
  ## Posted by a subscription's callback; runs on the module thread. One
  ## processed block gives `chain_progress_event` and `new_block_event`, each
  ## dropped alone when its fields cannot be read; a LIB block gives
  ## `lib_event` (§4.9).
  let id = cast[uint64](payload)
  var json: cstring
  var ended, stream: cint
  if lbgTakeEventFrom(id, addr json, addr ended, addr stream) != 1:
    return
  {.cast(gcsafe).}:
    let m = current
  let lib = stream == lbgStreamLib
  if ended != 0:
    # The library ends a lagging consumer's stream; a stopped node's too.
    if not m.isNil and not m.stopped:
      inc m.resubscribes
      log(
        (if lib: "the LIB stream" else: "the block stream") &
          " ended; subscribing again (" & $m.resubscribes & ")"
      )
      asyncSpawn m.resubscribe(if lib: lbgSubscribeLib else: lbgSubscribe)
    return
  let text = $json
  lbgFreeEvent(json)
  if m.isNil:
    return
  if lib:
    let e = readLibBlock(text)
    if e.isErr:
      m.dropped("a LIB block", e.error)
    else:
      m.publishCounted(e.get)
    return
  let p = readProcessedBlock(text)
  if p.isErr:
    m.dropped("a processed block", p.error)
    return
  if p.get.progress.isErr:
    m.dropped("a chain progress event", p.get.progress.error)
  else:
    m.publishCounted(p.get.progress.get)
  if p.get.newBlock.isErr:
    m.dropped("a new block event", p.get.newBlock.error)
  else:
    m.publishCounted(p.get.newBlock.get)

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
    # [G471] On the watchdog's own worker: never behind a read or a proof.
    let r = await m.run(lbgCryptarchia, cls = lbgWatch)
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
    ## `watchdog_ms=<n>`, `network_slow_ms=<n>`, `swap_deployment=<path>` (with `sha256` set,
    ## that file's bytes replace `deployment.file` after the check, T5),
    ## `prover_log_bound=<n>` (bytes, T20), `fail_start_mining=1` (the
    ## configured mining start fails, T4), `capture_dir=<path>` (the golden
    ## capture, T13), `metrics_bound=<n>` (`open_metrics`' bound in bytes,
    ## T13), `metrics_off=1` (the user configuration turns the library's
    ## metrics off, T13), `block_stream_faults`, `lib_stream_faults` (T14).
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
        of "swap_deployment":
          m.swapDeployment = kv[1]
        of "prover_log_bound":
          m.logBound = parseInt(kv[1])
        of "fail_start_mining":
          m.failMining = kv[1] == "1"
        of "metrics_bound":
          m.metricsBound = uint64(parseInt(kv[1]))
        of "metrics_off":
          m.metricsOff = kv[1] == "1"
        of "capture_dir":
          # T13's golden capture: the library's JSON, as the glue received it.
          lbgTestCapture(cstring(kv[1]))
        of "block_stream_faults", "lib_stream_faults":
          # T14: `<end_at>,<corrupt_at>`, event numbers from 1, 0 for never.
          let f = kv[1].split(',')
          if f.len == 2:
            lbgTestStreamFaults(
              if kv[0] == "lib_stream_faults": lbgStreamLib else: lbgStreamBlocks,
              uint64(parseInt(f[0])),
              uint64(parseInt(f[1])),
            )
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
  # 0. [IMPL] I133: none of the library's environment names, before any
  # library call (libenv.nim).
  let named = libraryEnvPresent()
  if named.isSome:
    return R.err(moduleError(libraryEnvRefusal(named.get)))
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
    metricsBound: maxMetrics,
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
  var rendered = render(config, sd, version.get)
  when defined(lcnTestHooks):
    if m.metricsOff:
      # T13: the library's own switch; the module never writes it.
      rendered.yaml = rendered.yaml.replace(
        "\ntracing:\n",
        "\ntracing:\n  metrics:\n    open_metrics:\n      enabled: false\n",
      )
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
  # The library keeps its default to itself (the owner's rule of 2026-11-22:
  # no entry added to read it), so a configured period is logged as set.
  if rendered.bootstrapPeriod.isSome:
    log(
      "cryptarchia.prolonged_bootstrap_period is " & $rendered.bootstrapPeriod.get &
        " s, in place of the library's default"
    )
  m.buildVersion()
  m.deploymentPath = deployment
  # 5. The node, on a worker.
  let started = await m.run(lbgStart, m.configPath, deployment)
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
  # 6. Events: the processed blocks (v1's event and v2's `new_block_event`)
  # and the LIB (`lib_event`; stepN-5-plan.md §4.9).
  let sub = await m.run(lbgSubscribe)
  if sub.isErr or sub.get.code != StatusOk:
    let why = (if sub.isErr: sub.error.message.get("") else: sub.get.libraryText)
    m.teardown()
    return R.err(moduleError(clip("the node's block stream did not open: " & why)))
  let lib = await m.run(lbgSubscribeLib)
  if lib.isErr or lib.get.code != StatusOk:
    let why = (if lib.isErr: lib.error.message.get("") else: lib.get.libraryText)
    m.teardown()
    return R.err(moduleError(clip("the node's LIB stream did not open: " & why)))
  # 7. [G474] Mining, as configured: a node told to mine that does not fails
  # its start.
  if config.pow.isSome and config.pow.get.mining.get(false):
    var mined = await m.run(lbgPowStartMining)
    when defined(lcnTestHooks):
      if m.failMining and mined.isOk:
        mined.get.code = -1
        mined.get.message = "test hook: fail_start_mining"
    if mined.isErr or mined.get.code != StatusOk:
      let why =
        (if mined.isErr: mined.error.message.get("")
        else: mined.get.libraryText)
      m.teardown()
      return R.err(moduleError(clip("mining did not start: " & why)))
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
  when defined(lcnTestHooks):
    # The module's own counters, beside the glue's report (T14).
    try:
      writeFile(
        m.stateDir / "lcn-test-hooks.module",
        "resubscribes=" & $m.resubscribes & " events_dropped=" & $m.eventsDropped &
          " events_published=" & $m.eventsPublished & " unmapped=" & $m.unmappedCount &
          "\n",
      )
    except IOError:
      discard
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

# v2's reads (stepN-5-plan.md §3, §4.2; G469, G470) ------------------------------------

func put32(dst: var array[32, uint8], b: seq[byte]): bool =
  ## A 32-byte argument; the contract's `.size 32`, checked again.
  if b.len != 32:
    return false
  copyMem(addr dst[0], unsafeAddr b[0], 32)
  true

func putTip(args: var LbgArgs, tip: Opt[seq[byte]]): bool =
  if tip.isNone:
    return true
  args.has_b = 1
  put32(args.b, tip.get)

template badRequest(T: typedesc): untyped =
  unavailableAs(T, codeBadRequest, "an argument is not 32 bytes")

proc fork_digest(
    m: Node, request: BlockchainForkDigestRequest, inv: Invocation
): Future[Result[BlockchainForkDigestResponse, InvocationFailure]] {.
    async: (raises: [])
.} =
  return await serveRead[
    BlockchainForkDigestResponse, typeof(BlockchainForkDigestResponse().arm_Ok)
  ](m, lbgForkDigest, LbgArgs(max_big: 4096), mapForkDigest)

proc time_info(
    m: Node, request: BlockchainTimeInfoRequest, inv: Invocation
): Future[Result[BlockchainTimeInfoResponse, InvocationFailure]] {.async: (raises: []).} =
  return await serveRead[
    BlockchainTimeInfoResponse, typeof(BlockchainTimeInfoResponse().arm_Ok)
  ](m, lbgTimeInfo, LbgArgs(), mapTimeInfo)

proc deployment_info(
    m: Node, request: BlockchainDeploymentInfoRequest, inv: Invocation
): Future[Result[BlockchainDeploymentInfoResponse, InvocationFailure]] {.
    async: (raises: [])
.} =
  ## The library's description of the deployment the node started with,
  ## through the stock `get_deployment_info` (the owner's rule of 2026-11-22;
  ## I127 dropped). Each load reads the user config and the keystore, whose
  ## reader leaves copies of the secrets nothing erases (stepN-5-plan.md F3),
  ## so [IMPL] the answer is kept with the fork digest it was computed under,
  ## and recomputed only when the running node's digest (`get_fork_digest`,
  ## no file read) differs: four of the protocol names carry it. A recomputed
  ## answer whose names do not carry the digest the node reported is answered
  ## but not kept. Once the node stopped, the kept answer is served. Calls
  ## meanwhile share one load. No era schedule or clock of the module's own.
  type T = BlockchainDeploymentInfoResponse
  while not m.deployLoad.isNil:
    try:
      await m.deployLoad
    except CancelledError:
      return err(failure(ecCancelled, "cancelled"))
    except CatchableError:
      discard
  if m.stopped:
    if m.deployAnswer.isSome:
      return ok(m.deployAnswer.get)
    return ok(unavailableAs(T, codeNodeStopped, "the node has stopped"))
  let d = await serveRead[
    BlockchainForkDigestResponse, typeof(BlockchainForkDigestResponse().arm_Ok)
  ](m, lbgForkDigest, LbgArgs(max_big: 4096), mapForkDigest)
  if d.isErr:
    return err(d.error)
  if d.get.kind != BlockchainForkDigestResponseKind.Ok:
    if m.stopped and m.deployAnswer.isSome:
      return ok(m.deployAnswer.get)
    let u = d.get.arm_Unavailable
    return ok(unavailableAs(T, u.code, u.reason))
  let digest = digestHex(d.get.arm_Ok.fork_digest)
  if m.deployAnswer.isSome and m.deployDigest == digest:
    return ok(m.deployAnswer.get)
  let load = newFuture[void]("blockchain deployment_info")
  m.deployLoad = load
  var args = LbgArgs(text: cstring(m.configPath))
  if m.deploymentPath.len > 0:
    args.text2 = cstring(m.deploymentPath)
  let r = await serveRead[T, typeof(T().arm_Ok)](
    m, lbgDeploymentInfo, args, mapDeploymentInfo
  )
  if r.isOk and r.get.kind == BlockchainDeploymentInfoResponseKind.Ok:
    if namesCarry(r.get.arm_Ok.protocol_names, digest):
      m.deployAnswer = Opt.some(r.get)
      m.deployDigest = digest
    else:
      log(
        "deployment_info: the protocol names do not carry the fork digest the node" &
          " reported; the answer is not kept"
      )
  m.deployLoad = nil
  load.complete()
  return r

proc open_metrics(
    m: Node, request: BlockchainOpenMetricsRequest, inv: Invocation
): Future[Result[BlockchainOpenMetricsResponse, InvocationFailure]] {.
    async: (raises: [])
.} =
  return await serveRead[
    BlockchainOpenMetricsResponse, typeof(BlockchainOpenMetricsResponse().arm_Ok)
  ](m, lbgOpenMetrics, LbgArgs(max_big: m.metricsBound), mapOpenMetrics, nfMetricsOff)

proc known_addresses(
    m: Node, request: BlockchainKnownAddressesRequest, inv: Invocation
): Future[Result[BlockchainKnownAddressesResponse, InvocationFailure]] {.
    async: (raises: [])
.} =
  return await serveRead[
    BlockchainKnownAddressesResponse, typeof(BlockchainKnownAddressesResponse().arm_Ok)
  ](m, lbgKnownAddresses, LbgArgs(), mapKnownAddresses)

proc walletRead[T, V](
    m: Node,
    jobKind: cint,
    address: seq[byte],
    requestTip: Opt[seq[byte]],
    convert: proc(r: LbgResult): Result[V, ReadError] {.nimcall, gcsafe, raises: [].},
): Future[Result[T, InvocationFailure]] {.async: (raises: []).} =
  ## `balance` and `wallet_notes` (I130 [IMPL]): at the request's tip, or at
  ## the node's tip read first, so the answer names the block it was read at.
  ## The library answers NotFound alike for a key it holds with no notes and
  ## for a key it does not hold; `known_addresses` tells them apart. The key
  ## set does not change while the node runs, so the two calls agree.
  var args = LbgArgs(has_a: 1, has_b: 1)
  if not put32(args.a, address):
    return ok(badRequest(T))
  if requestTip.isSome:
    if not put32(args.b, requestTip.get):
      return ok(badRequest(T))
  if m.stopped:
    return ok(unavailableAs(T, codeNodeStopped, "the node has stopped"))
  if requestTip.isNone:
    let c = await m.run(lbgCryptarchia)
    if c.isErr:
      if c.error.code == ecNotReady:
        return ok(unavailableAs(T, codeBusy, "the module is busy"))
      return err(c.error)
    if c.get.code != StatusOk:
      let (code, reason) = m.refusal(c.get)
      return ok(unavailableAs(T, code, reason))
    args.b = c.get.tip
  let tip = headerId(args.b)
  let waited = await m.wait(jobKind, args)
  if waited.isErr:
    if waited.error.code == ecNotReady:
      return ok(unavailableAs(T, codeBusy, "the module is busy"))
    return err(waited.error)
  let t = taken[V](m, waited.get, convert, nfArm)
  case t.state
  of tsOk:
    var v = t.value
    when V is BlockchainBalanceResponseAROkMap:
      v.tip = tip
    else:
      # The library names the tip it read at: the one it was given.
      if v.tip != tip:
        log("wallet_notes: the library read at another tip than it was given")
    return ok(T(kind: typeof(T().kind).Ok, arm_Ok: v))
  of tsRefused:
    return ok(unavailableAs(T, t.code, t.reason))
  of tsNotFound:
    discard
  let known = await m.wait(lbgKnownAddresses, LbgArgs())
  if known.isErr:
    if known.error.code == ecNotReady:
      return ok(unavailableAs(T, codeBusy, "the module is busy"))
    return err(known.error)
  let k = taken[BlockchainKnownAddressesResponseAROkMap](
    m, known.get, mapKnownAddresses, nfRefused
  )
  case k.state
  of tsOk:
    case walletMiss(k.value.addresses, address)
    of wmEmpty:
      return ok(T(kind: typeof(T().kind).Ok, arm_Ok: V(tip: tip)))
    of wmForeign:
      return ok(T(kind: typeof(T().kind).Not_found))
  of tsRefused:
    return ok(unavailableAs(T, k.code, k.reason))
  of tsNotFound:
    return ok(unavailableAs(T, codeLibraryError, "the library refused the call"))

proc balance(
    m: Node, request: BlockchainBalanceRequest, inv: Invocation
): Future[Result[BlockchainBalanceResponse, InvocationFailure]] {.async: (raises: []).} =
  type T = BlockchainBalanceResponse
  return await walletRead[T, typeof(T().arm_Ok)](
    m, lbgBalance, request.address, request.tip, mapBalance
  )

proc wallet_notes(
    m: Node, request: BlockchainWalletNotesRequest, inv: Invocation
): Future[Result[BlockchainWalletNotesResponse, InvocationFailure]] {.
    async: (raises: [])
.} =
  type T = BlockchainWalletNotesResponse
  return await walletRead[T, typeof(T().arm_Ok)](
    m, lbgWalletNotes, request.address, request.tip, mapWalletNotes
  )

proc leader_aged_notes(
    m: Node, request: BlockchainLeaderAgedNotesRequest, inv: Invocation
): Future[Result[BlockchainLeaderAgedNotesResponse, InvocationFailure]] {.
    async: (raises: [])
.} =
  type T = BlockchainLeaderAgedNotesResponse
  var args = LbgArgs()
  if not putTip(args, request.tip):
    return ok(badRequest(T))
  return await serveRead[T, typeof(T().arm_Ok)](
    m, lbgLeaderAgedNotes, args, mapLeaderAgedNotes
  )

proc claimable_vouchers(
    m: Node, request: BlockchainClaimableVouchersRequest, inv: Invocation
): Future[Result[BlockchainClaimableVouchersResponse, InvocationFailure]] {.
    async: (raises: [])
.} =
  type T = BlockchainClaimableVouchersResponse
  var args = LbgArgs()
  if not putTip(args, request.tip):
    return ok(badRequest(T))
  return await serveRead[T, typeof(T().arm_Ok)](
    m, lbgClaimableVouchers, args, mapClaimableVouchers
  )

proc pow_status(
    m: Node, request: BlockchainPowStatusRequest, inv: Invocation
): Future[Result[BlockchainPowStatusResponse, InvocationFailure]] {.
    async: (raises: [])
.} =
  return await serveRead[
    BlockchainPowStatusResponse, typeof(BlockchainPowStatusResponse().arm_Ok)
  ](m, lbgPowStatus, LbgArgs(), mapPowStatus)

proc pow_claimable_rewards(
    m: Node, request: BlockchainPowClaimableRewardsRequest, inv: Invocation
): Future[Result[BlockchainPowClaimableRewardsResponse, InvocationFailure]] {.
    async: (raises: [])
.} =
  return await serveRead[
    BlockchainPowClaimableRewardsResponse,
    typeof(BlockchainPowClaimableRewardsResponse().arm_Ok),
  ](m, lbgPowRewards, LbgArgs(), mapPowClaimableRewards)

proc blend_requirements(
    m: Node, request: BlockchainBlendRequirementsRequest, inv: Invocation
): Future[Result[BlockchainBlendRequirementsResponse, InvocationFailure]] {.
    async: (raises: [])
.} =
  return await serveRead[
    BlockchainBlendRequirementsResponse,
    typeof(BlockchainBlendRequirementsResponse().arm_Ok),
  ](m, lbgBlendRequirements, LbgArgs(), mapBlendRequirements)

proc blend_rewards(
    m: Node, request: BlockchainBlendRewardsRequest, inv: Invocation
): Future[Result[BlockchainBlendRewardsResponse, InvocationFailure]] {.
    async: (raises: [])
.} =
  return await serveRead[
    BlockchainBlendRewardsResponse, typeof(BlockchainBlendRewardsResponse().arm_Ok)
  ](m, lbgBlendRewards, LbgArgs(), mapBlendRewards, nfNotDeclared)

proc blend_status(
    m: Node, request: BlockchainBlendStatusRequest, inv: Invocation
): Future[Result[BlockchainBlendStatusResponse, InvocationFailure]] {.
    async: (raises: [])
.} =
  return await serveRead[
    BlockchainBlendStatusResponse, typeof(BlockchainBlendStatusResponse().arm_Ok)
  ](m, lbgBlendStatus, LbgArgs(), mapBlendStatus)

# v2's reads of the library's JSON (§4.2) ---------------------------------------------

const
  maxBlockJson = 16 * 1024 * 1024
    ## [IMPL] one block's or transaction's JSON: 2 MiB of transactions at most,
    ## written as hex and arrays of integers
  maxEventsJson = 16 * 1024 * 1024 ## [IMPL]
  maxChannelJson = 8 * 1024 * 1024 ## [IMPL] up to 65535 keys of 64 hex digits
  maxBlendJson = 4 * 1024 * 1024 ## [IMPL]

proc `block`(
    m: Node, request: BlockchainBlockRequest, inv: Invocation
): Future[Result[BlockchainBlockResponse, InvocationFailure]] {.async: (raises: []).} =
  type T = BlockchainBlockResponse
  var args = LbgArgs(has_a: 1, max_big: maxBlockJson)
  if not put32(args.a, request.header_id):
    return ok(badRequest(T))
  return await serveRead[T, typeof(T().arm_Ok)](m, lbgBlock, args, mapBlock, nfArm)

proc transaction(
    m: Node, request: BlockchainTransactionRequest, inv: Invocation
): Future[Result[BlockchainTransactionResponse, InvocationFailure]] {.
    async: (raises: [])
.} =
  type T = BlockchainTransactionResponse
  var args = LbgArgs(has_a: 1, max_big: maxBlockJson)
  if not put32(args.a, request.hash):
    return ok(badRequest(T))
  return await serveRead[T, typeof(T().arm_Ok)](
    m, lbgTransaction, args, mapTransaction, nfArm
  )

proc block_events(
    m: Node, request: BlockchainBlockEventsRequest, inv: Invocation
): Future[Result[BlockchainBlockEventsResponse, InvocationFailure]] {.
    async: (raises: [])
.} =
  type T = BlockchainBlockEventsResponse
  var args = LbgArgs(has_a: 1, max_big: maxEventsJson)
  if not put32(args.a, request.header_id):
    return ok(badRequest(T))
  return await serveRead[T, typeof(T().arm_Ok)](
    m, lbgBlockEvents, args, mapBlockEvents, nfArm
  )

proc channel_state(
    m: Node, request: BlockchainChannelStateRequest, inv: Invocation
): Future[Result[BlockchainChannelStateResponse, InvocationFailure]] {.
    async: (raises: [])
.} =
  type T = BlockchainChannelStateResponse
  var args = LbgArgs(has_a: 1, max_big: maxChannelJson)
  if not put32(args.a, request.channel_id):
    return ok(badRequest(T))
  return await serveRead[T, typeof(T().arm_Ok)](
    m, lbgChannelState, args, mapChannelState, nfArm
  )

proc blend_info(
    m: Node, request: BlockchainBlendInfoRequest, inv: Invocation
): Future[Result[BlockchainBlendInfoResponse, InvocationFailure]] {.
    async: (raises: [])
.} =
  return await serveRead[
    BlockchainBlendInfoResponse, typeof(BlockchainBlendInfoResponse().arm_Ok)
  ](m, lbgBlendInfo, LbgArgs(max_big: maxBlendJson), mapBlendInfo)

proc blocks(
    m: Node, request: BlockchainBlocksRequest, inv: Invocation
): Future[Result[BlockchainBlocksResponse, InvocationFailure]] {.async: (raises: []).} =
  ## Immutable blocks by slot, bounded by bytes (§4.2): windows of slots,
  ## each one library call (jmaps.nim's `BlocksPager`), until the 8 MiB
  ## budget, the range or `blocksCalls` ends the answer. The LIB is read
  ## first: `get_blocks` stops there, so the answer says how far it read.
  type T = BlockchainBlocksResponse
  if request.to_slot < request.from_slot:
    return ok(
      unavailableAs(T, codeBadRequest, "the range is empty: to_slot is below from_slot")
    )
  if m.stopped:
    return ok(unavailableAs(T, codeNodeStopped, "the node has stopped"))
  let c = await m.run(lbgCryptarchia)
  if c.isErr:
    if c.error.code == ecNotReady:
      return ok(unavailableAs(T, codeBusy, "the module is busy"))
    return err(c.error)
  if c.get.code != StatusOk:
    let (code, reason) = m.refusal(c.get)
    return ok(unavailableAs(T, code, reason))
  var p =
    initBlocksPager(request.from_slot, request.to_slot, c.get.libSlot, c.get.height)
  while p.pending:
    let (lo, hi) = p.span
    let waited =
      await m.wait(lbgBlocks, LbgArgs(n1: lo, n2: hi, max_big: maxBlocksJson))
    if waited.isErr:
      if waited.error.code == ecNotReady:
        return ok(unavailableAs(T, codeBusy, "the module is busy"))
      return err(waited.error)
    let t = taken[BlocksWindow](m, waited.get, mapBlocksWindow, nfRefused)
    case t.state
    of tsOk:
      p.feed(Result[BlocksWindow, WindowRefusal].ok(t.value))
    of tsRefused:
      p.feed(
        Result[BlocksWindow, WindowRefusal].err(
          WindowRefusal(
            tooLarge: t.code == codeTooLarge, code: t.code, reason: t.reason
          )
        )
      )
    of tsNotFound:
      p.feed(
        Result[BlocksWindow, WindowRefusal].err(
          WindowRefusal(code: codeLibraryError, reason: "the library refused the call")
        )
      )
  for why in p.unmapped:
    m.unmappedLog(why)
  if p.failed:
    return ok(unavailableAs(T, p.failCode, p.failReason))
  ok(T(kind: BlockchainBlocksResponseKind.Ok, arm_Ok: p.answer))

proc participation_data(
    m: Node, request: BlockchainParticipationDataRequest, inv: Invocation
): Future[Result[BlockchainParticipationDataResponse, InvocationFailure]] {.
    async: (raises: [])
.} =
  ## The library's `participate` on the module's own configuration, into a
  ## fresh private directory under the state directory, removed after
  ## (§4.2). It reads the keystore's public keys and submits nothing.
  type T = BlockchainParticipationDataResponse
  if m.stopped:
    return ok(unavailableAs(T, codeNodeStopped, "the node has stopped"))
  inc m.participations
  let dir = m.stateDir / ("participation-" & $m.participations)
  try:
    removeDir(dir)
    createDir(dir)
    setFilePermissions(dir, {fpUserRead, fpUserWrite, fpUserExec})
  except OSError, IOError:
    log("participation_data: no private directory: " & getCurrentExceptionMsg())
    return ok(
      unavailableAs(T, codeLibraryError, "the module cannot write its state directory")
    )
  defer:
    try:
      removeDir(dir)
    except OSError:
      log("participation_data: " & dir & " is left: " & getCurrentExceptionMsg())
  let r = await m.run(lbgParticipate, text = m.configPath, text2 = dir)
  if r.isErr:
    if r.error.code == ecNotReady:
      return ok(unavailableAs(T, codeBusy, "the module is busy"))
    return err(r.error)
  if r.get.code != StatusOk:
    let (code, reason) = m.refusal(r.get)
    return ok(unavailableAs(T, code, reason))
  let file = dir / "participation_data.yaml"
  var text: string
  try:
    if getFileSize(file) > maxParticipationFile:
      m.unmappedLog(
        "participation data: the file is past " & $maxParticipationFile & " bytes"
      )
      return ok(
        unavailableAs(
          T, codeUnmapped, "the node answered what the module cannot represent"
        )
      )
    text = readFile(file)
  except OSError, IOError:
    log("participation_data: the library wrote no file: " & getCurrentExceptionMsg())
    return ok(unavailableAs(T, codeLibraryError, "the library refused the call"))
  let v = mapParticipation(text)
  if v.isErr:
    m.unmappedLog(v.error)
    return ok(
      unavailableAs(
        T, codeUnmapped, "the node answered what the module cannot represent"
      )
    )
  ok(T(kind: BlockchainParticipationDataResponseKind.Ok, arm_Ok: v.get))

exportBlockchainModule(Node)
