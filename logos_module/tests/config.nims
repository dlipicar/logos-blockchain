# The blockchain module's build settings (logos-core-nim
# tier5-plans/stepN-3-plan.md §4.2; N-3.4), for the suites: the same as
# ../config.nims, which Nim also reads, as the configuration of a parent
# directory. With ../nimble.paths (tools/install_sdk.sh) the SDK comes from the
# installed package. Without it, from a logos-core-nim checkout named at build time:
#   LCN_CORE          the checkout: its sdk/src and its nimble.paths
#   LCN_NIMBLE_PATHS  another nimble.paths file, instead of the checkout's
# `-d:lbmLib=<dir>` names the static library's output (lib/, include/).
import std/strutils

--noNimblePath
let core = getEnv("LCN_CORE")
if core.len > 0 and not fileExists(thisDir() & "/../nimble.paths"):
  switch("path", core & "/sdk/src")
  let paths = getEnv("LCN_NIMBLE_PATHS", core & "/nimble.paths")
  if fileExists(paths):
    for line in readFile(paths).splitLines:
      let l = line.strip
      if l.startsWith("--path:"):
        switch("path", l["--path:".len .. ^1].strip(chars = {'"'}))

switch("styleCheck", "usages")
switch("hint", "XDeclaredButNotUsed:off")

# The suites' own sources (tests/support).
switch("path", thisDir())
# T9 (test_hosted) runs core's logosd: its daemon-config types from core's
# `src`, and core's test support (`support/daemonproc` and the rest, which
# build logosd, logosctl, the Module Host and lcn_call in the checkout).
if core.len > 0:
  switch("path", core & "/src")
  switch("path", core & "/tests")
