# Build settings for the by-path Nim test suites under `logos_module/tests/`.
#
# Resolves the split Logos SDK / core / daemon checkouts from environment
# variables (as `logos_module/nix/blockchain-module.nix` passes them):
#   LCN_SDK_COMMON    logos-sdk-common checkout
#   LCN_SDK           logos-sdk-nim checkout
#   LCN_CORE          logos-core-nim checkout (and default nimble.paths)
#   LCN_DAEMON        logosd-nim checkout (for test_hosted)
#   LCN_NIMBLE_PATHS  explicit nimble.paths file
import std/strutils

--noNimblePath
let sdkCommon = getEnv("LCN_SDK_COMMON")
let sdk = getEnv("LCN_SDK")
let core = getEnv("LCN_CORE")
let daemon = getEnv("LCN_DAEMON")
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

# The suites' own sources (tests/support, tests/generated).
switch("path", thisDir())
# T9 (test_hosted) runs logosd-nim's logosd: daemon-config types and test support
# (`support/daemonproc`, `clibuild`, `daemonbuild`) from LCN_DAEMON, plus core
# sources/testing (`logos_core/testing/{modulehostbuild,shortdir,slowdown}`) from LCN_CORE.
if daemon.len > 0:
  switch("path", daemon)
  switch("path", daemon & "/tests")
if core.len > 0:
  switch("path", core & "/src")
  if daemon.len == 0:
    switch("path", core & "/tests")
