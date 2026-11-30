# The blockchain module (logos-core-nim tier5-plans/stepN-3-plan.md §4.2).
version = "0.1.0"
author = "Logos"
description = "A Logos blockchain node as a Logos Core module"
license = "MIT OR Apache-2.0"
skipDirs = @["tests", "fixtures", "nix", "generated", "tools"]

when (NimbleMajor, NimbleMinor) < (0, 26):
  {.error: "blockchain_module needs Nimble >= 0.26 (logos-core-nim DECISIONS G436)".}

# G341's ranges. [G434] The SDK is required by name and one minor version.
# Until the repository split's extraction gives it an address, it is installed
# from a logos-core-nim checkout (tools/install_sdk.sh), and the module has no
# nimble.lock (N-3.4; README, "Building").
requires "logos_sdk_common >= 0.1.0 & < 0.2.0"
requires "logos_sdk >= 0.2.0 & < 0.3.0"
requires "nim >= 2.2.14 & < 2.3.0"
requires "results >= 0.5.0 & < 0.6.0"
requires "chronos >= 4.4.0 & < 4.5.0"
# [G441] BearSSL's br_sha256 for the deployment digest (digest.nim); chronos's own dependency.
requires "bearssl >= 0.2.13 & < 0.3.0"
requires "unittest2"

import std/[os, strutils]

proc need(name: string): string =
  result = getEnv(name)
  if result.len == 0:
    raise newException(ValueError, name & " is not set (see README.md)")

task rustlib, "the test archive outside Nix, as build/rustlib (rust-toolchain.toml's toolchain)":
  # The Nix package's layout (nix/blockchain-module.nix): lib/, include/ and
  # nix-support/native-static-libs, for -d:lbmLib and LBM_LIB_TEST.
  let o = thisDir() / "build" / "rustlib"
  for d in ["lib", "include", "nix-support"]:
    mkDir(o / d)
  let log = o / "cargo-stderr.log"
  exec "cd .. && cargo rustc --locked --profile ci-release -p logos-blockchain-c " &
    "--crate-type staticlib -- --print native-static-libs 2> " &
    quoteShell(log) & " || { cat " & quoteShell(log) & "; exit 1; }"
  cpFile(thisDir() / "../target/ci-release/liblogos_blockchain.a", o / "lib/liblogos_blockchain.a")
  cpFile(thisDir() / "../c-bindings/logos_blockchain.h", o / "include/logos_blockchain.h")
  for line in readFile(log).splitLines:
    let at = line.find("native-static-libs: ")
    if at >= 0:
      writeFile(o / "nix-support/native-static-libs", line[at + "native-static-libs: ".len .. ^1])
  echo "LBM_LIB_TEST=" & o

proc lcnGen(): string =
  ## `LCN_GEN`, or the installed SDK's (tools/install_sdk.sh).
  result = getEnv("LCN_GEN", thisDir() / "nimbledeps" / "bin" / "lcn-gen")
  if not fileExists(result):
    raise newException(ValueError, "no lcn-gen at " & result &
      ": set LCN_GEN or run tools/install_sdk.sh (see README.md)")

task kit, "regenerate generated/ with lcn-gen (LCN_GEN, or the installed SDK's)":
  exec quoteShellCommand([lcnGen(), "kit", "--confined", "--async-api",
    "--configuration:blockchain_config.cddl",
    "--configuration-root:blockchain_config.root", "--out:generated",
    # [G469] v2 extends v1, kept frozen beside it.
    "--extends:contracts/v1.cddl", "blockchain_module.cddl"])

task lib, "the module library (orc, release): LBM_LIB names the static library":
  let ext = when defined(macosx): ".dylib" else: ".so"
  let exports = when defined(macosx):
      "--passL:-Wl,-exported_symbols_list," & thisDir() / "generated/blockchain_module_kit.exports"
    else:
      "--passL:-Wl,--version-script=" & thisDir() / "generated/blockchain_module_kit.map"
  exec quoteShellCommand(["nim", "c", "--app:lib", "--mm:orc", "-d:release",
    "-d:noSignalHandler", "--import:logos_sdk_common/base/hostsignals",
    "--nimMainPrefix:liblbm", "-d:lbmLib=" & need("LBM_LIB"), exports,
    "-o:build/libblockchain_module" & ext, "blockchain_impl.nim"])

task test, "the suites (README.md, Tests: LBM_LIB_TEST, LBM_LIB for T1, LCN_CORE for T9)":
  for f in listFiles("tests"):
    let name = f.extractFilename
    if name.startsWith("test_") and name.endsWith(".nim"):
      exec quoteShellCommand(["nim", "c", "-r", "--hints:off", f])
