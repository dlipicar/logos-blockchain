## T12 (stepN-5-plan.md §7, §4.1; DECISIONS G469): contract v2, frozen in
## `contracts/v2.cddl`, against v1. Both roots are recomputed from the text,
## never trusted from a claim: v2 extends v1 only as COMMITMENT allows
## (l.966-976), by building both; every v1 declaration is in v2 with the same
## kind, name and body; and `contracts/v1.cddl` and `contracts/v2.cddl` are the
## texts at their freezes (the commits `contracts/v1.freeze` and
## `contracts/v2.freeze` name, read from git when the tree is a checkout). And
## no source of the module names the library entry planning ruled out
## (2026-11-22, under the owner's rule): `show_config`. `start_lb_node`,
## `get_deployment_info`, `generate_user_config` and `get_fork_digest` are
## called, their environment reads left to I133's refusal (libenv.rs). T21
## (test_contract_v3) has the current contract, the roots at their freezes and
## the policy classes.

import std/[algorithm, os, osproc, sets, strutils]
import unittest2
import results
import logos_sdk_common/commitment/[construct, schema]
import logos_sdk_common/base/hex
import logos_sdk_common/iface/[accept, provider]

const
  moduleDir = currentSourcePath().parentDir.parentDir
  v1File = moduleDir / "contracts" / "v1.cddl"
  v2File = moduleDir / "contracts" / "v2.cddl"

let
  v1 = readFile(v1File)
  v2 = readFile(v2File)
  s1 = buildSchema(v1, pinnedContext()).expect("v1")
  s2 = buildSchema(v2, pinnedContext()).expect("v2")

func methods(s: SchemaModel): seq[string] =
  for d in s.declarations:
    if d.kind == dkMethod:
      result.add d.name

suite "T12 contract v2":
  test "both roots from the text; v2 extends v1":
    check schemaRoot(s1) != schemaRoot(s2)
    let b = acceptBinding("blockchain_module", Opt.some(v2), extends = [v1])
    check b.isOk
    if b.isOk:
      check b.get.primary.get.root == schemaRoot(s2)
      check matchesContracts(b.get, Opt.some(schemaRoot(s2)), [], [schemaRoot(s1)])
    echo "v1 root ", schemaRoot(s1).toHex
    echo "v2 root ", schemaRoot(s2).toHex

  test "every v1 declaration is in v2, with its kind, name and body":
    check s1.declarations.len > 0
    for d in s1.declarations:
      checkpoint d.name
      let e = s2.find(d.name)
      check e.isSome
      if e.isSome:
        check e.get.kind == d.kind
        check declarationRoot(s2, e.get) == declarationRoot(s1, d)
    check s1.moduleName == s2.moduleName
    check s1.namespace == s2.namespace

  test "v2 adds methods and changes none of v1's":
    let m1 = methods(s1)
    let m2 = methods(s2)
    for m in m1:
      check m in m2
    check m2.len > m1.len
    echo "methods: v1 ", m1.len, ", v2 ", m2.len

  test "contracts/v1.cddl and v2.cddl are their texts at their freezes":
    for (name, kept) in [("v1", v1), ("v2", v2)]:
      checkpoint name
      let parts =
        readFile(moduleDir / "contracts" / (name & ".freeze")).strip.split(' ')
      check parts.len == 2 and parts[0].len == 40
      let (text, code) = execCmdEx(
        quoteShellCommand(["git", "-C", moduleDir, "show", parts[0] & ":" & parts[1]]),
        options = {poUsePath},
      )
      if code != 0:
        # A source tree that is not a checkout (the Nix build's): T21 holds
        # each text to its root at its freeze.
        echo "no git history here; ", name, "'s freeze is not read"
        skip()
      else:
        check text == kept

  test "Q2 (c): v2 marks nothing sensitive":
    check "_sensitive" notin v2
    for d in s2.declarations:
      if d.kind == dkMethod:
        checkpoint d.name
        check not d.sensitiveRequest and not d.sensitiveResponse

# The library entries ruled out ----------------------------------------------------

const environmentReaders = [
  # prints the whole configuration, keys included: ruled out
  "show_config"
]

func withoutComments(text, ext: string): string =
  ## `text` with its comments blanked: C's `/* */` and `//` for `.c` and `.h`,
  ## Nim's `#[ ]#` and `#` otherwise. A `#` or `//` inside a string ends that
  ## line's scan early, which can only hide a name, never invent one.
  var i = 0
  while i < text.len:
    if ext in [".c", ".h", ".rs"] and text.continuesWith("/*", i):
      let e = text.find("*/", i + 2)
      i = (if e < 0: text.len else: e + 2)
      result.add ' '
    elif (ext in [".c", ".h", ".rs"] and text.continuesWith("//", i)) or (
      ext notin [".c", ".h", ".rs"] and text[i] == '#' and
      not text.continuesWith("#[", i)
    ):
      while i < text.len and text[i] != '\n':
        inc i
    elif ext notin [".c", ".h", ".rs"] and text.continuesWith("#[", i):
      let e = text.find("]#", i + 2)
      i = (if e < 0: text.len else: e + 2)
      result.add ' '
    else:
      result.add text[i]
      inc i

func identifiers(text: string): HashSet[string] =
  var i = 0
  while i < text.len:
    if text[i] in IdentStartChars:
      let start = i
      while i < text.len and text[i] in IdentChars:
        inc i
      result.incl text[start ..< i]
    else:
      inc i

suite "T12 the library entries the module calls":
  test "the scan sees names outside comments only":
    let c = identifiers(
      withoutComments(
        "x = show_config(p); /* start_lb_node(q) */ // generate_user_config(r)\n" &
          "start_lb_node_embedded(s);",
        ".c",
      )
    )
    check "show_config" in c
    check "start_lb_node_embedded" in c
    check "start_lb_node" notin c and "generate_user_config" notin c
    let n = identifiers(
      withoutComments(
        "discard show_config(p) # start_lb_node(q)\n#[ generate_user_config ]#\n",
        ".nim",
      )
    )
    check "show_config" in n
    check "start_lb_node" notin n and "generate_user_config" notin n

  test "no source of the module names a ruled-out entry":
    let rustSrcDir = moduleDir / "rust" / "src"
    var sources: seq[string]
    for kind, path in walkDir(rustSrcDir):
      if kind == pcFile and path.splitFile.ext == ".rs":
        sources.add path
    sources.sort()
    check (rustSrcDir / "node.rs") in sources
    check (rustSrcDir / "module.rs") in sources
    var named: HashSet[string]
    for path in sources:
      let ids = identifiers(withoutComments(readFile(path), path.splitFile.ext))
      for reader in environmentReaders:
        checkpoint path.extractFilename & " names " & reader
        check reader notin ids
      named = named + ids
    # The entries the module calls, seen by the same scan.
    for entry in [
      "start_lb_node", "get_deployment_info", "generate_user_config", "get_fork_digest"
    ]:
      checkpoint entry
      check entry in named
