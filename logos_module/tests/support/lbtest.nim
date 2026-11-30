## What the blockchain module's suites share (tier5-plans/stepN-3-plan.md §6):
## the module library built as a test-hook kit library with strict destroy
## (DECISIONS G438), loaded the way a Runtime does, one in-process stand-in for
## the Runtime (`logos_sdk/testing/kitruntime`, with this file's publish
## recorder and Runtime Control stub), the test configuration and the devnet
## fixture.
##
## Environment:
## - `LCN_CORE`: the logos-core-nim checkout the SDK comes from: installed from it
##   (tools/install_sdk.sh), or read from it when not installed (config.nims);
## - `LBM_LIB_TEST`: the static library's test output
##   (`logos-blockchain-c-static-test`: `lib/`, `include/`, `nix-support/`);
## - `LBM_BUILD_DIR`: where the module libraries go (default `build/kit`);
## - `LBM_SCRATCH`: where state directories go (default a temporary one).
##
## Every node a suite starts is on loopback with static NAT and names
## `127.0.0.1:9` as the time server (`loopback.nim`): no test sends NTP to a
## public server or anything to the LAN's router (§6). `start` refuses any
## other configuration.

import std/[atomics, dynlib, locks, net, os, posix, strutils, times]
import results
import logos_sdk_common/abi/[checks, types]
import logos_sdk_common/commitment/[construct, schema]
import logos_sdk_common/iface/outcome
import logos_sdk_common/contracts/rc_types
import logos_sdk/testing/kitbuild
import logos_sdk_common/testing/kitruntime
import ../../generated/[blockchain_module_types, blockchain_module_configuration_types]
import ../../userconfig
import ./loopback

export results, types, outcome, kitruntime, loopback
export blockchain_module_types, blockchain_module_configuration_types

const
  moduleDir* = currentSourcePath().parentDir.parentDir.parentDir
  moduleName* = "blockchain_module"

let
  libraryDir* = moduleDir.parentDir ## the library clone
  nodeDir* = libraryDir / "nodes" / "node"
  standaloneDeployment* = nodeDir / "standalone-deployment-config.yaml"
  standaloneConfig* = nodeDir / "standalone-node-config.yaml"
  flatDeployment* = moduleDir / "fixtures" / "standalone-deployment-flat.yaml"
    ## the standalone deployment made self-contained (fixtures/flatten.nim, G441)

proc need(name: string): string =
  result = getEnv(name)
  doAssert result.len > 0, name & " is not set (logos_module/README.md, Tests)"

# The module library ------------------------------------------------------------------

type
  InitFn = proc(
    input: ptr LogosModuleInitInput, outContext: ptr ptr LogosModuleContext
  ): LogosResult {.cdecl, gcsafe, raises: [].}
  DestroyFn = proc(module: ptr LogosModuleContext) {.cdecl, gcsafe, raises: [].}

  Module* = object ## The library's exported symbols, as `dlsym` finds them.
    path*: string
    handle: LibHandle
    init: InitFn
    destroy: DestroyFn
    free*: FreeFn
    dispatch*: DispatchFn
    asyncApi*: ptr LogosAsyncProviderApi

proc buildModule*(): string =
  ## The module as a test-hook kit library, strict about destroy, linked with
  ## the kit's export list and the test archive.
  let switches =
    "-d:lbmLib=" & need("LBM_LIB_TEST") & " -d:lcnTestHooks " &
    getEnv("LBM_EXTRA_SWITCHES")
  putEnv("LCN_KIT_SWITCHES", switches)
  let tree = KitTree(
    sources: @[moduleDir],
    generated: @[moduleDir / "generated"],
    build: getEnv("LBM_BUILD_DIR", moduleDir / "build" / "kit"),
  )
  buildKitLibraryIn(tree, "blockchain_impl.nim", moduleName, exports = moduleName)

proc loadModule*(path: string): Module =
  let handle = loadLib(path)
  doAssert handle != nil, "dlopen failed: " & path
  template symbol(T: typedesc, suffix: string): untyped =
    let p = handle.symAddr(cstring("logos_" & moduleName & "_MODULE_" & suffix))
    doAssert p != nil, "missing symbol " & suffix
    cast[T](p)

  result = Module(
    path: path,
    handle: handle,
    init: symbol(InitFn, "init"),
    destroy: symbol(DestroyFn, "destroy"),
    free: symbol(FreeFn, "free"),
    dispatch: symbol(DispatchFn, "dispatch"),
  )
  result.asyncApi = symbol(ModuleAsyncApiFn, "async_api")()

# Events, into fixed storage: the publish callback runs on the kit's publisher
# thread and must not allocate (N-1's publisher-thread rule) -----------------------------

proc cstrcmp(a, b: cstring): cint {.importc: "strcmp", header: "<string.h>".}

const
  maxEvents* = 512
  maxEventBytes = 768
  maxNewBlocks* = 256 ## v2's `new_block_event` (stepN-5-plan.md §4.9)
  maxNewBlockBytes = 16384 ## 32 bytes per transaction hash: about 500 of them
  maxLibEvents* = 256 ## v2's `lib_event`
  maxLibBytes = 128

type Store[N, B: static int] = object
  count: Atomic[int]
  lens: array[N, int]
  data: array[N, array[B, uint8]]

var
  eventsLock: Lock
  eventOverflow: Atomic[int]
  progressStore: Store[maxEvents, maxEventBytes]
  newBlockStore: Store[maxNewBlocks, maxNewBlockBytes]
  libStore: Store[maxLibEvents, maxLibBytes]
  eventState: byte
initLock(eventsLock)

template keep(st: untyped, cborData: ptr UncheckedArray[uint8], n: int) =
  if n > st.data[0].len:
    eventOverflow += 1
  else:
    withLock eventsLock:
      let i = st.count.load
      if i >= st.lens.len:
        eventOverflow += 1
      else:
        st.lens[i] = n
        if n > 0:
          copyMem(addr st.data[i][0], cborData, n)
        st.count.store(i + 1)

proc recordEvent(
    userData: pointer,
    eventName: cstring,
    cborData: ptr UncheckedArray[uint8],
    cborDataLen: csize_t,
): CErrorCode {.cdecl, gcsafe, raises: [].} =
  let n = int(cborDataLen)
  {.cast(gcsafe).}:
    if cstrcmp(eventName, "blockchain.chain_progress_event") == 0:
      keep(progressStore, cborData, n)
    elif cstrcmp(eventName, "blockchain.new_block_event") == 0:
      keep(newBlockStore, cborData, n)
    elif cstrcmp(eventName, "blockchain.lib_event") == 0:
      keep(libStore, cborData, n)
    else:
      eventOverflow += 1
  CErrorCode(0)

proc eventsSeen*(): int =
  progressStore.count.load

proc newBlocksSeen*(): int =
  newBlockStore.count.load

proc libEventsSeen*(): int =
  libStore.count.load

proc eventsRefused*(): int =
  ## Events of no known name, past their bound, or past their store.
  eventOverflow.load

proc clearEvents*() =
  withLock eventsLock:
    progressStore.count.store(0)
    newBlockStore.count.store(0)
    libStore.count.store(0)
  eventOverflow.store(0)

template copied(st: untyped, i: int): seq[byte] =
  var bytes: seq[byte]
  withLock eventsLock:
    doAssert i < st.count.load
    bytes = newSeq[byte](st.lens[i])
    for k in 0 ..< st.lens[i]:
      bytes[k] = st.data[i][k]
  bytes

proc event*(i: int): BlockchainChainProgressEvent =
  BlockchainChainProgressEvent.decode(copied(progressStore, i)).expect(
    "a chain_progress_event"
  )

proc newBlockEvent*(i: int): BlockchainNewBlockEvent =
  BlockchainNewBlockEvent.decode(copied(newBlockStore, i)).expect("a new_block_event")

proc libEvent*(i: int): BlockchainLibEvent =
  BlockchainLibEvent.decode(copied(libStore, i)).expect("a lib_event")

# Runtime Control: a stub that records `report_failure` (T8) ---------------------------

var
  rcLock: Lock
  reportCount*: Atomic[int]
  submitCount*: Atomic[int]
  wrongMethods*: Atomic[int] ## a Runtime Control method other than report_failure
  completions*: Atomic[int] ## completions the stub ran, each on a thread of its own
  reportParams: array[1024, byte] ## the request's bytes; a reason is at most 512 bytes
  reportParamsLen: int
  stubCallVtable: LogosAsyncCallVtable
  stubCallState: byte
  stubCallbacks: LogosAsyncCallbacks ## the prepared call's completion
  stubCompleter: Pthread
  stubCompleterStarted: Atomic[bool]
  stubCompleterDone: Atomic[bool]
initLock(rcLock)

proc stubComplete(arg: pointer): pointer {.noconv.} =
  ## The completion as a Runtime's thread runs it: on a thread neither Nim
  ## runtime created, which has run no entry of the module library, with a
  ## failure status whose message the module copies, so it allocates there
  ## (G339). Nothing here allocates; `pthread_create` ordered the callbacks'
  ## store before this read.
  let cb = cast[ptr LogosAsyncCallbacks](arg)
  if cb.complete != nil:
    cb.complete(
      cb.userData,
      LogosResult(
        code: CErrorCode(ord(ecNotReady)), message: "the test stub's completion"
      ),
      nil,
      0,
      LogosResponseOwner(),
    )
    completions += 1
  stubCompleterDone.store(true)
  nil

proc stubSubmit(call: ptr LogosAsyncCall) {.cdecl, gcsafe, raises: [].} =
  ## Returns at once; the completion runs on a thread of its own, as on a
  ## Runtime's pool thread. One at a time: `stop` joins it.
  submitCount += 1
  {.cast(gcsafe).}:
    if not stubCompleterStarted.load:
      stubCompleterDone.store(false)
      if pthread_create(addr stubCompleter, nil, stubComplete, addr stubCallbacks) == 0:
        stubCompleterStarted.store(true)

proc joinStubCompleter*() =
  ## Waits for the stub's completion thread, as a Runtime's `release` waits for
  ## a running completion (INTERFACE l.2038-2046): up to 10 s, then the test
  ## fails rather than hangs (a completion that faulted never returns).
  if stubCompleterStarted.load:
    let until = epochTime() + 10.0
    while not stubCompleterDone.load and epochTime() < until:
      sleep(10)
    doAssert stubCompleterDone.load, "the stub's completion did not return within 10 s"
    discard pthread_join(stubCompleter, nil)
    stubCompleterStarted.store(false)

proc stubNoop(call: ptr LogosAsyncCall) {.cdecl, gcsafe, raises: [].} =
  discard

proc stubPrepare(
    binding: ptr LogosRuntimeControlBinding,
    `method`: cstring,
    paramsCbor: ptr UncheckedArray[uint8],
    paramsCborLen: csize_t,
    options: ptr LogosAsyncOptions,
    callbacks: ptr LogosAsyncCallbacks,
    outCall: ptr LogosAsyncCall,
): LogosResult {.cdecl, gcsafe, raises: [].} =
  if cstrcmp(`method`, "report_failure") != 0:
    wrongMethods += 1
    return LogosResult(code: CErrorCode(ord(ecModule)))
  {.cast(gcsafe).}:
    withLock rcLock:
      # Copied into fixed storage (no allocation on the module's thread),
      # decoded by `reportedReason`.
      let n = min(int(paramsCborLen), reportParams.len)
      for i in 0 ..< n:
        reportParams[i] = paramsCbor[i]
      reportParamsLen = n
    stubCallbacks = callbacks[]
    outCall[] = LogosAsyncCall(vtable: addr stubCallVtable, state: addr stubCallState)
  reportCount += 1
  LogosResult()

proc armReportStub*() =
  ## `report_failure` through `prepare_call` is recorded; any other Runtime
  ## Control operation still fails the test.
  stubCallVtable = LogosAsyncCallVtable(
    abiVersion: AsyncCallAbiVersion,
    structSize: csize_t(sizeof(LogosAsyncCallVtable)),
    submit: stubSubmit,
    cancel: stubNoop,
    release: stubNoop,
  )
  rcVtable.prepareCall = stubPrepare
  reportCount.store(0)
  submitCount.store(0)
  wrongMethods.store(0)
  completions.store(0)

proc reportedReason*(): string =
  ## The last `report_failure` request's reason, decoded; empty if it had none
  ## or did not decode.
  var bytes: seq[byte]
  withLock rcLock:
    bytes = reportParams[0 ..< reportParamsLen]
  let request = decode(LogosNSRuntimeControlReportFailureRequest, bytes).valueOr:
    return ""
  if request.reason.isSome:
    result = string(request.reason.get)

# Configuration ----------------------------------------------------------------------

proc freePort*(): uint16 =
  ## A loopback port free for both TCP and UDP, as the node binds its swarm
  ## (QUIC, UDP) and blend (QUIC) ports.
  for _ in 0 ..< 50:
    let u = newSocket(Domain.AF_INET, SockType.SOCK_DGRAM, Protocol.IPPROTO_UDP)
    u.bindAddr(Port(0), "127.0.0.1")
    let port = u.getLocalAddr()[1]
    let t = newSocket()
    var ok = true
    try:
      t.bindAddr(port, "127.0.0.1")
    except OSError:
      ok = false
    t.close()
    u.close()
    if ok:
      return uint16(port)
  doAssert false, "no free loopback port"

proc testConfig*(
    port = freePort(),
    blendPort = freePort(),
    bootstrap = Opt.some(5'u32),
    deployment = standaloneDeployment,
    sha256 = Opt.none(seq[byte]),
    level = BlockchainConfigLogLevelChoiceKind.Info,
): BlockchainConfigRoot =
  ## A single-node devnet on loopback: the standalone deployment, static NAT,
  ## the offline time server, a 5 s bootstrap period.
  BlockchainConfigRoot(
    deployment: BlockchainConfigRootDeploymentChoice(
      kind: BlockchainConfigRootDeploymentChoiceKind.blockchain_config_Deployment_file,
      arm_blockchain_config_Deployment_file:
        BlockchainConfigDeploymentFile(file: deployment, sha256: sha256),
    ),
    network: BlockchainConfigNetwork(
      listen_host: loopbackHost,
      port: port,
      # Static: the library's NAT traversal (autonat, gateway mapping) stays
      # off, so nothing leaves loopback.
      nat: BlockchainConfigNetworkNatChoice(
        kind: BlockchainConfigNetworkNatChoiceKind.Static
      ),
      external_address: Opt.some("/ip4/" & loopbackHost & "/udp/" & $port & "/quic-v1"),
    ),
    blend: BlockchainConfigBlend(port: blendPort),
    time:
      BlockchainConfigTime(ntp_server: offlineNtp, update_interval: Opt.some(3600'u32)),
    cryptarchia: (
      if bootstrap.isSome:
        Opt.some(BlockchainConfigCryptarchia(prolonged_bootstrap_period: bootstrap.get))
      else:
        Opt.none(BlockchainConfigCryptarchia)
    ),
    log:
      Opt.some(BlockchainConfigLog(level: BlockchainConfigLogLevelChoice(kind: level))),
  )

# State directories and the devnet keystore ------------------------------------------------

var scratchCount: int

proc scratchDir*(name: string, mode = 0o700): string =
  ## A fresh directory for one test's state, `mode` as given.
  let root =
    getEnv("LBM_SCRATCH", getTempDir() / ("lbm-tests-" & $getCurrentProcessId()))
  createDir(root)
  inc scratchCount
  result = root / (name & "-" & $scratchCount)
  removeDir(result)
  createDir(result)
  discard posix.chmod(cstring(result), Mode(mode))

proc standaloneKeys(): seq[(string, string, string)] =
  ## The standalone config's keys by keystore title: (title, key id, `!Zk …`
  ## or `!Ed25519 …`). The titles follow what each key is named for in that
  ## config (`Keystore::config_values`); the one zk key no setting names is
  ## the stake key.
  let text = readFile(standaloneConfig)
  var keys: seq[(string, string)] # id, tagged secret
  var inKeys = false
  var named: seq[(string, string)] # title, id
  for raw in text.splitLines:
    let line = raw.strip
    if raw.startsWith("    keys:"):
      inKeys = true
      continue
    if inKeys:
      if raw.startsWith("      ") and ": !" in line:
        let at = line.find(": ")
        keys.add((line[0 ..< at], line[at + 2 .. ^1]))
        continue
      inKeys = false
    if line.startsWith("non_ephemeral_signing_key_id:"):
      named.add(("BlendSigning", line.split(": ")[1]))
    elif line.startsWith("secret_key_kms_id:"):
      named.add(("BlendZk", line.split(": ")[1]))
    elif line.startsWith("voucher_master_key_id:"):
      named.add(("VaucherMaster", line.split(": ")[1]))
  # funding_pk appears twice: the leader's first (cryptarchia), then SDP's.
  var funding: seq[string]
  for raw in text.splitLines:
    if raw.strip.startsWith("funding_pk:"):
      funding.add(raw.strip.split(": ")[1])
  doAssert funding.len == 2, "the standalone config's funding keys moved"
  named.add(("LeaderFunding", funding[0]))
  named.add(("SdpFunding", funding[1]))
  # The swarm's key is named by its secret.
  var nodeKey = ""
  for raw in text.splitLines:
    if raw.strip.startsWith("node_key:"):
      nodeKey = raw.strip.split(": ")[1]
  for (id, secret) in keys:
    if secret == "!Ed25519 " & nodeKey:
      named.add(("NetworkSwarm", id))
  var used: seq[string]
  for (_, id) in named:
    used.add id
  for (id, secret) in keys:
    if id notin used and secret.startsWith("!Zk"):
      named.add(("Stake", id))
  for (title, id) in named:
    for (kid, secret) in keys:
      if kid == id:
        result.add((title, id, secret))
  doAssert result.len == 7, "the standalone config's keys moved: " & $result.len

proc devnetKeystore*(generated: string): string =
  ## `generated` (a keystore the library made, with every title) with each
  ## title the standalone config holds replaced by that config's key, so the
  ## node holds the standalone deployment's stake. The PoWClaim key stays the
  ## library's own. Data from the library's files, never hand-typed.
  let keys = standaloneKeys()
  var section = ""
  var lines: seq[string]
  for raw in generated.splitLines:
    if raw.len > 0 and raw[0] != ' ':
      section = raw.strip
      lines.add raw
      continue
    let line = raw.strip
    let at = line.find(": ")
    if at > 0 and section in ["public_keys:", "secret_keys:"]:
      let title = line[0 ..< at]
      var replaced = false
      for (t, id, secret) in keys:
        if t == title:
          lines.add "  " & title & ": " & (
            if section == "public_keys:": id else: secret
          )
          replaced = true
      if replaced:
        continue
    lines.add raw
  lines.join("\n")

proc writeMode*(path, contents: string, mode: int) =
  writeFile(path, contents)
  discard posix.chmod(cstring(path), Mode(mode))

proc fileMode*(path: string): int =
  var st: Stat
  doAssert posix.stat(cstring(path), st) == 0, path
  int(st.st_mode) and 0o777

# Instances -------------------------------------------------------------------------

type Instance* = object
  module*: Module
  ctx*: ptr LogosModuleContext
  stateDir*: string
  initMs*: float

var
  stateDirBuf: array[4097, char]
  configBuf: seq[byte]

proc configurationCommitment*(): LogosNSModuleConfigurationSchemaCommitment =
  ## The configuration schema's commitment, recomputed from the CDDL text
  ## (pins as data), as a Runtime sends it with every value.
  let model = buildSchema(
      readFile(moduleDir / "blockchain_config.cddl"), pinnedContext()
    )
    .expect("the configuration schema")
  let root = model.find("blockchain_config.root").expect("the configuration root")
  LogosNSModuleConfigurationSchemaCommitment(
    schema_root: @(schemaRoot(model)),
    schema_subtree_root: @(declarationRoot(model, root)),
  )

proc configurationInput*(config: BlockchainConfigRoot, revision = 1'u64): seq[byte] =
  ## One `logos.module_configuration.configuration_input` of `config`, as
  ## `_MODULE_init` receives it [SPEC CONFIG §6].
  encode(
    LogosNSModuleConfigurationConfigurationInput(
      schema_commitment: configurationCommitment(),
      value: encode(config).expect("the configuration encodes"),
      value_revision: revision,
    )
  )
    .expect("the configuration input encodes")

proc start*(
    m: Module, stateDir: string, config: BlockchainConfigRoot
): Result[Instance, AbiFailure] =
  ## `_MODULE_init` with `stateDir` and `config`, the events recorded here.
  ## Refuses, before the node starts, a configuration that is not static NAT
  ## on loopback with the offline time server (`loopback.nim`), and checks the
  ## user configuration the module wrote once it started.
  loopbackOnly(config).expect("a suite's configuration on loopback")
  renderedLoopbackOnly(render(config, stateDir, "check").yaml).expect(
    "a suite's rendered configuration on loopback"
  )
  configBuf = configurationInput(config)
  doAssert stateDir.len < stateDirBuf.len
  zeroMem(addr stateDirBuf[0], stateDirBuf.len)
  for i, c in stateDir:
    stateDirBuf[i] = c
  var i =
    input(stateDir = cast[cstring](addr stateDirBuf[0]), configuration = configBuf)
  i.publish = recordEvent
  i.publishUserData = addr eventState
  var ctx: ptr LogosModuleContext
  let t0 = epochTime()
  let r = m.init(addr i, addr ctx)
  let shaped = checkOutcome(r, contextShape(ctx))
  if shaped.isErr:
    return err(shaped.error)
  renderedLoopbackOnly(readFile(stateDir / "run" / "user_config.yaml")).expect(
    "the module's user configuration on loopback"
  )
  ok(
    Instance(module: m, ctx: ctx, stateDir: stateDir, initMs: (epochTime() - t0) * 1e3)
  )

proc stop*(inst: var Instance): float =
  ## `_MODULE_destroy`, after the stub's completion; its duration in ms.
  joinStubCompleter()
  let t0 = epochTime()
  inst.module.destroy(inst.ctx)
  inst.ctx = nil
  (epochTime() - t0) * 1e3

proc callRaw*(inst: Instance, bare: string): Call =
  call(inst.module.dispatch, inst.module.free, inst.ctx, bare, diag("{}"))

proc typed*[Q](inst: Instance, bare: string, req: Q, A: typedesc): A =
  ## A v2 method with its typed request, and its typed response.
  let c = call(
    inst.module.dispatch,
    inst.module.free,
    inst.ctx,
    bare,
    encode(req).expect("a request"),
  )
  doAssert c.status.isOk, bare & ": " & $c.code
  A.decode(c.response).expect("a response")

proc cryptarchia*(inst: Instance): BlockchainCryptarchiaInfoResponse =
  let c = inst.callRaw("cryptarchia_info")
  doAssert c.status.isOk, "cryptarchia_info: " & $c.code
  BlockchainCryptarchiaInfoResponse.decode(c.response).expect("a response")

proc height*(inst: Instance): uint64 =
  ## The tip's height, 0 while the node answers no chain.
  let c = inst.cryptarchia()
  if c.kind == BlockchainCryptarchiaInfoResponseKind.Ok:
    return uint64(c.arm_Ok.height)

proc network*(inst: Instance): BlockchainNetworkInfoResponse =
  let c = inst.callRaw("network_info")
  doAssert c.status.isOk, "network_info: " & $c.code
  BlockchainNetworkInfoResponse.decode(c.response).expect("a response")

proc nodeInfo*(inst: Instance): BlockchainNodeInfoResponse =
  let c = inst.callRaw("node_info")
  doAssert c.status.isOk, "node_info: " & $c.code
  BlockchainNodeInfoResponse.decode(c.response).expect("a response")

proc waitFor*(what: string, seconds: float, cond: proc(): bool): bool =
  ## Whether `cond` held within `seconds`, polled every 100 ms.
  let deadline = epochTime() + seconds
  while epochTime() < deadline:
    if cond():
      return true
    sleep(100)
  echo "timed out waiting for ", what
  false

proc readReport*(stateDir: string): string =
  ## What the glue's test-hook build wrote at destroy.
  let p = stateDir / "lcn-test-hooks.report"
  if fileExists(p):
    readFile(p).strip
  else:
    ""

proc counter*(report, name: string): int =
  for kv in report.splitWhitespace:
    let p = kv.split('=', 1)
    if p.len == 2 and p[0] == name:
      return int(parseFloat(p[1]))
  -1

proc firstKeystore*(m: Module): string =
  ## A keystore the library generated, through the module's own first start,
  ## in a scratch directory; the node is stopped again.
  let dir = scratchDir("keygen")
  var inst = m.start(dir, testConfig()).expect("a first start")
  discard inst.stop()
  readFile(dir / "keystore.yaml")

proc devnetStateDir*(m: Module, name: string): string =
  ## A state directory holding the devnet keystore (0600) before its first
  ## start (§6 T6).
  result = scratchDir(name)
  writeMode(result / "keystore.yaml", devnetKeystore(m.firstKeystore()), 0o600)

# The process, as the suites read it (procinfo.c) ------------------------------------------

{.compile: currentSourcePath().parentDir / "procinfo.c".}

proc lbtThreads(buf: ptr char, cap: csize_t): cint {.importc: "lbt_threads", cdecl.}
proc lbtOpenFiles(
  buf: ptr char, cap: csize_t
): cint {.importc: "lbt_open_files", cdecl.}

proc lbtSockets(buf: ptr char, cap: csize_t): cint {.importc: "lbt_sockets", cdecl.}

template listOf(fn: untyped): seq[string] =
  var buf = newString(1 shl 20)
  let n = fn(addr buf[0], csize_t(buf.len))
  doAssert n >= 0, astToStr(fn) & " failed"
  var lines: seq[string]
  for line in buf.cstring.`$`.splitLines:
    if line.len > 0 or lines.len < n:
      lines.add line
  lines.setLen(min(lines.len, n))
  lines

proc threadNames*(): seq[string] =
  ## Every thread of this process, by name ("" when it has none).
  listOf(lbtThreads)

proc openFiles*(): seq[string] =
  ## The paths of the files this process holds open.
  listOf(lbtOpenFiles)

type Sock* = object
  proto*, address*: string
  port*: int
  listening*: bool

proc sockets*(): seq[Sock] =
  ## This process's TCP listeners and UDP sockets, IPv4 and IPv6.
  for line in listOf(lbtSockets):
    let f = line.splitWhitespace
    if f.len == 4:
      result.add Sock(
        proto: f[0], address: f[1], port: parseInt(f[2]), listening: f[3] == "listen"
      )

func tcpListeners*(socks: seq[Sock]): seq[Sock] =
  ## The TCP listeners among `socks`: the library's HTTP API is the node's one
  ## (the owner's (b) of 2026-11-22, `userconfig.apiListenAddress`).
  for s in socks:
    if s.proto == "tcp" and s.listening:
      result.add s

# Standard error into a file, for the suites that read the node's log ----------------------

var savedStderr = -1.cint

proc captureStderr*(path: string) =
  flushFile(stderr)
  savedStderr = posix.dup(2)
  let fd = posix.open(cstring(path), O_WRONLY or O_CREAT or O_TRUNC, 0o600)
  doAssert fd >= 0 and posix.dup2(fd, 2) >= 0, path
  discard posix.close(fd)

proc restoreStderr*() =
  flushFile(stderr)
  if savedStderr >= 0:
    discard posix.dup2(savedStderr, 2)
    discard posix.close(savedStderr)
    savedStderr = -1
