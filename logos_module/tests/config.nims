# The blockchain module's build settings (logos-core-nim
# tier5-plans/stepN-3-plan.md §4.2).
#
# Until the SDK has a nimble file (N-3.4), its sources and their dependencies
# come from a logos-core-nim checkout named at build time, as MODULE-KIT.md's
# "Getting the SDK" says. Such a path dependency has no lock (README):
#   LCN_CORE          the checkout: its sdk/src and its nimble.paths
#   LCN_NIMBLE_PATHS  another nimble.paths file, instead of the checkout's
# `-d:lbmLib=<dir>` names the static library's output (lib/, include/).
import std/strutils

--noNimblePath
let core = getEnv("LCN_CORE")
if core.len > 0:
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
