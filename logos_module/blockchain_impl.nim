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
import logos_sdk_common/cbor
import logos_sdk_common/base/entry
import logos_sdk/kit/routes
import ./generated/blockchain_module_kit
import
  ./[
    deployment, digest, jreads, jwrite, keys, keystore, lbffi, libenv, participation,
    reads, spends, userconfig,
  ]

when defined(lcnTestHooks):
  import logos_sdk_common/base/testhooks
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
  # N-5.2's spends (stepN-5-plan.md §4.4).
  codeSpendRefused = "spend-refused"
  codeChannelUnknown = "channel-unknown"
  codeIdReused = "request-id-reused"
  codeInFlight = "request-in-flight"
  codeInterrupted = "request-interrupted"
  codeCancelled = "cancelled"
  codeNoRewards = "no-rewards"
  codeRecordFailed = "spend-record-failed"
  codeUnsupported = "unsupported"
    ## G479 (b′): a call the module knows the library cannot carry out
  # N-5.3's key methods (stepN-5-plan.md §4.5).
  codeTitleExists = "title-exists"
  codeKeyFileMissing = "key-file-missing"
  codeKeyFileUnsafe = "key-file-unsafe"
  codeKeyFileMalformed = "key-file-malformed"
  codeKeyNotLoaded = "key-not-loaded"
  codeKeystoreFailed = "keystore-write-failed"
    ## [IMPL] the keystore could not be read, copied, synced or renamed; it is
    ## unchanged
  codeKeystoreNotSynced = "keystore-not-synced"
    ## [IMPL] the new keystore is in place, but its directory was not synced:
    ## a power cut may bring the old one back
  maxMetrics = 256 * 1024 ## [IMPL] G470: `open_metrics`'s bound
  maxFundJson = 8 shl 20 ## [IMPL] `wallet_fund_tx`'s answer
  recentBlocks = 64 ## [IMPL] processed blocks kept for `included` (§4.4)

type
  SpendJob = object
    ## A spend on the long worker (§4.3): its record's id, its method, and
    ## the future its handler waits on. The outcome is recorded when the job
    ## ends, whether or not the handler is still there.
    rid: seq[byte]
    name: string
    kind: cint
    waiter: Future[void]

  SeenBlock = object
    header: seq[byte]
    slot: uint64
    hashes: seq[seq[byte]]

  WriteDone = proc(w: Result[void, string]) {.gcsafe, raises: [].}
    ## A records write's waiter, called on the module thread with its outcome.

  AddedKey = tuple[id: string, key: seq[byte]]
    ## A key method's new key: the keystore's id and the contract's bytes.

  KeyJob = ref object
    ## A key method's job (§4.5): its answer, set on the module thread when
    ## the job ends, whether or not the handler still waits.
    title: string
    zk: bool
    placed: bool
    ok: bool
    publicKey: seq[byte]
    code, reason: string
    done: Future[void]

  Node = ref object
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
    routes: RouteSet
      ## holds `report_failure`'s call, made at the first one (G464); closed by
      ## destroy
    version, commit, peerId: string
    resubscribes, eventsDropped, eventsPublished: int
    participations: int ## `participation_data`'s directories, numbered
    priorDir: string ## the working directory `_init` found; empty once restored
    proverLog: string ## `<state_dir>/prover/MyLogFile.log`
    logBound: int
    logEmptied: int
    logRefused: bool ## the log's refusal is logged once
    metricsBound: uint64 ## `open_metrics`' bound
    # N-5.2's spends (stepN-5-plan.md §4.3, §4.4), module thread only.
    book: SpendBook
    spendJobs: Table[uint64, SpendJob]
    closing: bool ## destroy has begun: no new spend starts
    idle: Future[void] ## destroy's wait for the running spend, else nil
    starting: int ## spends waiting for their `running` record's write
    # The records' writes (§4.4), one at a time on the glue's store worker.
    writeJob: uint64 ## the write running, 0 when none
    writeAgain: bool ## the records changed after that write's bytes were taken
    writeThen, nextThen: seq[WriteDone] ## that write's waiters, and the next one's
    writesFailed: int
      ## [IMPL] the writes that failed since the last that succeeded: the file
      ## is behind the table, and each processed block writes it again
    seen: seq[SeenBlock] ## the last processed blocks, for `included`
    callMs: Table[string, seq[float]] ## each spend's library call time
    # N-5.3's key methods (§4.5), module thread only: one job at a time.
    keyJob: uint64 ## the key job submitted, 0 when none
    keyRun: KeyJob
    keyTurns: seq[Future[void]] ## key calls waiting for their turn
    addedKeys: seq[seq[byte]] ## the zk keys added since this start
    when defined(lcnTestHooks):
      swapDeployment: string
      failMining: bool
      metricsOff: bool
      spendKeepMs: int64
      spendCapHook: int
      depositStock: bool ## `channel_deposit_stock`: the guard off, for T19's tripwire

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

proc spendDone(m: Node, id: uint64, job: SpendJob)
proc writeDone(m: Node, id: uint64)
proc keyDone(m: Node, id: uint64)

proc onDone(payload: pointer) {.lcnModuleThread.} =
  ## Posted by a worker through `lcn_kit_post`; runs on the module thread,
  ## which it registers first (G465). A spend's outcome is
  ## recorded here, whether or not its handler still waits (§4.3). A v2
  ## read's waiter is woken, and its handler takes the result itself
  ## (`taken`). Otherwise the glue's closed mark is tested first, inside
  ## `lbgTake`.
  let id = cast[uint64](payload)
  {.cast(gcsafe).}:
    let w = current
    if not w.isNil:
      if id != 0 and id == w.writeJob:
        w.writeDone(id)
        return
      if id != 0 and id == w.keyJob:
        w.keyDone(id)
        return
      var job: SpendJob
      if w.spendJobs.pop(id, job):
        w.spendDone(id, job)
        return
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

proc onReported(
    outcome: Result[LogosNSRuntimeControlReportFailureResponse, InvocationFailure],
    user: pointer,
) {.nimcall, gcsafe, raises: [].} =
  ## `report_failure`'s completion, decoded by the SDK and run on the module
  ## thread (`RouteSet.prepareRc`, G464): the outcome is kept. No completion
  ## procedure of the module's own reaches the binding, so none registers a
  ## Runtime thread (N-3.4's G339 fix lives in the SDK's marked callback).
  if outcome.isOk:
    reportOutcome.store(ord(ecOk))
  else:
    reportOutcome.store(ord(outcome.error.code))

proc nodeStopped(m: Node, library: string) =
  ## Once: every method answers `node-stopped` from now on, and the Runtime
  ## hears of it through `report_failure` (RUNTIME l.3654; no grant, l.3466).
  if m.stopped:
    return
  m.stopped = true
  let reason = clip("the blockchain node stopped by itself: " & library)
  log(reason)
  let req = LogosNSRuntimeControlReportFailureRequest(reason: Opt.some(reason))
  if m.routes.isNil:
    let made = newRouteSet(m.services)
    if made.isErr:
      log("report_failure was not prepared: " & $made.error)
      return
    m.routes = made.get
  let prepared = m.routes.prepareRc(
    "report_failure", req, LogosNSRuntimeControlReportFailureResponse, onReported
  )
  if prepared.isErr:
    log("report_failure was not prepared: " & $prepared.error)
    return
  prepared.get.submit()

proc refusal(m: Node, r: JobResult): (string, string) =
  ## The contract's `code` and the module's own `reason` for a refused call;
  ## the library's message goes to the log (§3.6, "Library text").
  if r.code == StatusNodeStopped or r.code == -2:
    m.nodeStopped(r.libraryText)
    (codeNodeStopped, "the node has stopped")
  elif refusedForFunds(r.libraryText):
    log("the wallet cannot fund the call: " & r.libraryText)
    (codeSpendRefused, "the wallet does not hold enough spendable funds")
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

proc noteCall(m: Node, name: string, ms: float) =
  ## [IMPL] The long calls' own times, the last 64 per method (§4.7; T15).
  var l = m.callMs.getOrDefault(name)
  l.add ms
  if l.len > 64:
    l.delete(0)
  m.callMs[name] = l

proc taken[T](
    m: Node,
    id: uint64,
    convert: proc(r: LbgResult): Result[T, ReadError] {.nimcall, gcsafe, raises: [].},
    notFound: NotFoundAs,
    callName = "",
): Taken[T] =
  ## The done job's result, taken, mapped and released, in this plain proc
  ## (reads.nim: no `importc` struct in a case object). A long call's time is
  ## kept under `callName`.
  var r: LbgResult
  if lbgTake(id, addr r) != 1:
    return
      Taken[T](state: tsRefused, code: codeNodeStopped, reason: "the node is stopping")
  defer:
    lbgRelease(addr r)
  if callName.len > 0:
    m.noteCall(callName, float(r.call_ms))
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
    callName = "",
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
  let t = taken[V](m, waited.get, convert, notFound, callName)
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

# The spend records' writes (§4.4) ---------------------------------------------------

proc idleCheck(m: Node) =
  ## Destroy's wait ends with no spend running or starting and no write.
  if m.spendJobs.len == 0 and m.starting == 0 and m.writeJob == 0 and not m.idle.isNil and
      not m.idle.finished():
    m.idle.complete()

proc noteWritten(m: Node, w: Result[void, string]) =
  ## The dirty mark: a failed write leaves the file behind the table until a
  ## later one succeeds (`noteBlock` writes again at each processed block).
  ## The first failure and the recovery are logged, not each retry.
  if w.isErr:
    if m.writesFailed == 0:
      log(
        "the spend records were not written (each processed block tries again): " &
          w.error
      )
    inc m.writesFailed
  elif m.writesFailed > 0:
    log("the spend records are written again, after " & $m.writesFailed & " failed")
    m.writesFailed = 0

proc startWrite(m: Node) =
  ## [IMPL] The records as they are now, to the glue's store worker: the
  ## writes passed §4.4's 5 ms on framework.lan (p95 6.16 ms, max 12.69), so
  ## only the encoding stays on the module thread. When the glue takes no job
  ## (closed, or its table full) the write runs here, as before.
  let bytes = m.book.encoded()
  let path = m.book.path
  var a = LbgArgs(text: cstring(path), data_len: csize_t(bytes.len))
  if bytes.len > 0:
    a.data = unsafeAddr bytes[0]
  let id = lbgSubmitWith(lbgWriteDurable, lbgStore, addr a)
  if id != 0:
    m.writeJob = id
    return
  let w = m.book.save()
  m.noteWritten(w)
  var waiters: seq[WriteDone]
  swap(waiters, m.writeThen)
  for f in waiters:
    f(w)

proc persist(m: Node, then: WriteDone = nil) =
  ## A write of the records that starts after this call; `then`, when given,
  ## gets its outcome. One write at a time: a change while one runs goes into
  ## the next, which takes every waiter that came meanwhile. The writes keep
  ## the order of the changes, and the last one has them all.
  if m.writeJob != 0:
    m.writeAgain = true
    if not then.isNil:
      m.nextThen.add then
    return
  if not then.isNil:
    m.writeThen.add then
  m.startWrite()

proc persisted(m: Node): Future[Result[void, string]] =
  ## `persist`, awaited.
  let f = newFuture[Result[void, string]]("blockchain spend record")
  m.persist(
    proc(w: Result[void, string]) =
      if not f.finished():
        f.complete(w)
  )
  f

proc writeDone(m: Node, id: uint64) =
  ## The store worker's write ended: its waiters get the outcome, and the
  ## next write starts if the records changed meanwhile.
  var r: LbgResult
  var w: Result[void, string]
  if lbgTake(id, addr r) == 1:
    m.book.noteWrite(float(r.call_ms))
    if r.code == StatusOk:
      w = Result[void, string].ok()
    else:
      w = Result[void, string].err(r.message.text)
    lbgRelease(addr r)
  else:
    w = Result[void, string].err("the write's result is gone")
  m.noteWritten(w)
  m.writeJob = 0
  var waiters: seq[WriteDone]
  swap(waiters, m.writeThen)
  if m.writeAgain:
    m.writeAgain = false
    swap(m.writeThen, m.nextThen)
    m.startWrite()
  for f in waiters:
    f(w)
  m.idleCheck()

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

proc noteBlock(m: Node, b: BlockchainNewBlockEvent) =
  ## [IMPL] `included` (§4.4): each submitted spend this block carries, by
  ## its transaction's hash. The last blocks are kept, so a block processed
  ## before its spend's call returned still marks it (`markSeen`).
  m.seen.add SeenBlock(header: b.header_id, slot: b.slot, hashes: b.transactions)
  if m.seen.len > recentBlocks:
    m.seen.delete(0)
  var changed = false
  for h in b.transactions:
    if m.book.markIncluded(h, b.header_id, b.slot):
      changed = true
  if changed or m.writesFailed > 0:
    m.persist()

proc onEvent(payload: pointer) {.lcnModuleThread.} =
  ## Posted by a subscription's callback through `lcn_kit_post`; runs on the
  ## module thread, which it registers first (G465). One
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
    m.noteBlock(p.get.newBlock.get)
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
    ## metrics off, T13), `block_stream_faults`, `lib_stream_faults` (T14),
    ## `long_slow_ms=<n>` (every long job first sleeps, T7, T16),
    ## `spend_keep_ms=<n>` (the records' ten-minute minimum, T15),
    ## `spend_cap=<n>` (the record table's size, T15),
    ## `withdraw_stub=<64 hex>:<epoch>` (`blend_withdraw` answers that stock
    ## success in place of the library's call, G479's condition 4),
    ## `channel_deposit_stock=1` (`channel_deposit`'s guard is off, so the
    ## library's entry is called: T19's tripwire), `key_pause_ms=<n>` (a
    ## key job pauses before its rename, T17) and `key_dir_sync_fail=flush` or
    ## `=open` (after a key job's rename the directory's flush fails, or its
    ## first open does, T17).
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
        of "long_slow_ms":
          lbgTestLongSlow(uint32(parseInt(kv[1])))
        of "key_pause_ms":
          lbgTestKeyPause(uint32(parseInt(kv[1])))
        of "key_dir_sync_fail":
          lbgTestKeyDirFail(
            case kv[1]
            of "flush": 1
            of "open": 2
            else: 0
          )
        of "spend_keep_ms":
          m.spendKeepMs = int64(parseInt(kv[1]))
        of "spend_cap":
          m.spendCapHook = parseInt(kv[1])
        of "channel_deposit_stock":
          m.depositStock = kv[1] == "1"
        of "withdraw_stub":
          let f = kv[1].split(':')
          if f.len == 2 and f[0].len == 64:
            var h: array[32, uint8]
            for i in 0 ..< 32:
              h[i] = uint8(parseHexInt(f[0][2 * i .. 2 * i + 1]))
            lbgTestWithdrawStub(addr h[0], uint32(parseInt(f[1])))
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
  # [IMPL] The spend records (§4.4), before the node can spend: a record
  # left `running` is `interrupted` from now on.
  var keep = spendKeepMs.int64
  when defined(lcnTestHooks):
    if m.spendKeepMs > 0:
      keep = m.spendKeepMs
  let loaded = load(sd, keep)
  if loaded.isErr:
    m.teardown()
    return R.err(moduleError(clip("the spend records: " & loaded.error)))
  m.book = loaded.get[0]
  when defined(lcnTestHooks):
    if m.spendCapHook > 0:
      m.book.cap = m.spendCapHook
  if loaded.get[1] > 0:
    log(
      $loaded.get[1] & " spend(s) were running when the last process ended: " &
        "interrupted, their outcome unknown"
    )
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

proc writeSpendReport(m: Node) =
  when defined(lcnTestHooks):
    # The measurements (§4.4, §4.7; T15): each spend's library call times and
    # the record's writes.
    var calls, writes: seq[string]
    for x in m.book.writeMs:
      writes.add formatFloat(x, ffDecimal, 3)
    for name, l in m.callMs:
      var parts: seq[string]
      for x in l:
        parts.add formatFloat(x, ffDecimal, 1)
      calls.add name & "=" & parts.join(",")
    try:
      writeFile(
        m.stateDir / "lcn-test-hooks.spends",
        "writes=" & $m.book.writes & " last_write_ms=" &
          formatFloat(m.book.lastWriteMs, ffDecimal, 3) & " max_write_ms=" &
          formatFloat(m.book.maxWriteMs, ffDecimal, 3) & " max_encode_ms=" &
          formatFloat(m.book.maxEncodeMs, ffDecimal, 3) & " records=" &
          $m.book.records.len & " write_ms=" & writes.join(",") & "\n" & calls.join(
          "\n"
        ) & "\n",
      )
    except IOError:
      discard

proc cancelQueuedSpend(m: Node, id: uint64): bool

proc destroyModule(m: Node): Future[void] {.async: (raises: []).} =
  # 0. [IMPL] §4.3 (Fable's S1): no new spend starts; a queued one is
  # removed and recorded `cancelled`; the running one is waited for, and its
  # outcome recorded, before the glue's destroy, and so is every records
  # write on the store worker (§4.4). Posted callbacks still run
  # while `destroyModule` does (G437). `interrupted` then means a kill.
  m.closing = true
  var ids: seq[uint64]
  for id in m.spendJobs.keys:
    ids.add id
  for id in ids:
    discard m.cancelQueuedSpend(id)
  while m.spendJobs.len > 0 or m.starting > 0 or m.writeJob != 0:
    let f = newFuture[void]("blockchain destroy: the running spend")
    m.idle = f
    try:
      await f
    except CancelledError:
      break
    except CatchableError:
      break
  m.idle = nil
  m.writeSpendReport()
  # 1. The watchdog.
  if not m.watch.isNil:
    await m.watch.cancelAndWait()
  # A report still in flight is ended before the binding goes away; a
  # completion already queued for this thread is dropped there (G339).
  if not m.routes.isNil:
    let closed = m.routes.close()
    if closed.isErr:
      log("report_failure's call was not released: " & $closed.error)
    m.routes = nil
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
  if address in m.addedKeys:
    # §4.5: a key method added it since this start; the wallet holds it from
    # the next one.
    return ok(
      unavailableAs(
        T, codeKeyNotLoaded,
        "the key was added since this start: the next start loads it",
      )
    )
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

# N-5.2's spends (stepN-5-plan.md §4.3, §4.4; Q1 (a)) ------------------------------

type
  SpendAnswerKind = enum
    saRefused
    saCancelled
    saDone

  SpendAnswer = object
    case kind: SpendAnswerKind
    of saRefused:
      code, reason: string
    of saCancelled:
      discard
    of saDone:
      outcome: SpendOutcome
      hash: seq[byte]
      unlocksAtEpoch: uint32

func reasonOf(code: string): string =
  case code
  of codeSpendRefused:
    "the wallet does not hold enough spendable funds"
  of codeChannelUnknown:
    "the node does not know the channel"
  of codeIdReused:
    "the request id was used for another request"
  of codeInFlight:
    "the spend with this request id is running"
  of codeInterrupted:
    "the spend with this request id was interrupted: its outcome is unknown"
  of codeCancelled:
    "the spend was cancelled before it started; nothing was spent"
  of codeNoRewards:
    "there is nothing to claim"
  of codeRecordFailed:
    "the spend's record cannot be written; nothing was spent"
  of codeBusy:
    "the module is busy"
  of codeNodeStopped:
    "the node has stopped"
  of codeBadRequest:
    "an argument is out of the module's bounds"
  else:
    "the library refused the call"

func refusedAs(code: string, reason = ""): SpendAnswer =
  SpendAnswer(
    kind: saRefused,
    code: code,
    reason: (if reason.len > 0: reason else: reasonOf(code)),
  )

func recordedAnswer(r: SpendRecord): SpendAnswer =
  ## What a reused id with the same request finds (§4.4, Fable's S4).
  case r.state
  of ssRunning:
    refusedAs(codeInFlight)
  of ssInterrupted:
    refusedAs(codeInterrupted)
  of ssFailed:
    refusedAs(r.code)
  of ssDone:
    SpendAnswer(
      kind: saDone, outcome: r.outcome, hash: r.hash, unlocksAtEpoch: r.unlocksAtEpoch
    )

proc markSeen(m: Node, i: int) =
  ## A block processed before the spend's call returned; the caller writes.
  let r = m.book.records[i]
  for b in m.seen:
    for h in b.hashes:
      if h == r.hash:
        discard m.book.markIncluded(h, b.header, b.slot)
        return

proc spendCode(m: Node, kind: cint, r: LbgResult): string =
  ## A refused spend's code; the library's text goes to the log.
  let text = r.message.text
  if r.code == StatusNodeStopped or r.code == lbgNoNode:
    m.nodeStopped(text)
    codeNodeStopped
  elif kind == lbgPowClaim and r.code == StatusNotFound:
    codeNoRewards
  elif refusedForFunds(text):
    log("the wallet cannot fund a spend: " & text)
    codeSpendRefused
  else:
    log("the library refused a spend (" & $r.code & "): " & text)
    codeLibraryError

proc answerAfterWrite(m: Node, waiter: Future[void], what: string) =
  ## The record written, then the handler that waits on it.
  m.persist(
    proc(w: Result[void, string]) =
      if w.isErr:
        log(
          what & " was not written (it reads `interrupted` after a restart): " & w.error
        )
      if not waiter.finished():
        waiter.complete()
  )

proc spendDone(m: Node, id: uint64, job: SpendJob) =
  ## The spend's outcome into its record, on the module thread; once that is
  ## written, its handler, if it still waits, and destroy, if it waits.
  var r: LbgResult
  var recorded = false
  if lbgTake(id, addr r) == 1:
    m.noteCall(job.name, float(r.call_ms))
    let i = m.book.find(job.rid)
    if i < 0:
      log("a spend ended with no record: " & job.name)
    else:
      if r.code == StatusOk:
        let outcome =
          if job.kind == lbgBlendJoin:
            soDeclared
          elif job.kind == lbgBlendWithdraw:
            soWithdrawn
          else:
            soSubmitted
        m.book.finishDone(
          i, outcome, r.hash, uint32(min(r.value, uint64(high(uint32))))
        )
        if outcome != soDeclared:
          m.markSeen(i)
      else:
        m.book.finishFailed(i, m.spendCode(job.kind, r))
      m.answerAfterWrite(job.waiter, "a spend's record")
      recorded = true
    lbgRelease(addr r)
  else:
    log("a spend's result is gone: its record stays `running`")
  if not recorded and not job.waiter.finished():
    job.waiter.complete()
  m.idleCheck()

proc cancelQueuedSpend(m: Node, id: uint64): bool =
  ## §4.3: a spend still queued never runs, and its record says `cancelled`.
  if lbgCancelQueued(id) != 1:
    return false
  var job: SpendJob
  if m.spendJobs.pop(id, job):
    let i = m.book.find(job.rid)
    if i >= 0:
      m.book.finishFailed(i, codeCancelled)
      m.answerAfterWrite(job.waiter, "a cancelled spend's record")
    elif not job.waiter.finished():
      job.waiter.complete()
  m.idleCheck()
  true

proc spend(
    m: Node,
    name: string,
    rid: seq[byte],
    request: CborValue,
    kind: cint,
    args: LbgArgs,
    channel: seq[byte] = @[],
): Future[SpendAnswer] {.async: (raises: []).} =
  ## One spend (§4.4): the id against the records, the guards, the record
  ## written `running`, the job on the long worker, and the recorded outcome.
  ## From the second look at the records to `begin` nothing awaits, so two
  ## calls with one id never both start: from `begin` on, the id answers
  ## `in-flight`.
  if m.closing:
    return refusedAs(codeNodeStopped, "the node is stopping")
  if m.stopped:
    return refusedAs(codeNodeStopped)
  if rid.len != requestIdLen:
    return refusedAs(codeBadRequest, "the request id is not 16 bytes")
  let digest = digestOf(name, request)
  block:
    let (lk, i) = m.book.lookup(rid, digest)
    if lk == lkReused:
      return refusedAs(codeIdReused)
    if lk != lkNone:
      return recordedAnswer(m.book.records[i])
  if channel.len > 0:
    # [IMPL] A deposit into a channel the node does not know is refused
    # before the library is called: the mempool would take it and the
    # ledger refuse it (F5). A guard, not a guarantee.
    type C = BlockchainChannelStateResponse
    var a = LbgArgs(has_a: 1, max_big: maxChannelJson)
    if not put32(a.a, channel):
      return refusedAs(codeBadRequest)
    let st = await serveRead[C, typeof(C().arm_Ok)](
      m, lbgChannelState, a, mapChannelState, nfArm
    )
    if st.isErr:
      if st.error.code == ecCancelled:
        return SpendAnswer(kind: saCancelled)
      return refusedAs(codeLibraryError)
    case st.get.kind
    of BlockchainChannelStateResponseKind.Not_found:
      return refusedAs(codeChannelUnknown)
    of BlockchainChannelStateResponseKind.Unavailable:
      return refusedAs(st.get.arm_Unavailable.code, st.get.arm_Unavailable.reason)
    of BlockchainChannelStateResponseKind.Ok:
      discard
    if m.closing or m.stopped:
      return refusedAs(codeNodeStopped, "the node is stopping")
  let (lk, i) = m.book.lookup(rid, digest)
  if lk == lkReused:
    return refusedAs(codeIdReused)
  if lk != lkNone:
    return recordedAnswer(m.book.records[i])
  # [IMPL] `busy`: the long queue's room counts the spends awaiting their
  # `running` write too, since each of them takes a place in it next.
  if not m.book.hasRoom(nowMs()) or int(lbgLongRoom()) <= m.starting:
    return refusedAs(codeBusy)
  let begun = m.book.begin(rid, digest)
  if begun.isErr:
    log("a spend's record cannot be made: " & begun.error)
    return refusedAs(codeRecordFailed)
  # The record `running` on the medium before the library is called, written
  # on the store worker; destroy waits for a spend here (`starting`).
  inc m.starting
  var written: Result[void, string]
  var cancelled = false
  try:
    written = await m.persisted()
  except CancelledError:
    cancelled = true
  except CatchableError as e:
    written = Result[void, string].err(e.msg)
  dec m.starting
  if cancelled or m.closing or m.stopped:
    # Never started: recorded `cancelled`, as a queued spend's is (§4.3),
    # or `node-stopped` when the node stopped meanwhile.
    let code = (if cancelled or m.closing: codeCancelled else: codeNodeStopped)
    let j = m.book.find(rid)
    if j >= 0:
      m.book.finishFailed(j, code)
      m.persist()
    m.idleCheck()
    if cancelled:
      return SpendAnswer(kind: saCancelled)
    return refusedAs(code)
  if written.isErr:
    # Nothing was spent: the record goes, and the id is free again.
    log("a spend's record cannot be written: " & written.error)
    m.book.drop(rid)
    m.persist()
    m.idleCheck()
    return refusedAs(codeRecordFailed)
  var a = args
  let id = lbgSubmitWith(kind, lbgLong, addr a)
  if id == 0:
    # Not queued, so nothing is spent: the record goes and the id is free
    # again, so `busy` leaves no record behind (the glue closed, or its table
    # is full).
    m.book.drop(rid)
    m.persist()
    m.idleCheck()
    return refusedAs(codeBusy)
  let waiter = newFuture[void]("blockchain spend")
  m.spendJobs[id] = SpendJob(rid: rid, name: name, kind: kind, waiter: waiter)
  try:
    await waiter
  except CancelledError:
    # §4.3: never abandoned. Queued, it is removed and recorded `cancelled`;
    # running, it finishes and its outcome is recorded then (`spendDone`).
    # The caller's Runtime has answered CANCELLED already.
    discard m.cancelQueuedSpend(id)
    return SpendAnswer(kind: saCancelled)
  except CatchableError:
    return SpendAnswer(kind: saCancelled)
  let j = m.book.find(rid)
  if j < 0:
    return refusedAs(codeLibraryError)
  return recordedAnswer(m.book.records[j])

template spendResponse(T: typedesc, a: SpendAnswer): untyped =
  block:
    var res: Result[T, InvocationFailure]
    case a.kind
    of saCancelled:
      res = Result[T, InvocationFailure].err(failure(ecCancelled, "cancelled"))
    of saRefused:
      res = Result[T, InvocationFailure].ok(unavailableAs(T, a.code, a.reason))
    of saDone:
      when compiles(typeof(T().kind).Declared):
        res = Result[T, InvocationFailure].ok(
          T(
            kind: typeof(T().kind).Declared,
            arm_Declared: typeof(T().arm_Declared)(declaration_id: a.hash),
          )
        )
      elif compiles(typeof(T().kind).Withdrawn):
        res = Result[T, InvocationFailure].ok(
          T(
            kind: typeof(T().kind).Withdrawn,
            arm_Withdrawn: typeof(T().arm_Withdrawn)(
              tx_hash: a.hash, unlocks_at_epoch: a.unlocksAtEpoch
            ),
          )
        )
      else:
        res = Result[T, InvocationFailure].ok(
          T(
            kind: typeof(T().kind).Submitted,
            arm_Submitted: typeof(T().arm_Submitted)(tx_hash: a.hash),
          )
        )
    res

func flatKeys(l: seq[seq[byte]], hi: int): Opt[seq[byte]] =
  ## 1 to `hi` entries of 32 bytes, back to back, as the glue copies them.
  if l.len < 1 or l.len > hi:
    return Opt.none(seq[byte])
  var o = newSeqOfCap[byte](32 * l.len)
  for k in l:
    if k.len != 32:
      return Opt.none(seq[byte])
    o.add k
  Opt.some(o)

const maxFundingKeys = 32 ## [IMPL] a spend's funding keys, and its notes

proc transfer_funds(
    m: Node, request: BlockchainTransferFundsRequest, inv: Invocation
): Future[Result[BlockchainTransferFundsResponse, InvocationFailure]] {.
    async: (raises: [])
.} =
  type T = BlockchainTransferFundsResponse
  var args = LbgArgs(has_a: 1, has_c: 1, n1: request.amount)
  if not put32(args.a, request.change_public_key) or
      not put32(args.c, request.recipient_public_key) or not args.putTip(request.tip):
    return ok(badRequest(T))
  var keys = flatKeys(request.funding_public_keys, maxFundingKeys).valueOr:
    return
      ok(unavailableAs(T, codeBadRequest, "funding_public_keys holds 1 to 32 keys"))
  args.list = addr keys[0]
  args.nlist = csize_t(request.funding_public_keys.len)
  let a = await m.spend(
    "transfer_funds", request.request_id, request.toCbor, lbgTransfer, args
  )
  return spendResponse(T, a)

proc channel_deposit(
    m: Node, request: BlockchainChannelDepositRequest, inv: Invocation
): Future[Result[BlockchainChannelDepositResponse, InvocationFailure]] {.
    async: (raises: [])
.} =
  type T = BlockchainChannelDepositResponse
  # [G479] (b′) The guard: with logos-blockchain e0d79cc25 the library's
  # entry builds a transaction no block can hold (ISSUES.md 218: the
  # transfer's outputs equal its inputs, so its balance is 0, and the ledger
  # refuses a balance below the gas cost, ledger/src/lib.rs:484). Its
  # answer, `submitted`, would be false, so the module refuses every call
  # here, before the channel guard and before the spend record: nothing is
  # attempted and the id stays free. The premise is a gas cost above zero;
  # it holds from genesis, since the storage price starts at 1
  # (core/src/mantle/transactions/gas.rs:9) and a transaction has a size.
  # T19's tripwire calls the stock entry (the `channel_deposit_stock` hook)
  # and fails at the bump that fixes it: then this guard goes.
  when defined(lcnTestHooks):
    let guarded = not m.depositStock
  else:
    const guarded = true # no hook in a release build
  if guarded:
    return ok(
      unavailableAs(
        T,
        codeUnsupported,
        "the library's amount-based deposit cannot land a transaction (ISSUES.md 218); " &
          "use channel_deposit_with_notes",
      )
    )
  var args = LbgArgs(has_a: 1, has_c: 1, n1: request.amount)
  if not put32(args.a, request.channel_id) or
      not put32(args.c, request.funding_public_key) or not args.putTip(request.tip):
    return ok(badRequest(T))
  var meta = request.metadata
  if meta.len > lbgMaxBlob:
    return ok(unavailableAs(T, codeBadRequest, "metadata is over 1024 bytes"))
  if meta.len > 0:
    args.blob = addr meta[0]
    args.blob_len = csize_t(meta.len)
  let a = await m.spend(
    "channel_deposit", request.request_id, request.toCbor, lbgDeposit, args,
    request.channel_id,
  )
  return spendResponse(T, a)

proc channel_deposit_with_notes(
    m: Node, request: BlockchainChannelDepositWithNotesRequest, inv: Invocation
): Future[Result[BlockchainChannelDepositWithNotesResponse, InvocationFailure]] {.
    async: (raises: [])
.} =
  type T = BlockchainChannelDepositWithNotesResponse
  var args = LbgArgs(has_a: 1, has_c: 1, n1: request.max_tx_fee)
  if not put32(args.a, request.channel_id) or
      not put32(args.c, request.change_public_key) or not args.putTip(request.tip):
    return ok(badRequest(T))
  var keys = flatKeys(request.funding_public_keys, maxFundingKeys).valueOr:
    return
      ok(unavailableAs(T, codeBadRequest, "funding_public_keys holds 1 to 32 keys"))
  var notes = flatKeys(request.input_note_ids, maxFundingKeys).valueOr:
    return ok(unavailableAs(T, codeBadRequest, "input_note_ids holds 1 to 32 note ids"))
  var meta = request.metadata
  if meta.len > lbgMaxBlob:
    return ok(unavailableAs(T, codeBadRequest, "metadata is over 1024 bytes"))
  args.list = addr keys[0]
  args.nlist = csize_t(request.funding_public_keys.len)
  args.list2 = addr notes[0]
  args.nlist2 = csize_t(request.input_note_ids.len)
  if meta.len > 0:
    args.blob = addr meta[0]
    args.blob_len = csize_t(meta.len)
  let a = await m.spend(
    "channel_deposit_with_notes", request.request_id, request.toCbor, lbgDepositNotes,
    args, request.channel_id,
  )
  return spendResponse(T, a)

proc leader_claim(
    m: Node, request: BlockchainLeaderClaimRequest, inv: Invocation
): Future[Result[BlockchainLeaderClaimResponse, InvocationFailure]] {.
    async: (raises: [])
.} =
  type T = BlockchainLeaderClaimResponse
  let a = await m.spend(
    "leader_claim", request.request_id, request.toCbor, lbgLeaderClaim, LbgArgs()
  )
  return spendResponse(T, a)

proc pow_claim(
    m: Node, request: BlockchainPowClaimRequest, inv: Invocation
): Future[Result[BlockchainPowClaimResponse, InvocationFailure]] {.async: (raises: []).} =
  type T = BlockchainPowClaimResponse
  var args = LbgArgs()
  if request.claim_address.isSome:
    args.has_a = 1
    if not put32(args.a, request.claim_address.get):
      return ok(badRequest(T))
  let a =
    await m.spend("pow_claim", request.request_id, request.toCbor, lbgPowClaim, args)
  return spendResponse(T, a)

proc blend_join_as_core_node(
    m: Node, request: BlockchainBlendJoinAsCoreNodeRequest, inv: Invocation
): Future[Result[BlockchainBlendJoinAsCoreNodeResponse, InvocationFailure]] {.
    async: (raises: [])
.} =
  type T = BlockchainBlendJoinAsCoreNodeResponse
  let locator = request.locator
  if locator.len == 0 or locator.len > maxLocator or '\0' in locator:
    return
      ok(unavailableAs(T, codeBadRequest, "the locator is not 1 to 512 bytes of text"))
  var args = LbgArgs(text: cstring(locator))
  if request.service_note_id.isSome:
    args.has_a = 1
    if not put32(args.a, request.service_note_id.get):
      return ok(badRequest(T))
  let a = await m.spend(
    "blend_join_as_core_node", request.request_id, request.toCbor, lbgBlendJoin, args
  )
  return spendResponse(T, a)

proc blend_withdraw(
    m: Node, request: BlockchainBlendWithdrawRequest, inv: Invocation
): Future[Result[BlockchainBlendWithdrawResponse, InvocationFailure]] {.
    async: (raises: [])
.} =
  ## At e0d79cc25 the library's entry always refuses (ISSUES.md 217): its
  ## epoch lookup asks for the tip's own slot. Wrapped as it is (the owner's
  ## rule of 2026-11-22): `library-error`, and the record says so.
  type T = BlockchainBlendWithdrawResponse
  let a = await m.spend(
    "blend_withdraw", request.request_id, request.toCbor, lbgBlendWithdraw, LbgArgs()
  )
  return spendResponse(T, a)

proc wallet_fund_tx(
    m: Node, request: BlockchainWalletFundTxRequest, inv: Invocation
): Future[Result[BlockchainWalletFundTxResponse, InvocationFailure]] {.
    async: (raises: [])
.} =
  ## The library's `wallet_fund_tx`, on the long worker beside the spends: it
  ## reserves its funding notes (for 10 blocks of LIB progress when nothing
  ## submits them) and proves the fee transfer. It submits nothing, so it
  ## has no record.
  type T = BlockchainWalletFundTxResponse
  if request.ops.len > maxOpsPerTx - 1:
    return ok(unavailableAs(T, codeBadRequest, "more than 254 operations"))
  if request.change_public_key.len != 32 or
      (request.tip.isSome and request.tip.get.len != 32) or
      flatKeys(request.funding_public_keys, maxFundingKeys).isNone:
    return ok(badRequest(T))
  let text = renderFundRequest(request)
  let args = LbgArgs(text: cstring(text), max_big: maxFundJson)
  return await serveRead[T, typeof(T().arm_Ok)](
    m, lbgWalletFund, args, mapFunded, callName = "wallet_fund_tx"
  )

proc submitted(
    m: Node, id: uint64
): Result[BlockchainSubmitSignedTransactionResponse, InvocationFailure] =
  type T = BlockchainSubmitSignedTransactionResponse
  var r: LbgResult
  if lbgTake(id, addr r) != 1:
    return ok(unavailableAs(T, codeNodeStopped, "the node is stopping"))
  defer:
    lbgRelease(addr r)
  m.noteCall("submit_signed_transaction", float(r.call_ms))
  if r.code != StatusOk:
    let (code, reason) = m.refusal(r.toJobResult)
    return ok(unavailableAs(T, code, reason))
  ok(
    T(
      kind: BlockchainSubmitSignedTransactionResponseKind.Submitted,
      arm_Submitted: typeof(T().arm_Submitted)(tx_hash: @(r.hash)),
    )
  )

proc submit_signed_transaction(
    m: Node, request: BlockchainSubmitSignedTransactionRequest, inv: Invocation
): Future[Result[BlockchainSubmitSignedTransactionResponse, InvocationFailure]] {.
    async: (raises: [])
.} =
  ## Adds a signed transaction to the mempool. The same transaction again is
  ## harmless, so it carries no `request_id` and has no record.
  type T = BlockchainSubmitSignedTransactionResponse
  if m.stopped:
    return ok(unavailableAs(T, codeNodeStopped, "the node has stopped"))
  if request.transaction.ops.len > maxOpsPerTx:
    return ok(unavailableAs(T, codeBadRequest, "more than 255 operations"))
  let text = renderTransaction(request.transaction)
  let waited = await m.wait(lbgSubmitTx, LbgArgs(text: cstring(text)), lbgLong)
  if waited.isErr:
    if waited.error.code == ecNotReady:
      return ok(unavailableAs(T, codeBusy, "the module is busy"))
    return err(waited.error)
  return m.submitted(waited.get)

proc spend_status(
    m: Node, request: BlockchainSpendStatusRequest, inv: Invocation
): Future[Result[BlockchainSpendStatusResponse, InvocationFailure]] {.
    async: (raises: [])
.} =
  ## The record of one spend, by its id alone (§4.4). It reads the module's
  ## table, never the library, so it answers after the node stopped too.
  type
    T = BlockchainSpendStatusResponse
    K = BlockchainSpendStatusResponseKind

  if request.request_id.len != requestIdLen:
    return ok(unavailableAs(T, codeBadRequest, "the request id is not 16 bytes"))
  let i = m.book.find(request.request_id)
  if i < 0:
    return ok(T(kind: K.Unknown))
  let r = m.book.records[i]
  case r.state
  of ssRunning:
    return ok(T(kind: K.Running))
  of ssInterrupted:
    return ok(T(kind: K.Interrupted))
  of ssFailed:
    return ok(T(kind: K.Failed, arm_Failed: typeof(T().arm_Failed)(code: r.code)))
  of ssDone:
    if r.included:
      return ok(
        T(
          kind: K.Included,
          arm_Included: typeof(T().arm_Included)(
            tx_hash: r.hash, header_id: r.headerId, slot: r.slot
          ),
        )
      )
    case r.outcome
    of soSubmitted, soNone:
      return ok(
        T(kind: K.Submitted, arm_Submitted: typeof(T().arm_Submitted)(tx_hash: r.hash))
      )
    of soWithdrawn:
      return ok(
        T(
          kind: K.Withdrawn,
          arm_Withdrawn: typeof(T().arm_Withdrawn)(
            tx_hash: r.hash, unlocks_at_epoch: r.unlocksAtEpoch
          ),
        )
      )
    of soDeclared:
      return ok(
        T(
          kind: K.Declared,
          arm_Declared: typeof(T().arm_Declared)(declaration_id: r.hash),
        )
      )

# N-5.3's key methods (stepN-5-plan.md §4.5; Q2 (c); G473) ---------------------------

proc wakeKeyTurns(m: Node) =
  let turns = move m.keyTurns
  for f in turns:
    if not f.finished():
      f.complete()

func leftNote(r: LbgResult): string =
  ## A placed key that was read stays where it is after a refusal. The reason
  ## never says to remove it: it may be the key's only copy.
  if r.value != 0: "; the key file is left in place" else: ""

proc countAdded(m: Node, job: KeyJob, r: LbgResult): Opt[AddedKey] =
  ## The new keystore's id and key for the job's title, from the glue's
  ## read-back; a zk key new to the keystore is counted as added, so its
  ## wallet reads answer `key-not-loaded` until the next start.
  let section = parsePublicSection(
    if r.big.isNil:
      ""
    else:
      $r.big
  )
  let id = section.idOf(job.title)
  let key = (if id.isSome: hexKey(id.get) else: Opt.none(seq[byte]))
  if key.isNone:
    return Opt.none(AddedKey)
  # A zk key the keystore held already, under another title, is the
  # wallet's already.
  if job.zk and section.titlesHolding(id.get) == 1:
    m.addedKeys.add key.get
  Opt.some((id: id.get, key: key.get))

proc keyAnswer(m: Node, job: KeyJob, r: LbgResult) =
  ## The job's result as the method's answer, on the module thread. The glue
  ## hands back no secret: its messages are its own (lbglue.h).
  let message = r.message.text
  if r.code == StatusOk:
    if message.len > 0:
      log("a key method: " & message)
    let added = m.countAdded(job, r)
    if added.isNone:
      m.unmappedLog("the new keystore names no 32-byte key for the title")
      job.code = codeUnmapped
      job.reason = "the key is in the keystore, but its public key cannot be read"
      return
    let made = r.text.text
    if made.len > 0 and cmpIgnoreCase(made, added.get.id) != 0:
      log("generate_key: the library's key id differs from its keystore's")
    job.ok = true
    job.publicKey = added.get.key
    return
  if r.code == lbgKeyNotSynced:
    # The running keystore holds the key; the medium may not. No public key
    # goes out, and the placed file stays (Fable's freeze check, planning's
    # ruling of 2026-11-23).
    log("a key method: " & message)
    if m.countAdded(job, r).isNone:
      m.unmappedLog("the new keystore names no 32-byte key for the title")
    job.code = codeKeystoreNotSynced
    job.reason =
      if job.placed:
        "the key is in the keystore, but its directory was not synced, so a " &
          "power cut may lose it: keep " & keyImportName &
          "; after the next start add it again: title-exists then means the " &
          "key is in, and the file can go"
      else:
        "the key is in the keystore, but its directory was not synced, so a " &
          "power cut may lose it: do not use it; make another under a new title"
    return
  let left = leftNote(r)
  case r.code
  of lbgKeyTitleExists:
    job.code = codeTitleExists
    job.reason = "the keystore holds that title"
  of lbgKeyMissing:
    job.code = codeKeyFileMissing
    job.reason = "no key is placed at " & keyImportName & " in the state directory"
  of lbgKeyUnsafe:
    job.code = codeKeyFileUnsafe
    job.reason = clip(message & left)
  of lbgKeyMalformed:
    job.code = codeKeyFileMalformed
    job.reason = "the placed key is not 64 hex digits and at most one newline" & left
  of lbgIoError, lbgTruncated, lbgNoMemory:
    log("a key method: " & message)
    job.code = codeKeystoreFailed
    job.reason = "the keystore is unchanged" & left
  of StatusNodeStopped, lbgNoNode:
    job.code = codeNodeStopped
    job.reason = "the node is stopping" & left
  else:
    # The library's own refusal: its text is not kept (it could quote the
    # keystore), only its code.
    log("a key method: " & message)
    job.code = codeLibraryError
    job.reason = "the library refused the call" & left

proc keyDone(m: Node, id: uint64) =
  ## The key job's end, on the module thread, whether or not its handler
  ## still waits; then the next key call's turn.
  let job = m.keyRun
  m.keyJob = 0
  m.keyRun = nil
  var r: LbgResult
  if lbgTake(id, addr r) == 1:
    if not job.isNil:
      m.keyAnswer(job, r)
    lbgRelease(addr r)
  elif not job.isNil:
    job.code = codeNodeStopped
    job.reason = "the node is stopping"
  if not job.isNil and not job.done.finished():
    job.done.complete()
  m.wakeKeyTurns()

proc keyMethod(
    m: Node, kind: cint, title: string, keyType: BlockchainKeyType
): Future[Result[KeyJob, InvocationFailure]] {.async: (raises: []).} =
  ## One key method (§4.5): the title checked, then the job on a short
  ## worker once no other key job is running. Never abandoned: cancelled
  ## while queued, it is removed; while running, it ends and its key is
  ## counted (`keyDone`).
  type R = Result[KeyJob, InvocationFailure]
  let zk = keyType.kind == BlockchainKeyTypeKind.Zk
  let job = KeyJob(title: title, zk: zk, placed: kind == lbgAddPlacedKey)
  if m.closing or m.stopped:
    job.code = codeNodeStopped
    job.reason = "the node has stopped"
    return R.ok(job)
  if not validTitle(title):
    job.code = codeBadRequest
    job.reason = "a title is 1 to 64 of A-Z, a-z, 0-9, _ and -"
    return R.ok(job)
  while m.keyJob != 0:
    let f = newFuture[void]("blockchain key turn")
    m.keyTurns.add f
    try:
      await f
    except CancelledError:
      return R.err(failure(ecCancelled, "cancelled"))
    except CatchableError as e:
      return R.err(moduleError(e.msg))
    if m.closing or m.stopped:
      job.code = codeNodeStopped
      job.reason = "the node has stopped"
      return R.ok(job)
  let keystore = keystorePath(m.stateDir)
  let placed = m.stateDir / keyImportName
  var a = LbgArgs(n1: (if zk: 1'u64 else: 0'u64))
  a.text = cstring(keystore)
  a.text2 = cstring(title)
  if job.placed:
    a.text3 = cstring(placed)
  let id = lbgSubmitWith(kind, lbgShort, addr a)
  if id == 0:
    job.code = codeBusy
    job.reason = "the module is busy"
    return R.ok(job)
  job.done = newFuture[void]("blockchain key method")
  m.keyJob = id
  m.keyRun = job
  try:
    await job.done
  except CancelledError:
    if lbgCancelQueued(id) == 1:
      m.keyJob = 0
      m.keyRun = nil
      m.wakeKeyTurns()
    return R.err(failure(ecCancelled, "cancelled"))
  except CatchableError as e:
    return R.err(moduleError(e.msg))
  R.ok(job)

template keyResponse(T: typedesc, j: KeyJob): untyped =
  if j.ok:
    T(
      kind: typeof(T().kind).Next_start_ok,
      arm_Next_start_ok:
        typeof(T().arm_Next_start_ok)(title: j.title, public_key: j.publicKey),
    )
  else:
    unavailableAs(T, j.code, j.reason)

proc generate_key(
    m: Node, request: BlockchainGenerateKeyRequest, inv: Invocation
): Future[Result[BlockchainGenerateKeyResponse, InvocationFailure]] {.
    async: (raises: [])
.} =
  ## A new key, made by the library in the module's keystore (§4.5); the
  ## node holds it from the next start.
  type T = BlockchainGenerateKeyResponse
  let j = await m.keyMethod(lbgGenerateKey, request.title, request.key_type)
  if j.isErr:
    return err(j.error)
  ok(keyResponse(T, j.get))

proc add_placed_key(
    m: Node, request: BlockchainAddPlacedKeyRequest, inv: Invocation
): Future[Result[BlockchainAddPlacedKeyResponse, InvocationFailure]] {.
    async: (raises: [])
.} =
  ## The key the operator placed at `<state_dir>/key-import`, added by title
  ## (Q2 (c), §4.5); the file is overwritten and removed once the keystore
  ## holds it, and the node holds it from the next start.
  type T = BlockchainAddPlacedKeyResponse
  let j = await m.keyMethod(lbgAddPlacedKey, request.title, request.key_type)
  if j.isErr:
    return err(j.error)
  ok(keyResponse(T, j.get))

exportBlockchainModule(Node)
