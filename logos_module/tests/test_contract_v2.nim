## T12 (stepN-5-plan.md §7, §4.1; DECISIONS G469): contract v2 against v1.
## Both roots are recomputed from the text, never trusted from a claim: v2
## extends v1 only as COMMITMENT allows (l.966-976), by building both; every
## v1 declaration is in v2 with the same kind, name and body; and
## `contracts/v1.cddl` is v1's text at its freeze (the commit
## `contracts/v1.freeze` names, read from git when the tree is a checkout).
## `policy-classes.json` (G476, Fable's format): closed, every method and event
## of each contract in exactly one class, a name in the same class under both
## roots, and each root recomputed from the document the file names. And no
## source of the module names the library entry planning ruled out
## (2026-11-22, under the owner's rule): `show_config`. The stock
## `start_lb_node` (the owner's (b)), `get_deployment_info`,
## `generate_user_config` and `get_fork_digest` are called, their environment
## reads left to I133's refusal (libenv.nim).

import std/[algorithm, json, os, osproc, sets, strutils, tables]
import unittest2
import results
import logos_sdk_common/commitment/[construct, schema]
import logos_sdk_common/base/hex
import logos_sdk_common/iface/[accept, provider]

const
  moduleDir = currentSourcePath().parentDir.parentDir
  v1File = moduleDir / "contracts" / "v1.cddl"
  v2File = moduleDir / "blockchain_module.cddl"
  freezeFile = moduleDir / "contracts" / "v1.freeze"
  classesFile = moduleDir / "policy-classes.json"

let
  v1 = readFile(v1File)
  v2 = readFile(v2File)
  metricsSource =
    readFile(getEnv("LCN_SDK_COMMON") / "logos_sdk_common" / "contracts" / "lcn_metrics_source.cddl")
  metricsSet = acceptContractSet(metricsSource).expect("lcn_metrics_source")
  metricsRoot = metricsSet.primary.root
  v2Set = acceptContractSet(v2, [metricsSource]).expect("v2")
  s1 = buildSchema(v1, pinnedContext()).expect("v1")
  s2 = v2Set.primary.model

func methods(s: SchemaModel): seq[string] =
  for d in s.declarations:
    if d.kind == dkMethod:
      result.add d.name

func named(s: SchemaModel, kind: DeclKind): HashSet[string] =
  for d in s.declarations:
    if d.kind == kind:
      result.incl d.name

proc keysOf(n: JsonNode): seq[string] =
  for k, _ in n.pairs:
    result.add k
  result.sort()

proc names(n: JsonNode): seq[string] =
  for x in n.items:
    result.add x.getStr

suite "T12 contract v2":
  test "both roots from the text; v2 extends v1":
    check schemaRoot(s1) != schemaRoot(s2)
    let b = acceptBinding(
      "blockchain_module", Opt.some(v2), interfaces = [metricsSource], extends = [v1]
    )
    check b.isOk
    if b.isOk:
      check b.get.primary.get.root == schemaRoot(s2)
      check matchesContracts(
        b.get, Opt.some(schemaRoot(s2)), [metricsRoot], [schemaRoot(s1)]
      )
    echo "v1 root ", schemaRoot(s1).toHex
    echo "v2 root ", schemaRoot(s2).toHex
    echo "lcn.metrics_source root ", metricsRoot.toHex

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

  test "contracts/v1.cddl is v1's text at its freeze":
    let parts = readFile(freezeFile).strip.split(' ')
    check parts.len == 2 and parts[0].len == 40
    let (text, code) = execCmdEx(
      quoteShellCommand(["git", "-C", moduleDir, "show", parts[0] & ":" & parts[1]]),
      options = {poUsePath},
    )
    if code != 0:
      # A source tree that is not a checkout (the Nix build's): the roots and
      # declarations above still hold v2 to v1's text.
      echo "no git history here; the freeze is not read"
      skip()
    else:
      check text == v1

  test "Q2 (c): v2 marks nothing sensitive":
    check "_sensitive" notin v2
    for d in s2.declarations:
      if d.kind == dkMethod:
        checkpoint d.name
        check not d.sensitiveRequest and not d.sensitiveResponse

suite "T12 policy classes":
  let doc = parseFile(classesFile)
  const classNames = ["chain-read", "keys", "node-status", "spend", "wallet-read"]

  test "the format: its id, closed keys, paths relative to the file":
    check doc.keysOf == @["classes", "contracts", "format", "module"]
    check doc["format"].getStr == "logos-core-nim.policy-classes.v1"
    check Opt.some(doc["module"].getStr) == s2.moduleName
    check doc["contracts"].keysOf == @["v1", "v2"]
    # The documents the file names are the contract's own, relative to it.
    let base = classesFile.parentDir
    check readFile(base / doc["contracts"]["v1"].getStr) == v1
    check readFile(base / doc["contracts"]["v2"].getStr) == v2
    var pairs: HashSet[(string, string)]
    for e in doc["classes"].items:
      checkpoint $e
      let keys = e.keysOf
      check keys == @["class", "contract", "events", "methods"] or
        keys == @["class", "contract", "events", "methods", "remote"]
      check e["class"].getStr in classNames
      check e["contract"].getStr in ["v1", "v2"]
      check not pairs.containsOrIncl((e["class"].getStr, e["contract"].getStr))
      # Names in ascending order, for stable diffs (order carries no meaning).
      check e["methods"].names == e["methods"].names.sorted
      check e["events"].names == e["events"].names.sorted
      # The file can only forbid: `remote: never` on spend and keys, nothing
      # on the others.
      if e["class"].getStr in ["spend", "keys"]:
        check e{"remote"}.getStr == "never"
      else:
        check e{"remote"}.isNil
    check pairs.len == doc["classes"].len

  test "the roots, from the documents the file names, are the binding's":
    let base = classesFile.parentDir
    let r1 = schemaRoot(
      buildSchema(readFile(base / doc["contracts"]["v1"].getStr), pinnedContext())
        .expect("v1")
    )
    let r2 =
      acceptContractSet(readFile(base / doc["contracts"]["v2"].getStr), [metricsSource])
        .expect("v2").primary.root
    let b = acceptBinding(
      "blockchain_module", Opt.some(v2), interfaces = [metricsSource], extends = [v1]
    ).expect("the binding")
    check b.primary.get.root == r2
    check matchesContracts(b, Opt.some(r2), [metricsRoot], [r1])

  test "every method and event of each contract in exactly one class":
    for (version, schema) in [("v1", s1), ("v2", s2)]:
      checkpoint version
      let declared = [(dkMethod, "methods"), (dkEvent, "events")]
      for (kind, member) in declared:
        var seen = initCountTable[string]()
        for e in doc["classes"].items:
          if e["contract"].getStr == version:
            for n in e[member].names:
              seen.inc n
        let want = schema.named(kind)
        for n in want:
          checkpoint member & " " & n
          check seen[n] == 1
        for n, _ in seen.pairs:
          checkpoint member & " " & n & " declared"
          check n in want
          # The name-to-root rule: the declaration the schema finds by that
          # name, and its root.
          let d = schema.find(n)
          check d.isSome
          if d.isSome:
            check d.get.kind == kind
            check declarationRoot(schema, d.get).len == 32

  test "a v1 name is in the same class under both roots":
    var classOf: Table[(string, string), string]
    for e in doc["classes"].items:
      for member in ["methods", "events"]:
        for n in e[member].names:
          classOf[(e["contract"].getStr, n)] = e["class"].getStr
    for (key, cls) in classOf.pairs:
      if key[0] == "v1":
        checkpoint key[1]
        check classOf.getOrDefault(("v2", key[1])) == cls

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
    elif (ext in [".c", ".h", ".rs"] and text.continuesWith("//", i)) or
        (ext notin [".c", ".h", ".rs"] and text[i] == '#' and not text.continuesWith("#[", i)):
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
