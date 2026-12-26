## T21 (DECISIONS G469 as amended 2026-12-02, the owner's O1): contract v3
## against v2 and v1, and the configuration schema v3 against v2's record, all
## frozen; and every text since v3 against its freeze, v4's included. T22
## (test_contract_v4) has the current texts and the policy classes.
##
## - v3 extends v2 and v1, by building all three (COMMITMENT l.966-980); every
##   v2 declaration is in v3 with its kind, name and body; v3 adds exactly the
##   two mining toggles and `lcn.metrics_source`.
## - A configuration schema has no extension (CONFIGURATION l.145): v3 changes
##   `blockchain_config.root` by one optional member, so a v2 value is a v3
##   value, under another commitment.

import std/[os, osproc, sequtils, sets, strutils]
import unittest2
import results
import logos_sdk_common/commitment/[construct, schema]
import logos_sdk_common/iface/[accept, provider]

const
  moduleDir = currentSourcePath().parentDir.parentDir
  contractsDir = moduleDir / "contracts"
  miningToggles = ["blockchain.pow_start_mining", "blockchain.pow_stop_mining"]

proc metricsSourceText(): string =
  let root = getEnv("LCN_SDK_COMMON")
  doAssert root.len > 0, "LCN_SDK_COMMON is not set"
  readFile(root / "logos_sdk_common" / "contracts" / "lcn_metrics_source.cddl")

let
  v1 = readFile(contractsDir / "v1.cddl")
  v2 = readFile(contractsDir / "v2.cddl")
  v3 = readFile(contractsDir / "v3.cddl")
  configV2 = readFile(contractsDir / "config-v2.cddl")
  configV3 = readFile(contractsDir / "config-v3.cddl")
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

suite "T21 contract v3":
  test "v3 extends v2 and v1":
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

  test "each frozen text is the text at its freeze":
    let current = [
      ("v4", readFile(moduleDir / "blockchain_module.cddl")),
      ("config-v4", readFile(moduleDir / "blockchain_config.cddl")),
      ("blockchain_public_read", readFile(contractsDir / "blockchain_public_read.cddl")),
      ("blockchain_public_send", readFile(contractsDir / "blockchain_public_send.cddl")),
    ]
    for (name, frozen) in @[
      ("v3", v3), ("config-v2", configV2), ("config-v3", configV3)
    ] & @current:
      checkpoint name
      let parts = readFile(contractsDir / (name & ".freeze")).strip.split(' ')
      check parts.len == 2 and parts[0].len == 40
      let (text, code) = execCmdEx(
        quoteShellCommand(["git", "-C", moduleDir, "show", parts[0] & ":" & parts[1]]),
        options = {poUsePath},
      )
      if code != 0:
        echo "no git history here; the freeze is not read"
        skip()
      else:
        check text == frozen
