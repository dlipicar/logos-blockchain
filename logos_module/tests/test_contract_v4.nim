## T22: contract v4, the current text, with its two public interfaces, and the
## configuration schema v4, against the frozen texts before them; and the policy
## classes.
##
## - Every text has the root `contracts/roots` records, recomputed from the text
##   (pins as data), so a change of a declaration made in place fails here
##   without git's history.
## - v4 is v3 with two more entries under `_implements`: no declaration is
##   added, taken away or changed. The descriptor the module carries has v1, v2
##   and v3 under `extends` (INTERFACE l.1693-1711), so a record that names one
##   of them keeps its exact view.
## - The interfaces stand alone. They mark nothing sensitive, and none of their
##   requests takes an address (DECISIONS G476 as amended 2026-12-23).
## - The configuration schema v4 changes `blockchain_config.root` by one optional
##   member: without it the module takes no transaction from strangers.
## - `policy-classes.json`, format 2: closed; every method and event of each
##   contract in exactly one class, but v4's, which has none (its root ends when
##   an interface grows, so nothing is granted on it but `discover`); and
##   `"remote": "public"` on the interfaces' classes and nowhere else.

import std/[algorithm, json, os, sequtils, sets, strutils, tables]
import unittest2
import results
import logos_sdk_common/cbor
import logos_sdk_common/commitment/[construct, schema]
import logos_sdk_common/base/hex
import logos_sdk_common/hash/hashinput
import logos_sdk_common/iface/[accept, provider]

const
  moduleDir = currentSourcePath().parentDir.parentDir
  contractsDir = moduleDir / "contracts"
  classesFile = moduleDir / "policy-classes.json"
  miningToggles = ["blockchain.pow_start_mining", "blockchain.pow_stop_mining"]
  readName = "blockchain_public_read"
  sendName = "blockchain_public_send"

proc metricsSourceText(): string =
  let root = getEnv("LCN_SDK_COMMON")
  doAssert root.len > 0, "LCN_SDK_COMMON is not set"
  readFile(root / "logos_sdk_common" / "contracts" / "lcn_metrics_source.cddl")

let
  v1 = readFile(contractsDir / "v1.cddl")
  v2 = readFile(contractsDir / "v2.cddl")
  v3 = readFile(contractsDir / "v3.cddl")
  v4 = readFile(moduleDir / "blockchain_module.cddl")
  publicRead = readFile(contractsDir / (readName & ".cddl"))
  publicSend = readFile(contractsDir / (sendName & ".cddl"))
  configV2 = readFile(contractsDir / "config-v2.cddl")
  configV3 = readFile(contractsDir / "config-v3.cddl")
  configV4 = readFile(moduleDir / "blockchain_config.cddl")
  metricsSource = metricsSourceText()
  interfaces = [metricsSource, publicRead, publicSend]
  metricsRoot =
    acceptContractSet(metricsSource).expect("lcn_metrics_source").primary.root
  s1 = buildSchema(v1, pinnedContext()).expect("v1")
  s2 = buildSchema(v2, pinnedContext()).expect("v2")
  s3 = acceptContractSet(v3, [metricsSource]).expect("v3").primary.model
  s4 = acceptContractSet(v4, interfaces).expect("v4").primary.model
  sRead = acceptContractSet(publicRead).expect(readName).primary.model
  sSend = acceptContractSet(publicSend).expect(sendName).primary.model
  c2 = buildSchema(configV2, pinnedContext()).expect("the configuration, v2")
  c3 = buildSchema(configV3, pinnedContext()).expect("the configuration, v3")
  c4 = buildSchema(configV4, pinnedContext()).expect("the configuration, v4")
  binding = acceptBinding(
      "blockchain_module", Opt.some(v4), interfaces = interfaces, extends = [v1, v2, v3]
    )
    .expect("the binding")

func named(s: SchemaModel, kind: DeclKind): HashSet[string] =
  for d in s.declarations:
    if d.kind == kind:
      result.incl d.name

func names(s: SchemaModel): HashSet[string] =
  for d in s.declarations:
    result.incl d.name

func code(text: string): string =
  ## The text without its comments.
  for line in text.splitLines:
    let at = line.find(';')
    result.add (if at < 0: line else: line[0 ..< at]) & "\n"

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

suite "T22 contract v4":
  test "each text has the root it was frozen with or is published with":
    let want = recorded()
    let got = {
      "v1": schemaRoot(s1).toHex,
      "v2": schemaRoot(s2).toHex,
      "v3": schemaRoot(s3).toHex,
      "v4": schemaRoot(s4).toHex,
      readName: schemaRoot(sRead).toHex,
      sendName: schemaRoot(sSend).toHex,
      "config-v2": schemaRoot(c2).toHex,
      "config-v3": schemaRoot(c3).toHex,
      "config-v4": schemaRoot(c4).toHex,
    }
    for (name, root) in got:
      echo name, " ", root
    for (name, root) in got:
      checkpoint name
      check want.getOrDefault(name) == root
    check want.len == got.len

  test "v4 extends v3, v2 and v1 and implements three interfaces; the descriptor carries all":
    let
      earlier = [schemaRoot(s1), schemaRoot(s2), schemaRoot(s3)]
      implemented = [metricsRoot, schemaRoot(sRead), schemaRoot(sSend)]
    check schemaRoot(s4) notin earlier
    check binding.primary.get.root == schemaRoot(s4)
    check matchesContracts(binding, Opt.some(schemaRoot(s4)), implemented, earlier)
    # A record that leaves one out, or takes v3 for the primary, differs.
    for skip in 0 .. 2:
      var some: seq[Digest]
      for i, r in earlier:
        if i != skip:
          some.add r
      check not matchesContracts(binding, Opt.some(schemaRoot(s4)), implemented, some)
      some.setLen 0
      for i, r in implemented:
        if i != skip:
          some.add r
      check not matchesContracts(binding, Opt.some(schemaRoot(s4)), some, earlier)
    check not matchesContracts(
      binding, Opt.some(schemaRoot(s3)), [metricsRoot], earlier[0 .. 1]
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
    check extended.sorted == earlier.mapIt(it.toHex).sorted

  test "v4 has v3's declarations, neither more nor fewer, each unchanged":
    check s4.names == s3.names
    check s4.declarations.len == s3.declarations.len
    for d in s3.declarations:
      checkpoint d.name
      let e = s4.find(d.name)
      check e.isSome
      if e.isSome:
        check e.get.kind == d.kind
        check declarationRoot(s4, e.get) == declarationRoot(s3, d)
    check s4.moduleName == s3.moduleName
    check s4.namespace == s3.namespace

  test "the interfaces stand alone, mark nothing sensitive and take no address":
    for (name, schema, text) in [
      (readName, sRead, publicRead), (sendName, sSend, publicSend)
    ]:
      checkpoint name
      check "_sensitive" notin text
      for d in schema.declarations:
        check d.name.startsWith(name & ".")
      # Every request, as written: no field that could hold an owner's key.
      var at = 0
      while true:
        at = text.code.find("_request = {", at)
        if at < 0:
          break
        let request = text.code[at ..< text.code.find("}", at)]
        checkpoint request
        for word in ["public_key", "address", "note"]:
          check word notin request
        inc at
    check sRead.named(dkMethod).len == 4 and sRead.named(dkEvent).len == 1
    check sSend.named(dkMethod).len == 2 and sSend.named(dkEvent).len == 0

  test "the configuration schema v4: v3 with one optional member, under another commitment":
    check schemaRoot(c3) != schemaRoot(c4)
    check c4.names - c3.names == toHashSet(["blockchain_config.public_send"])
    for d in c3.declarations:
      checkpoint d.name
      let e = c4.find(d.name)
      check e.isSome
      if e.isSome and d.name != "blockchain_config.root":
        check declarationRoot(c4, e.get) == declarationRoot(c3, d)
    # The root's text differs by that member only.
    func rootText(text: string): seq[string] =
      let at = text.find("blockchain_config.root = {")
      text[at ..< text.find("\n}", at)].splitLines.filterIt(
        not it.strip.startsWith(";")
      )

    check configV4.rootText.filterIt("? public_send: " notin it) == configV3.rootText
    check configV4.rootText.len == configV3.rootText.len + 1

suite "T22 policy classes":
  let doc = parseFile(classesFile)
  const
    classNames = [
      "chain-read", "keys", "node-status", "pow-mining", "public-read", "public-send",
      "spend", "wallet-read",
    ]
    neverRemote = ["keys", "pow-mining", "spend"]
    contracts = {
      "v1": "contracts/v1.cddl",
      "v2": "contracts/v2.cddl",
      "v3": "contracts/v3.cddl",
      "v4": "blockchain_module.cddl",
      readName: "contracts/" & readName & ".cddl",
      sendName: "contracts/" & sendName & ".cddl",
    }

  test "the format: its id, closed keys, paths relative to the file":
    check doc.keysOf == @["classes", "contracts", "format", "interfaces", "module"]
    check doc["format"].getStr == "logos-core-nim.policy-classes.v2"
    check Opt.some(doc["module"].getStr) == s4.moduleName
    check doc["contracts"].len == contracts.len
    for (name, path) in contracts:
      checkpoint name
      check doc["contracts"][name].getStr == path
      # A generator finds each contract's root in `contracts/roots`.
      check name in recorded()
    check doc["interfaces"].names == @[readName, sendName]
    var pairs: HashSet[(string, string)]
    for e in doc["classes"].items:
      checkpoint $e
      let keys = e.keysOf
      check keys == @["class", "contract", "events", "methods"] or
        keys == @["class", "contract", "events", "methods", "remote"]
      check e["class"].getStr in classNames
      check e["contract"].getStr in contracts.mapIt(it[0])
      check e["contract"].getStr != "v4"
      check not pairs.containsOrIncl((e["class"].getStr, e["contract"].getStr))
      # Names in ascending order, for stable diffs (order carries no meaning).
      check e["methods"].names == e["methods"].names.sorted
      check e["events"].names == e["events"].names.sorted
      # `remote: never` on spend, pow-mining and keys; `public` on every class
      # of an interface, and on no other; nothing on the rest.
      if e["contract"].getStr in doc["interfaces"].names:
        check e{"remote"}.getStr == "public"
        check e["class"].getStr.startsWith("public-")
      elif e["class"].getStr in neverRemote:
        check e{"remote"}.getStr == "never"
      else:
        check e{"remote"}.isNil
    check pairs.len == doc["classes"].len

  test "every method and event of each contract in exactly one class":
    for (version, schema) in {
      "v1": s1, "v2": s2, "v3": s3, readName: sRead, sendName: sSend
    }:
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
        if key[0] in ["v1", "v2"] and key[0] < later:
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

  test "[G476 as amended 2026-12-23] the public classes hold the two interfaces' methods only":
    for e in doc["classes"].items:
      checkpoint $e
      if e["class"].getStr.startsWith("public-"):
        check e["contract"].getStr in [readName, sendName]
        for n in e["methods"].names & e["events"].names:
          check n.startsWith(e["contract"].getStr & ".")
      else:
        check e["contract"].getStr in ["v1", "v2", "v3"]
    # What a stranger must never reach stays where it was.
    for e in doc["classes"].items:
      if "blockchain.submit_signed_transaction" in e["methods"].names:
        check e["class"].getStr == "spend" and e["remote"].getStr == "never"
