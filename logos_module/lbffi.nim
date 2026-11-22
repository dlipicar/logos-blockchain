## The C the module's Nim code calls (logos-core-nim tier5-plans/stepN-3-plan.md
## §3.5, §5): the glue's functions (`lbglue.h`) and the few library entries the
## module thread calls itself, none of which blocks. Every declaration names
## its header, so the C compiler checks it against `lbglue.h` and cbindgen's
## `logos_blockchain.h` [IMPL].
##
## `lbmLib` is the static library's output directory (`lib/` and `include/`):
## the Nix package's, or `nimble rustlib`'s.

{.push raises: [], gcsafe.}

import std/[os, strutils]

const lbmLib* {.strdefine.} = ""

when lbmLib.len == 0:
  {.error: "lbffi: -d:lbmLib=<the static library's output directory> is required".}

const here = currentSourcePath().parentDir

{.passC: "-I" & lbmLib & "/include".}
{.passC: "-I" & here.}
when defined(lcnTestHooks):
  {.passC: "-DLCN_TEST_HOOKS".}
{.compile: here & "/lbglue.c".}
{.passL: lbmLib & "/lib/liblogos_blockchain.a".}

const
  nativeLibsFile = lbmLib & "/nix-support/native-static-libs"
  lbmNativeLibs* {.strdefine.} = ""
    ## The system libraries the archive needs, as `cargo rustc -- --print
    ## native-static-libs` names them; read from the package when not given.
  nativeLibs =
    when lbmNativeLibs.len > 0:
      lbmNativeLibs
    elif fileExists(nativeLibsFile):
      staticRead(nativeLibsFile).strip
    else:
      ""

when nativeLibs.len == 0:
  {.
    error:
      "lbffi: no native-static-libs: " & nativeLibsFile &
      " is missing; pass -d:lbmNativeLibs"
  .}
{.passL: nativeLibs.}
when defined(linux):
  # [stepN-3-spike F1] ffiasm's objects have no .note.GNU-stack.
  {.passL: "-Wl,-z,noexecstack".}

const
  libHeader = "logos_blockchain.h"
  glueHeader = "lbglue.h"

type
  OperationStatus* {.importc: "struct OperationStatus", header: libHeader, bycopy.} = object
    code*: cint
    message*: cstring

  BuildVersionResult* {.
    importc: "FfiGetBuildVersionInfoResult", header: libHeader, bycopy
  .} = object
    value*: cstring
    error*: OperationStatus

  LbgPostFn* = proc(payload: pointer) {.cdecl, gcsafe, raises: [].}

  LbgResult* {.importc: "LbgResult", header: glueHeader, bycopy.} = object
    code*: int32
    message*: array[513, char]
    tip*, lib*: array[32, uint8]
    slot*, lib_slot*, height*: uint64
    mode*: int32
    peers*, discovered_peers*: uint64
    connections*, pending_connections*: uint32
    text*: array[257, char]

  LbgCounters* {.importc: "LbgCounters", header: glueHeader, bycopy.} = object
    jobs_made*, jobs_freed*, abandoned_freed*, queued_cancelled*: uint64
    done_freed_at_destroy*, queued_dropped*: uint64
    copies_made*, copies_freed*, copies_freed_at_destroy*, copies_overflowed*: uint64
    callbacks_after_close*, takes_after_close*: uint64

  LbgDestroyReport* {.importc: "LbgDestroyReport", header: glueHeader, bycopy.} = object
    shutdown_code*: int32
    shutdown_message*: array[513, char]
    abandoned*: int32
    wait_ms*, shutdown_ms*, join_ms*, total_ms*: cdouble
    counters*: LbgCounters

const
  # [SPEC: the library's OperationStatusCode] the two the module tells apart.
  StatusOk* = 0'i32
  StatusNodeStopped* = 13'i32
  # lbglue.h's job kinds.
  lbgStart* = 1.cint
  lbgCryptarchia* = 2.cint
  lbgNetwork* = 3.cint
  lbgNodeInfo* = 4.cint
  lbgPeerId* = 5.cint
  lbgSubscribe* = 6.cint
  lbgGenConfig* = 7.cint
  lbgStopServices* = 8.cint
  # The library's State.
  stateBootstrapping* = 0'i32
  stateOnline* = 1'i32

proc getBuildVersionInfo*(): BuildVersionResult {.
  importc: "get_build_version_info", header: libHeader, cdecl
.}

proc freeCstring*(
  s: cstring
): OperationStatus {.importc: "free_cstring", header: libHeader, cdecl.}

proc freeOperationStatus*(
  s: OperationStatus
) {.importc: "free_operation_status", header: libHeader, cdecl.}

proc defaultProlongedBootstrapPeriodSecs*(): uint64 {.
  importc: "lb_default_prolonged_bootstrap_period_secs", header: libHeader, cdecl
.}

proc lbgSetup*(
  poster: pointer, onDone, onEvent: LbgPostFn, stateDir: cstring
): cint {.importc: "lbg_setup", header: glueHeader, cdecl.}

proc lbgSubmit*(
  kind: cint, text, text2: cstring, threads: uint16
): uint64 {.importc: "lbg_submit", header: glueHeader, cdecl.}

proc lbgTake*(
  id: uint64, res: ptr LbgResult
): cint {.importc: "lbg_take", header: glueHeader, cdecl.}

proc lbgCancel*(id: uint64) {.importc: "lbg_cancel", header: glueHeader, cdecl.}

proc lbgTakeEvent*(
  id: uint64, json: ptr cstring, ended: ptr cint
): cint {.importc: "lbg_take_event", header: glueHeader, cdecl.}

proc lbgFreeEvent*(
  json: cstring
) {.importc: "lbg_free_event", header: glueHeader, cdecl.}

proc lbgDestroy*(
  report: ptr LbgDestroyReport
) {.importc: "lbg_destroy", header: glueHeader, cdecl.}

proc lbgSha256File*(
  path: cstring, digest: ptr array[32, uint8], error: ptr char, errorLen: csize_t
): cint {.importc: "lbg_sha256_file", header: glueHeader, cdecl.}

proc lbgSha256*(
  data: ptr uint8, len: csize_t, digest: ptr array[32, uint8]
) {.importc: "lbg_sha256", header: glueHeader, cdecl.}

when defined(lcnTestHooks):
  proc lbgTestConfigure*(
    networkSlowMs: uint32
  ) {.importc: "lbg_test_configure", header: glueHeader, cdecl.}

proc text*(a: openArray[char]): string =
  ## A NUL-terminated C buffer's text.
  for c in a:
    if c == '\0':
      break
    result.add c

type JobResult* = object
  ## `LbgResult` as a plain Nim object, which jobs carry from the posted
  ## callback to their caller. Under refc an `importc` struct in a case object
  ## with a GC'd field is copied as zeros (Nim 2.2.14; logos-core-nim's
  ## build/scratch/upstream/ISSUES.md #195), and `Result` is one: the struct is
  ## taken apart where the glue hands it over and goes no further.
  code*: int32
  message*, text*: string
  tip*, lib*: array[32, uint8]
  slot*, libSlot*, height*: uint64
  mode*: int32
  peers*, discoveredPeers*: uint64
  connections*, pendingConnections*: uint32

proc toJobResult*(r: LbgResult): JobResult =
  JobResult(
    code: r.code,
    message: r.message.text,
    text: r.text.text,
    tip: r.tip,
    lib: r.lib,
    slot: r.slot,
    libSlot: r.lib_slot,
    height: r.height,
    mode: r.mode,
    peers: r.peers,
    discoveredPeers: r.discovered_peers,
    connections: r.connections,
    pendingConnections: r.pending_connections,
  )

{.pop.}
