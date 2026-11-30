# The blockchain module's build settings (logos-core-nim
# tier5-plans/stepN-3-plan.md §4.2; N-3.4).
#
# The SDK is the nimble package `logos_sdk` (blockchain_module.nimble). It comes
# from one of two places, and neither has a lock until the repository split's
# extraction (README, "Building"):
# - nimble.paths, which `nimble setup -l` writes once tools/install_sdk.sh has
#   installed the SDK into nimbledeps/. Nimble's block at the end includes it.
# - Without nimble.paths, a logos-core-nim checkout named at build time, as the
#   Nix build does (a path dependency, MODULE-KIT.md §9):
#     LCN_CORE          the checkout: its sdk/src and its nimble.paths
#     LCN_NIMBLE_PATHS  another nimble.paths file, instead of the checkout's
# `-d:lbmLib=<dir>` names the static library's output (lib/, include/).
import std/strutils

--noNimblePath
let sdkCommon = getEnv("LCN_SDK_COMMON")
let sdk = getEnv("LCN_SDK")
let core = getEnv("LCN_CORE")
if not fileExists(thisDir() & "/nimble.paths"):
  if sdkCommon.len > 0:
    switch("path", sdkCommon)
  if sdk.len > 0:
    switch("path", sdk)
  elif core.len > 0 and dirExists(core & "/sdk/src"):
    switch("path", core & "/sdk/src")
  let paths = getEnv("LCN_NIMBLE_PATHS", if core.len > 0: core & "/nimble.paths" else: "")
  if paths.len > 0 and fileExists(paths):
    for line in readFile(paths).splitLines:
      let l = line.strip
      if l.startsWith("--path:"):
        switch("path", l["--path:".len .. ^1].strip(chars = {'"'}))

switch("styleCheck", "usages")
switch("hint", "XDeclaredButNotUsed:off")

# begin Nimble config (version 2)
when withDir(thisDir(), system.fileExists("nimble.paths")):
  include "nimble.paths"
# end Nimble config
