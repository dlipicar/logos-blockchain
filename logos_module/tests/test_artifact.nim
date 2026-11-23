## T1 (stepN-3-plan.md §6, §3.8; G419): the release artifact. One library
## file whose exported symbols are exactly the kit's list (no `NimMain`, no
## Rust, C++ or glue symbol), whose dynamic dependencies are within §3.8's
## allowlist, which holds no strict-destroy or test-hook marker (core's
## `no-test-hooks`), and which holds the library's stock start, hidden. On Linux its
## RUNPATH names only `/nix/store` and `GNU_STACK` is `RW`.
##
## `LBM_ARTIFACT` names a built library (the Nix package's); without it the
## suite builds one as §3.8 writes it, from the release archive `LBM_LIB`.

import std/[algorithm, os, osproc, sequtils, strutils]
import unittest2

const
  moduleDir = currentSourcePath().parentDir.parentDir
  generatedDir = moduleDir / "generated"
  ext = (when defined(macosx): ".dylib" else: ".so")

proc sh(cmd: string): string =
  let (output, code) = execCmdEx(cmd, options = {poStdErrToStdOut})
  doAssert code == 0, cmd & ":\n" & output
  output

proc artifact(): string =
  result = getEnv("LBM_ARTIFACT")
  if result.len > 0:
    return
  let lib = getEnv("LBM_LIB")
  doAssert lib.len > 0, "set LBM_ARTIFACT or LBM_LIB (the release archive)"
  let dir = getEnv("LBM_BUILD_DIR", moduleDir / "build") / "artifact"
  createDir(dir)
  result = dir / ("libblockchain_module" & ext)
  let exports =
    when defined(macosx):
      "--passL:-Wl,-exported_symbols_list," &
        generatedDir / "blockchain_module_kit.exports"
    else:
      "--passL:-Wl,--version-script=" & generatedDir / "blockchain_module_kit.map"
  let args = @[
    getCurrentCompilerExe(),
    "c",
    "--hints:off",
    "--app:lib",
    "--mm:orc",
    "-d:release",
    "-d:noSignalHandler",
    "--import:logos_sdk/base/hostsignals",
    "--nimMainPrefix:liblbm",
    "-d:lbmLib=" & lib,
    exports,
    "--nimcache:" & dir / "nimcache",
    "-o:" & result,
    moduleDir / "blockchain_impl.nim",
  ]
  discard sh(quoteShellCommand(args))

let lib = artifact()

proc listed(): seq[string] =
  ## The kit's export list, as the generator wrote it.
  when defined(macosx):
    for line in readFile(generatedDir / "blockchain_module_kit.exports").splitLines:
      if line.startsWith("_"):
        result.add line[1 .. ^1]
  else:
    for line in readFile(generatedDir / "blockchain_module_kit.map").splitLines:
      let l = line.strip
      if l.endsWith(";") and not l.contains(":") and l != "local: *;" and l != "};":
        result.add l[0 ..^ 2]

proc exported(): seq[string] =
  when defined(macosx):
    for line in sh("nm -gU " & quoteShell(lib)).splitLines:
      let f = line.splitWhitespace
      if f.len == 3:
        result.add f[2][1 .. ^1]
  else:
    for line in sh("nm -D --defined-only " & quoteShell(lib)).splitLines:
      let f = line.splitWhitespace
      if f.len == 3:
        result.add f[2]

suite "T1 artifact":
  test "the exports are exactly the kit's list":
    let want = listed()
    let have = exported()
    echo lib, ": ", getFileSize(lib) div 1024, " KiB, ", have.len, " exports"
    check want.len >= 10
    check have.sorted == want.sorted
    for s in have:
      check "NimMain" notin s
      check not s.startsWith("_ZN") and not s.startsWith("_R")
      check not s.startsWith("lbg_") and not s.startsWith("rust_")

  test "the dynamic dependencies are within the allowlist":
    when defined(macosx):
      const allowed = [
        "/usr/lib/libSystem.B.dylib", "/usr/lib/libobjc.A.dylib",
        "/usr/lib/libc++.1.dylib", "/usr/lib/libiconv.2.dylib",
        "/System/Library/Frameworks/Foundation.framework/",
        "/System/Library/Frameworks/CoreFoundation.framework/",
        "/System/Library/Frameworks/Security.framework/",
        "/System/Library/Frameworks/SystemConfiguration.framework/",
      ]
      let lines = sh("otool -L " & quoteShell(lib)).splitLines
      for raw in lines[1 .. ^1]:
        let l = raw.strip
        if l.len == 0:
          continue
        let path = l.split(" (")[0]
        if path.endsWith("libblockchain_module.dylib") or
            path.startsWith("@rpath/libblockchain"):
          continue # its own id
        let name = path.extractFilename
        let ok =
          allowed.anyIt(path.startsWith(it)) or (
            path.startsWith("/nix/store/") and (
              name.startsWith("libiconv") or name.startsWith("libc++") or
              name.startsWith("libobjc")
            )
          )
        if path.startsWith("/nix/store/"):
          echo "store path recorded: ", path
        checkpoint path
        check ok
    else:
      const allowed = [
        "libc.so", "libm.so", "libpthread.so", "libdl.so", "librt.so", "libutil.so",
        "libgcc_s.so", "libstdc++.so", "ld-linux",
      ]
      let dynamic = sh("readelf -d " & quoteShell(lib))
      for line in dynamic.splitLines:
        if "(NEEDED)" in line:
          let name = line.split('[')[1].split(']')[0]
          checkpoint name
          check allowed.anyIt(name.startsWith(it))
        if "(RUNPATH)" in line or "(RPATH)" in line:
          let paths = line.split('[')[1].split(']')[0]
          echo "runpath: ", paths
          for p in paths.split(':'):
            checkpoint p
            check p.startsWith("/nix/store/")

  when defined(linux):
    test "GNU_STACK is RW":
      let headers = sh("readelf -lW " & quoteShell(lib))
      var seen = false
      for line in headers.splitLines:
        if "GNU_STACK" in line:
          seen = true
          let f = line.splitWhitespace
          checkpoint line
          check f[^2] == "RW"
      check seen

  test "no strict-destroy or test-hook marker":
    let bytes = readFile(lib)
    check "lcn_kit_strict_destroy_build" notin bytes
    check "lcn_test_hooks_" notin bytes
    check ("LCN_TEST_" & "HOOKS_BUILD") notin bytes
    # The module's own hooks (`-d:lcnTestHooks`, `LCN_TEST_HOOKS` in the
    # glue; only `buildModule` passes it): no hook file, no key, no glue
    # entry. N-5.2's `withdraw_stub` and `channel_deposit_stock` among them
    # (planning, 2026-11-22), and N-5.3's `key_pause_ms` and
    # `key_dir_sync_fail`.
    for marker in [
      "lcn-test-hooks", "withdraw_stub", "channel_deposit_stock", "long_slow_ms",
      "spend_keep_ms", "network_slow_ms", "block_stream_faults", "swap_deployment",
      "fail_start_mining", "key_pause_ms", "key-paused", "key_dir_sync_fail",
      "lbg_test_",
    ]:
      checkpoint marker
      check marker notin bytes
    for line in sh("nm " & quoteShell(lib)).splitLines:
      if "lbg_test_" in line:
        checkpoint line
        check false

  test "the stock start is inside, hidden":
    var found = ""
    for line in sh("nm " & quoteShell(lib)).splitLines:
      let f = line.splitWhitespace
      if f.len == 3 and f[2].strip(chars = {'_'}) == "start_lb_node":
        found = f[1]
    checkpoint "nm type: " & found
    check found.len == 1 and found[0] in {'t'}
