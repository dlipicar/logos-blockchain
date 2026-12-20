## The self-contained standalone deployment (DECISIONS G441): the library's
## `nodes/node/standalone-deployment-config.yaml` with `era/schedule/0.yaml`'s
## content inlined under `eras: 0:`, for a deployment file with `sha256` set
## (the suites; N-6a's node profile). `test_units` checks the fixture against
## the library's two files, so it is data, not hand-typed.
##
## From `logos_module/`: `nim r fixtures/flatten.nim` writes
## `fixtures/standalone-deployment-flat.yaml`.

import std/[os, strutils]
import results

const
  includeLine = "  0: !include era/schedule/0.yaml"
  eraTag = "!V2"
  header =
    "# The library's nodes/node/standalone-deployment-config.yaml with\n" &
    "# era/schedule/0.yaml inlined under eras: 0 (logos_module/fixtures/flatten.nim,\n" &
    "# DECISIONS G441). Do not edit: test_units checks it against those two files.\n"

let
  fixturesDir* = currentSourcePath().parentDir
  nodeFiles* = fixturesDir.parentDir.parentDir / "nodes" / "node"
  flatDeployment* = fixturesDir / "standalone-deployment-flat.yaml"

proc flatten*(main, era: string): Result[string, string] =
  ## `main` with its one include line replaced by `era`: the era's tag on the
  ## key's line, its other lines indented under the key.
  let at = main.find("\n" & includeLine & "\n")
  if at < 0 or main.find("\n" & includeLine & "\n", at + 1) >= 0:
    return err("the deployment does not have exactly one line `" & includeLine & "`")
  let lines = era.strip(leading = false, chars = {'\n'}).split('\n')
  if lines[0] != eraTag:
    return err("the era schedule does not start with " & eraTag)
  var inlined = "  0: " & eraTag
  for line in lines[1 ..^ 1]:
    inlined.add '\n'
    if line.len > 0:
      inlined.add "    " & line
  ok(header & main[0 .. at] & inlined & main[at + 1 + includeLine.len .. ^1])

proc flattened*(): Result[string, string] =
  ## The fixture as the library's files give it now.
  try:
    flatten(
      readFile(nodeFiles / "standalone-deployment-config.yaml"),
      readFile(nodeFiles / "era" / "schedule" / "0.yaml"),
    )
  except IOError as e:
    err(e.msg)

when isMainModule:
  writeFile(flatDeployment, flattened().expect("the library's deployment files"))
  echo flatDeployment
