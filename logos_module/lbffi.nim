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
  libHeader = "lbmlib.h" ## logos_blockchain.h, behind an include guard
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

  # The library's value types that v2's reads copy (stepN-5-plan.md §3). The
  # glue clears every pointer they held; arrays and strings come in
  # LbgResult's `items` and `strs`.
  EraTiming* {.importc: "struct EraTiming", header: libHeader, bycopy.} = object
    first_epoch*: uint32
    slot_duration_ms*, slots_per_epoch*: uint64

  TimeInfo* {.importc: "struct TimeInfo", header: libHeader, bycopy.} = object
    genesis_time_unix*: int64
    current_slot*: uint64
    current_epoch*: uint32
    era_timings_len*: csize_t

  WalletNote* {.importc: "struct WalletNote", header: libHeader, bycopy.} = object
    id*: array[32, uint8]
    value*: uint64

  WalletNotes* {.importc: "struct WalletNotes", header: libHeader, bycopy.} = object
    tip*: array[32, uint8]
    len*: csize_t

  LeaderAgedNote* {.importc: "struct LeaderAgedNote", header: libHeader, bycopy.} = object
    id*: array[32, uint8]
    value*: uint64
    public_key*: array[32, uint8]

  LeaderAgedNotes* {.importc: "struct LeaderAgedNotes", header: libHeader, bycopy.} = object
    tip*: array[32, uint8]
    len*: csize_t
    total_value*: uint64

  ClaimableVoucher* {.importc: "struct ClaimableVoucher", header: libHeader, bycopy.} = object
    commitment*, nullifier*: array[32, uint8]

  ClaimableVouchers* {.importc: "struct ClaimableVouchers", header: libHeader, bycopy.} = object
    tip*: array[32, uint8]
    len*: csize_t
    reward_amount*, total_claimable*: uint64

  OptValue* {.importc: "struct FfiOption_Value", header: libHeader, bycopy.} = object
    is_some*: bool
    value*: uint64

  OptU32* {.importc: "struct FfiOption_u32", header: libHeader, bycopy.} = object
    is_some*: bool
    value*: uint32

  PoWClaimTargetStatus* {.
    importc: "struct PoWClaimTargetStatus", header: libHeader, bycopy
  .} = object
    public_key*: array[32, uint8]
    threshold*: uint64
    balance*: OptValue

  PoWAutoClaimStatus* {.
    importc: "struct PoWAutoClaimStatus", header: libHeader, bycopy
  .} = object
    is_armed*: bool
    tick*: uint64
    tick_unit*: cint ## the library's PoWAutoClaimTickUnit
    targets_len*: csize_t

  PoWStatus* {.importc: "struct PoWStatus", header: libHeader, bycopy.} = object
    is_mining*, are_rewards_enabled*: bool
    auto_claim*: PoWAutoClaimStatus

  PoWClaimableRewards* {.
    importc: "struct PoWClaimableRewards", header: libHeader, bycopy
  .} = object
    claimable_tickets*: csize_t
    len*: csize_t

  BlendRequirements* {.importc: "struct BlendRequirements", header: libHeader, bycopy.} = object
    minimum_stake*: uint64
    declaration_activation_delay_epochs*, withdrawal_unlock_delay_epochs*: uint32
    inactivity_timeout_epochs*: uint32
    minimum_network_size_for_rewards*: uint64

  BlendNetwork* {.importc: "struct BlendNetwork", header: libHeader, bycopy.} = object
    size*, proofs*: uint64

  BlendRewardEstimate* {.
    importc: "struct BlendRewardEstimate", header: libHeader, bycopy
  .} = object
    activity_epoch*: uint32
    pool*: uint64
    network*: BlendNetwork
    in_activity_epoch*, did_submit_proof*, is_premium*: bool
    estimated_reward*: uint64

  OptBlendRewardEstimate* {.
    importc: "struct FfiOption_BlendRewardEstimate", header: libHeader, bycopy
  .} = object
    is_some*: bool
    value*: BlendRewardEstimate

  BlendRewards* {.importc: "struct BlendRewards", header: libHeader, bycopy.} = object
    zk_id*: array[32, uint8]
    estimate*: OptBlendRewardEstimate

  DeclarationId* {.importc: "struct DeclarationId", header: libHeader, bycopy.} = object
    raw* {.importc: "_0".}: array[32, uint8]

  Declaration* {.importc: "struct Declaration", header: libHeader, bycopy.} = object
    provider_id*, locked_note_id*, zk_id*: array[32, uint8]
    created_epoch*: uint32
    withdraw_at*: OptU32

  DeclarationStatus* {.importc: "struct DeclarationStatus", header: libHeader, bycopy.} = object
    id*: DeclarationId
    declaration*: Declaration
    first_epoch_in_snapshot*: uint32

  OptDeclarationStatus* {.
    importc: "struct FfiOption_DeclarationStatus", header: libHeader, bycopy
  .} = object
    is_some*: bool
    value*: DeclarationStatus

  OptProofReason* {.importc: "struct FfiOption_ProofReason", header: libHeader, bycopy.} = object
    is_some*: bool
    value*: cint ## the library's ProofReason

  ProofState* {.importc: "struct ProofState", header: libHeader, bycopy.} = object
    kind*: cint ## the library's ProofStateKind
    reason*: OptProofReason

  ActivityStatus* {.importc: "struct ActivityStatus", header: libHeader, bycopy.} = object
    activity_epoch*: OptU32
    proof_state*: ProofState
    last_active_epoch*: uint32
    last_fee*: OptValue

  OptActivityStatus* {.
    importc: "struct FfiOption_ActivityStatus", header: libHeader, bycopy
  .} = object
    is_some*: bool
    value*: ActivityStatus

  SdpBlendStatus* {.importc: "struct SdpBlendStatus", header: libHeader, bycopy.} = object
    declaration_state*: cint ## the library's DeclarationState
    current_epoch*: uint32
    declaration*: OptDeclarationStatus
    activity*: OptActivityStatus

  EpochPeers* {.importc: "struct EpochPeers", header: libHeader, bycopy.} = object
    total*, healthy*: csize_t

  CoreStatus* {.importc: "struct CoreStatus", header: libHeader, bycopy.} = object
    epoch_peers*: EpochPeers
    tokens_collected_in_current_epoch*: csize_t

  OptCoreStatus* {.importc: "struct FfiOption_CoreStatus", header: libHeader, bycopy.} = object
    is_some*: bool
    value*: CoreStatus

  BlendStatus* {.importc: "struct BlendStatus", header: libHeader, bycopy.} = object
    sdp*: SdpBlendStatus
    core*: OptCoreStatus

  LbgValue* {.importc: "LbgValue", header: glueHeader, union, bycopy.} = object
    time*: TimeInfo
    notes*: WalletNotes
    aged*: LeaderAgedNotes
    vouchers*: ClaimableVouchers
    pow*: PoWStatus
    rewards*: PoWClaimableRewards
    blend_requirements*: BlendRequirements
    blend_rewards*: BlendRewards
    blend*: BlendStatus

  LbgArgs* {.importc: "LbgArgs", header: glueHeader, bycopy.} = object
    text*, text2*: cstring
    has_a*, has_b*: int32
    a*, b*: array[32, uint8]
    n1*, n2*: uint64
    max_big*: uint64
    has_c*: int32
    c*: array[32, uint8]
    list*: ptr uint8
    nlist*: csize_t
    list2*: ptr uint8
    nlist2*: csize_t
    blob*: ptr uint8
    blob_len*: csize_t
    data*: ptr uint8
    data_len*: csize_t
    text3*: cstring

  LbgResult* {.importc: "LbgResult", header: glueHeader, bycopy.} = object
    code*: int32
    message*: array[513, char]
    tip*, lib*: array[32, uint8]
    slot*, lib_slot*, height*: uint64
    mode*: int32
    peers*, discovered_peers*: uint64
    connections*, pending_connections*: uint32
    text*: array[257, char]
    kind*: int32
    value*: uint64
    v*: LbgValue
    big*: cstring
    big_len*: csize_t
    items*: pointer
    nitems*: csize_t
    strs*: ptr UncheckedArray[char]
    strs_len*, nstrs*: csize_t
    hash*: array[32, uint8]
    call_ms*: cdouble

  LbgCounters* {.importc: "LbgCounters", header: glueHeader, bycopy.} = object
    jobs_made*, jobs_freed*, abandoned_freed*, queued_cancelled*: uint64
    done_freed_at_destroy*, queued_dropped*: uint64
    copies_made*, copies_freed*, copies_freed_at_destroy*, copies_overflowed*: uint64
    callbacks_after_close*, takes_after_close*: uint64
    long_refused*: uint64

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
  lbgForkDigest* = 9.cint
  lbgBlock* = 10.cint
  lbgTransaction* = 11.cint
  lbgBlocks* = 12.cint
  lbgBlockEvents* = 13.cint
  lbgTimeInfo* = 14.cint
  lbgDeploymentInfo* = 16.cint
  lbgOpenMetrics* = 15.cint
  lbgParticipate* = 17.cint
  lbgKnownAddresses* = 18.cint
  lbgBalance* = 19.cint
  lbgWalletNotes* = 20.cint
  lbgLeaderAgedNotes* = 21.cint
  lbgClaimableVouchers* = 22.cint
  lbgChannelState* = 23.cint
  lbgPowStatus* = 24.cint
  lbgPowRewards* = 25.cint
  lbgBlendInfo* = 26.cint
  lbgBlendRequirements* = 27.cint
  lbgBlendRewards* = 28.cint
  lbgBlendStatus* = 29.cint
  lbgSubscribeLib* = 30.cint
  lbgPowStartMining* = 31.cint
  # N-5.2's spends and the two calls beside them: the long worker's.
  lbgTransfer* = 32.cint
  lbgDeposit* = 33.cint
  lbgDepositNotes* = 34.cint
  lbgWalletFund* = 35.cint
  lbgSubmitTx* = 36.cint
  lbgLeaderClaim* = 37.cint
  lbgPowClaim* = 38.cint
  lbgBlendJoin* = 39.cint
  lbgBlendWithdraw* = 40.cint
  lbgWriteDurable* = 41.cint ## §4.4: the spend records, on the store worker
  # N-5.3's key methods (§4.5): a short worker, one at a time.
  lbgGenerateKey* = 42.cint
  lbgAddPlacedKey* = 43.cint
  lbgMaxList* = 255 ## a spend's list bound
  lbgMaxBlob* = 1024 ## a deposit's metadata bound
  # Worker classes (G471).
  lbgShort* = 0.cint
  lbgWatch* = 1.cint
  lbgLong* = 2.cint
  lbgStore* = 3.cint
  # Event streams.
  lbgStreamBlocks* = 0.cint
  lbgStreamLib* = 1.cint
  # The glue's own codes beside the library's.
  lbgNoNode* = -2'i32
  lbgTruncated* = -3'i32
  lbgUnsupported* = -4'i32
  lbgTooLarge* = -5'i32
  lbgNoMemory* = -6'i32
  lbgIoError* = -7'i32
  lbgKeyTitleExists* = -8'i32
  lbgKeyMissing* = -9'i32
  lbgKeyUnsafe* = -10'i32
  lbgKeyMalformed* = -11'i32
  lbgKeyNotSynced* = -12'i32
  # [SPEC: the library's OperationStatusCode] NotFound.
  StatusNotFound* = 1'i32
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

proc lbgSetup*(
  poster: pointer, onDone, onEvent: LbgPostFn, stateDir: cstring
): cint {.importc: "lbg_setup", header: glueHeader, cdecl.}

proc lbgSubmit*(
  kind: cint, text, text2: cstring
): uint64 {.importc: "lbg_submit", header: glueHeader, cdecl.}

proc lbgTake*(
  id: uint64, res: ptr LbgResult
): cint {.importc: "lbg_take", header: glueHeader, cdecl.}

proc lbgCancel*(id: uint64) {.importc: "lbg_cancel", header: glueHeader, cdecl.}

proc lbgCancelQueued*(
  id: uint64
): cint {.importc: "lbg_cancel_queued", header: glueHeader, cdecl.}

proc lbgLongRoom*(): cint {.importc: "lbg_long_room", header: glueHeader, cdecl.}

proc lbgSubmitWith*(
  kind, cls: cint, args: ptr LbgArgs
): uint64 {.importc: "lbg_submit_with", header: glueHeader, cdecl.}

proc lbgRelease*(r: ptr LbgResult) {.importc: "lbg_release", header: glueHeader, cdecl.}

proc lbgTakeEventFrom*(
  id: uint64, json: ptr cstring, ended: ptr cint, stream: ptr cint
): cint {.importc: "lbg_take_event_from", header: glueHeader, cdecl.}

proc lbgTakeEvent*(
  id: uint64, json: ptr cstring, ended: ptr cint
): cint {.importc: "lbg_take_event", header: glueHeader, cdecl.}

proc lbgFreeEvent*(
  json: cstring
) {.importc: "lbg_free_event", header: glueHeader, cdecl.}

proc lbgDestroy*(
  report: ptr LbgDestroyReport
) {.importc: "lbg_destroy", header: glueHeader, cdecl.}

when defined(lcnTestHooks):
  proc lbgTestConfigure*(
    networkSlowMs: uint32
  ) {.importc: "lbg_test_configure", header: glueHeader, cdecl.}

  proc lbgTestKeyPause*(
    pauseMs: uint32
  ) {.importc: "lbg_test_key_pause", header: glueHeader, cdecl.}

  proc lbgTestKeyDirFail*(
    mode: cint
  ) {.importc: "lbg_test_key_dir_fail", header: glueHeader, cdecl.}

  proc lbgTestLongSlow*(
    longSlowMs: uint32
  ) {.importc: "lbg_test_long_slow", header: glueHeader, cdecl.}

  proc lbgTestWithdrawStub*(
    txHash: ptr uint8, unlocksAtEpoch: uint32
  ) {.importc: "lbg_test_withdraw_stub", header: glueHeader, cdecl.}

  proc lbgTestCapture*(
    dir: cstring
  ) {.importc: "lbg_test_capture", header: glueHeader, cdecl.}

  proc lbgTestStreamFaults*(
    stream: cint, endAt, corruptAt: uint64
  ) {.importc: "lbg_test_stream_faults", header: glueHeader, cdecl.}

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
