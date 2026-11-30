# The blockchain module's build settings (logos-core-nim
# tier5-plans/stepN-3-plan.md §4.2; N-3.4), for the suites: the same as
# ../config.nims, which Nim also reads, as the configuration of a parent
# directory. With ../nimble.paths (tools/install_sdk.sh) the SDK comes from the
# installed package. Without it, from a logos-core-nim checkout named at build time:
#   LCN_CORE          the checkout: its sdk/src and its nimble.paths
#   LCN_NIMBLE_PATHS  another nimble.paths file, instead of the checkout's
# `-d:lbmLib=<dir>` names the static library's output (lib/, include/).
import std/strutils

proc packageOf(l: string): string =
  ## A nimble.paths line's package: `--path:".../pkgs2/<name>-<version>-<checksum>"`
  ## gives `<name>`, any other line "".
  let dir = l["--path:".len .. ^1].strip(chars = {'"'}).strip(leading = false, chars = {'/'})
  let parts = dir.rsplit('/', 1)[^1].rsplit('-', 2)
  if parts.len == 3: parts[0] else: ""

--noNimblePath
let sdkCommon = getEnv("LCN_SDK_COMMON")
let sdk = getEnv("LCN_SDK")
let core = getEnv("LCN_CORE")
let daemon = getEnv("LCN_DAEMON")
if not fileExists(thisDir() & "/../nimble.paths"):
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

# The suites' own sources (tests/support).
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
  # [IMPL] N-5.4: with the SDK installed, core's own dependencies that the
  # module does not have, from the checkout's nimble.paths. Since core 10cc598
  # (5-3b-2) core's `daemon/config` reaches the Package Manager's resolver and
  # `package/lgx`, which import zlib. A package the module's nimble.paths names
  # keeps the module's copy; without the SDK installed, the lines above add
  # them all.
  let own = thisDir() & "/../nimble.paths"
  let paths = getEnv("LCN_NIMBLE_PATHS", core & "/nimble.paths")
  if fileExists(own) and fileExists(paths):
    var have: seq[string]
    for line in readFile(own).splitLines:
      let l = line.strip
      if l.startsWith("--path:"):
        have.add packageOf(l)
    for line in readFile(paths).splitLines:
      let l = line.strip
      if l.startsWith("--path:"):
        let name = packageOf(l)
        if name.len > 0 and name notin have:
          switch("path", l["--path:".len .. ^1].strip(chars = {'"'}))
