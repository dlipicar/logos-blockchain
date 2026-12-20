## T21 (DECISIONS G469 as amended 2026-12-02, the owner's O1): contract v3, the
## current text, against the frozen v2 and v1, and the configuration schema v3
## against v2's record.
##
## - Every frozen text has the root it was frozen with, and the current texts
##   the roots they were published with: `contracts/roots`, so a change of a
##   declaration made in place fails here without git's history. The roots are
##   recomputed from the text (pins as data).
## - v3 extends v2 and v1, by building all three (COMMITMENT l.966-980); every
##   v2 declaration is in v3 with its kind, name and body; v3 adds exactly the
##   two mining toggles and `lcn.metrics_source`; and the descriptor the module
##   carries has v1 and v2 under `extends` (INTERFACE l.1693-1711), so a record
##   that names either keeps its exact view.
## - A configuration schema has no extension (CONFIGURATION l.145): v3 changes
##   `blockchain_config.root` by one optional member, so a v2 value is a v3
##   value, under another commitment.
## - `policy-classes.json` (G476, Fable's format): closed, every method and
##   event of each contract in exactly one class, a name in the same class under
##   every root, and each root recomputed from the document the file names.

import std/[algorithm, json, os, osproc, sequtils, sets, strutils, tables]
import unittest2
import results
import logos_sdk_common/cbor
import logos_sdk_common/commitment/[construct, schema]
import logos_sdk_common/base/hex
import logos_sdk_common/iface/[accept, provider]

const
  moduleDir = currentSourcePath().parentDir.parentDir
  contractsDir = moduleDir / "contracts"
  classesFile = moduleDir / "policy-classes.json"
  miningToggles = ["blockchain.pow_start_mining", "blockchain.pow_stop_mining"]

proc metricsSourceText(): string =
  let root = getEnv("LCN_SDK_COMMON")
  doAssert root.len > 0, "LCN_SDK_COMMON is not set"
  readFile(root / "logos_sdk_common" / "contracts" / "lcn_metrics_source.cddl")

let
  v1 = readFile(contractsDir / "v1.cddl")
  v2 = readFile(contractsDir / "v2.cddl")
  v3 = readFile(moduleDir / "blockchain_module.cddl")
  configV2 = readFile(contractsDir / "config-v2.cddl")
  configV3 = readFile(moduleDir / "blockchain_config.cddl")
  metricsSource = metricsSourceText()
  metricsRoot =
    acceptContractSet(metricsSource).expect("lcn_metrics_source").primary.root
  s1 = buildSchema(v1, pinnedContext()).expect("v1")
  s2 = buildSchema(v2, pinnedContext()).expect("v2")
  s3 = acceptContractSet(v3, [metricsSource]).expect("v3").primary.model
  c2 = buildSchema(configV2, pinnedContext()).expect("the configuration, v2")
  c3 = buildSchema(configV3, pinnedContext()).expect("the configuration, v3")
  binding = acceptBinding(
      "blockchain_module",
      Opt.some(v3),
      interfaces = [metricsSource],
      extends = [v1, v2],
    )
    .expect("the binding")

func named(s: SchemaModel, kind: DeclKind): HashSet[string] =
  for d in s.declarations:
    if d.kind == kind:
      result.incl d.name

func names(s: SchemaModel): HashSet[string] =
  for d in s.declarations:
    result.incl d.name

proc keysOf(n: JsonNode): seq[string] =
  for k, _ in n.pairs:
    result.add k
  result.sort()

proc names(n: JsonNode): seq[string] =
  for x in n.items:
    result.add x.getStr

proc recorded(): Table[string, string] =
  ## `contracts/roots`: a text's name and its schema root, one a line.
  for line in readFile(contractsDir / "roots").splitLines:
    let parts = line.splitWhitespace
    if parts.len == 2:
      doAssert not result.hasKeyOrPut(parts[0], parts[1]), parts[0]

suite "T21 contract v3":
  test "each text has the root it was frozen or published with":
    let want = recorded()
    let got = {
      "v1": schemaRoot(s1).toHex,
      "v2": schemaRoot(s2).toHex,
      "v3": schemaRoot(s3).toHex,
      "config-v2": schemaRoot(c2).toHex,
      "config-v3": schemaRoot(c3).toHex,
    }
    for (name, root) in got:
      echo name, " ", root
      checkpoint name
      check want.getOrDefault(name) == root
    check want.len == got.len

  test "v3 extends v2 and v1; the descriptor carries both":
    check schemaRoot(s3) notin [schemaRoot(s1), schemaRoot(s2)]
    check binding.primary.get.root == schemaRoot(s3)
    check matchesContracts(
      binding, Opt.some(schemaRoot(s3)), [metricsRoot], [schemaRoot(s1), schemaRoot(s2)]
    )
    # A record that leaves either out, or takes v2 for the primary, differs.
    for extends in [@[schemaRoot(s1)], @[schemaRoot(s2)], @[]]:
      check not matchesContracts(
        binding, Opt.some(schemaRoot(s3)), [metricsRoot], extends
      )
    check not matchesContracts(
      binding, Opt.some(schemaRoot(s2)), [metricsRoot], [schemaRoot(s1)]
    )
    # The module's own description (the Rust SDK's input) names them too.
    let desc = decodeCbor(
        readFile(moduleDir / "rust" / "src" / "generated" / "blockchain_module.lcnbd")
      )
      .expect("the description")
    var extended: seq[string]
    for e in desc.entries:
      if e.key.kind == ckText and e.key.text == "documents":
        for doc in e.value.items:
          var place, root: string
          for f in doc.entries:
            if f.key.text == "place":
              place = f.value.text
            elif f.key.text == "root":
              root = f.value.bytes.toHex
          if place == "extends":
            extended.add root
    check extended.sorted == @[schemaRoot(s1).toHex, schemaRoot(s2).toHex].sorted

  test "every v2 declaration is in v3, with its kind, name and body":
    check s2.declarations.len > s1.declarations.len
    for d in s2.declarations:
      checkpoint d.name
      let e = s3.find(d.name)
      check e.isSome
      if e.isSome:
        check e.get.kind == d.kind
        check declarationRoot(s3, e.get) == declarationRoot(s2, d)
    check s2.moduleName == s3.moduleName
    check s2.namespace == s3.namespace

  test "v3 adds the two mining toggles and nothing else":
    check s3.named(dkMethod) - s2.named(dkMethod) == toHashSet(miningToggles)
    check s3.named(dkEvent) == s2.named(dkEvent)
    var added: HashSet[string]
    for m in miningToggles:
      for suffix in ["", "_request", "_response"]:
        added.incl m & suffix
    check s3.names - s2.names <= added
    check "_sensitive" notin v3

  test "a change of a v2 declaration is not an extension":
    let changed = v3.replace("  mining: bool,\n", "  mining: uint32,\n")
    check changed != v3
    check acceptBinding(
      "blockchain_module",
      Opt.some(changed),
      interfaces = [metricsSource],
      extends = [v1, v2],
    ).isErr

  test "the configuration schema v3: v2 with one optional member, under another commitment":
    check schemaRoot(c2) != schemaRoot(c3)
    check c3.names - c2.names == toHashSet(["blockchain_config.metrics"])
    for d in c2.declarations:
      checkpoint d.name
      let e = c3.find(d.name)
      check e.isSome
      if e.isSome and d.name != "blockchain_config.root":
        check declarationRoot(c3, e.get) == declarationRoot(c2, d)
    # The root's text differs by that member only.
    func rootText(text: string): seq[string] =
      let at = text.find("blockchain_config.root = {")
      text[at ..< text.find("\n}", at)].splitLines.filterIt(
        not it.strip.startsWith(";")
      )

    check configV3.rootText.filterIt("? metrics: " notin it) == configV2.rootText
    check configV3.rootText.len == configV2.rootText.len + 1

  test "contracts/config-v2.cddl is the schema's text at its freeze":
    let parts = readFile(contractsDir / "config-v2.freeze").strip.split(' ')
    check parts.len == 2 and parts[0].len == 40
    let (text, code) = execCmdEx(
      quoteShellCommand(["git", "-C", moduleDir, "show", parts[0] & ":" & parts[1]]),
      options = {poUsePath},
    )
    if code != 0:
      echo "no git history here; the freeze is not read"
      skip()
    else:
      check text == configV2

suite "T21 policy classes":
  let doc = parseFile(classesFile)
  const
    classNames =
      ["chain-read", "keys", "node-status", "pow-mining", "spend", "wallet-read"]
    neverRemote = ["keys", "pow-mining", "spend"]

  test "the format: its id, closed keys, paths relative to the file":
    check doc.keysOf == @["classes", "contracts", "format", "module"]
    check doc["format"].getStr == "logos-core-nim.policy-classes.v1"
    check Opt.some(doc["module"].getStr) == s3.moduleName
    check doc["contracts"].keysOf == @["v1", "v2", "v3"]
    # The documents the file names are the contract's own, relative to it.
    let base = classesFile.parentDir
    check readFile(base / doc["contracts"]["v1"].getStr) == v1
    check readFile(base / doc["contracts"]["v2"].getStr) == v2
    check readFile(base / doc["contracts"]["v3"].getStr) == v3
    var pairs: HashSet[(string, string)]
    for e in doc["classes"].items:
      checkpoint $e
      let keys = e.keysOf
      check keys == @["class", "contract", "events", "methods"] or
        keys == @["class", "contract", "events", "methods", "remote"]
      check e["class"].getStr in classNames
      check e["contract"].getStr in ["v1", "v2", "v3"]
      check not pairs.containsOrIncl((e["class"].getStr, e["contract"].getStr))
      # Names in ascending order, for stable diffs (order carries no meaning).
      check e["methods"].names == e["methods"].names.sorted
      check e["events"].names == e["events"].names.sorted
      # The file can only forbid: `remote: never` on spend, pow-mining and
      # keys, nothing on the others.
      if e["class"].getStr in neverRemote:
        check e{"remote"}.getStr == "never"
      else:
        check e{"remote"}.isNil
    check pairs.len == doc["classes"].len

  test "the roots, from the documents the file names, are the binding's":
    let base = classesFile.parentDir
    proc text(version: string): string =
      readFile(base / doc["contracts"][version].getStr)

    let
      r1 = schemaRoot(buildSchema(text("v1"), pinnedContext()).expect("v1"))
      r2 = schemaRoot(buildSchema(text("v2"), pinnedContext()).expect("v2"))
      r3 = acceptContractSet(text("v3"), [metricsSource]).expect("v3").primary.root
    check binding.primary.get.root == r3
    check matchesContracts(binding, Opt.some(r3), [metricsRoot], [r1, r2])

  test "every method and event of each contract in exactly one class":
    for (version, schema) in [("v1", s1), ("v2", s2), ("v3", s3)]:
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

  test "a name is in the same class under every root that has it":
    var classOf: Table[(string, string), string]
    for e in doc["classes"].items:
      for member in ["methods", "events"]:
        for n in e[member].names:
          classOf[(e["contract"].getStr, n)] = e["class"].getStr
    for (key, cls) in classOf.pairs:
      for later in ["v2", "v3"]:
        if key[0] < later:
          checkpoint key[1] & " under " & later
          check classOf.getOrDefault((later, key[1])) == cls

  test "[O4] the mining toggles are a class of their own, apart from spend":
    for e in doc["classes"].items:
      checkpoint $e
      let toggles = e["methods"].names.filterIt(it in miningToggles)
      if e["class"].getStr == "pow-mining":
        check e["contract"].getStr == "v3"
        check e["methods"].names == @miningToggles
        check e["events"].len == 0
      else:
        check toggles.len == 0
