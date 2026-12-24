## T2 (stepN-3-plan.md §6, §3.2, §3.3; stepN-5-plan.md §4.1): the contract and
## the configuration schema. `lcn-gen` accepts the documents and writes the
## generated kit as committed: v4 (`blockchain_module.cddl`) extending v3, v2
## and v1, kept frozen under `contracts/`, with its interfaces; the roots
## are recomputed here from the CDDL text (pins as data, never hand-typed) and
## match what the kit carries; and v1's frozen declarations (COMMITMENT §9.1):
## a v2 that only adds a method and lists v1 under `extends` is accepted, one
## that changes a v1 response is refused, and one that leaves v1 out of
## `extends` fails a record's exact match of the contract references (INTERFACE
## §2.6 l.1717; TF-62, G393). T12 (test_contract_v2) checks the real v2 against
## v1, T21 (test_contract_v3) v3 against both, and T22 (test_contract_v4) v4.
##
## `LCN_GEN` names the Nim code generator (default `$LCN_CORE/build/tools/lcn-gen`).
## `LCN_COMMON` and `LOGOS_SDK_GEN` name the Rust codegen tools.

import std/[os, osproc, strutils]
import unittest2
import results
import logos_sdk_common/commitment/[construct, schema]
import logos_sdk_common/base/hex
import logos_sdk_common/hash/hashinput
import logos_sdk_common/iface/[accept, provider]

const
  moduleDir = currentSourcePath().parentDir.parentDir
  contractFile = moduleDir / "blockchain_module.cddl" ## v4
  v1File = moduleDir / "contracts" / "v1.cddl"
  v2File = moduleDir / "contracts" / "v2.cddl"
  v3File = moduleDir / "contracts" / "v3.cddl"
  publicReadFile = moduleDir / "contracts" / "blockchain_public_read.cddl"
  publicSendFile = moduleDir / "contracts" / "blockchain_public_send.cddl"
  configFile = moduleDir / "blockchain_config.cddl"
  generatedDir = moduleDir / "tests" / "generated"
  rustGeneratedDir = moduleDir / "rust" / "src" / "generated"
  nimGenerated =
    ["blockchain_module_types.nim", "blockchain_module_configuration_types.nim"]
  rustGenerated = [
    "blockchain_module.lcnbd", "blockchain_module.exports", "blockchain_module.map",
    "blockchain_module_types.rs", "blockchain_module_provider.rs",
    "blockchain_module_module.rs",
  ]

proc metricsSourceFile(): string =
  let root = getEnv("LCN_SDK_COMMON")
  doAssert root.len > 0, "LCN_SDK_COMMON is not set"
  result = root / "logos_sdk_common" / "contracts" / "lcn_metrics_source.cddl"
  doAssert fileExists(result), "no lcn_metrics_source.cddl at " & result

proc bytesAfter(text, marker: string): seq[byte] =
  ## The byte array written after `marker`.
  let at = text.find(marker)
  doAssert at >= 0, marker
  let open = text.find("[0x", at)
  let close = text.find(']', open)
  for item in text[open + 1 ..< close].split(','):
    var s = item.strip
    if s.endsWith("'u8"):
      s = s[0 ..^ 4]
    if s.len > 0:
      result.add byte(parseHexInt(s))

func bytes(d: Digest): seq[byte] =
  @d

proc gen(): string =
  let installed =
    currentSourcePath().parentDir.parentDir / "nimbledeps" / "bin" / "lcn-gen"
  result = getEnv(
    "LCN_GEN",
    if fileExists(installed):
      installed
    else:
      getEnv("LCN_CORE") / "build" / "tools" / "lcn-gen",
  )
  doAssert fileExists(result), "no lcn-gen at " & result & " (set LCN_GEN)"

proc run(args: openArray[string]): (string, int) =
  execCmdEx(quoteShellCommand(@[gen()] & @args), options = {poStdErrToStdOut})

let
  v1 = readFile(v1File)
  v2 = readFile(v2File)
  v3 = readFile(v3File)
  v4 = readFile(contractFile)
  # v2 fixtures, made from v1's text at test time.
  added =
    v1 & "\n; v2: one more method.\nblockchain.peers_request = {}\n" &
    "blockchain.peers_response = {\n  peers: [* tstr .size (1..256)],\n}\n"
  changed = v1.replace("  peers: uint32,\n", "  peers: uint64,\n")

suite "T2 contract":
  test "lcn-gen and logos-sdk-gen write the generated files as committed":
    let outDir = getTempDir() / ("lbm-contract-" & $getCurrentProcessId())
    removeDir(outDir)
    let metricsFile = metricsSourceFile()
    let (log, code) = run(
      [
        "kit",
        "--confined",
        "--async-api",
        "--interface:" & metricsFile,
        "--interface:" & publicReadFile,
        "--interface:" & publicSendFile,
        "--configuration:" & configFile,
        "--configuration-root:blockchain_config.root",
        "--out:" & outDir,
        "--extends:" & v1File,
        "--extends:" & v2File,
        "--extends:" & v3File,
        contractFile,
      ]
    )
    checkpoint log
    check code == 0
    for f in nimGenerated:
      checkpoint f
      check readFile(outDir / f) == readFile(generatedDir / f)
    let lcnCommon = getEnv("LCN_COMMON")
    let logosSdkGen = getEnv("LOGOS_SDK_GEN")
    if lcnCommon.len > 0 and logosSdkGen.len > 0:
      let rustOut = outDir / "rust"
      createDir(rustOut)
      let descOut = rustOut / "blockchain_module.lcnbd"
      let (dlog, dcode) = execCmdEx(
        quoteShellCommand(
          @[
            lcnCommon,
            "describe",
            "--interface:" & metricsFile,
            "--interface:" & publicReadFile,
            "--interface:" & publicSendFile,
            "--configuration:" & configFile,
            "--configuration-root:blockchain_config.root",
            "--extends:" & v1File,
            "--extends:" & v2File,
            "--extends:" & v3File,
            "--out:" & rustOut,
            contractFile,
          ]
        ),
        options = {poStdErrToStdOut},
      )
      checkpoint dlog
      check dcode == 0
      let (rlog, rcode) = execCmdEx(
        quoteShellCommand(
          @[logosSdkGen, "render", "--async-api", "--out", rustOut, descOut]
        ),
        options = {poStdErrToStdOut},
      )
      checkpoint rlog
      check rcode == 0
      for f in rustGenerated:
        checkpoint f
        check readFile(rustOut / f) == readFile(rustGeneratedDir / f)
    removeDir(outDir)

  test "the roots, recomputed from the documents, are the generated Rust module's":
    let rustTypes = readFile(rustGeneratedDir / "blockchain_module_types.rs")
    let rustMod = readFile(rustGeneratedDir / "blockchain_module_module.rs")
    let config = buildSchema(readFile(configFile), pinnedContext()).expect("the schema")
    let root = config.find("blockchain_config.root")
    check root.isSome
    check bytes(schemaRoot(config)) == rustTypes.bytesAfter("schema_root:")
    check bytes(declarationRoot(config, root.get)) ==
      rustTypes.bytesAfter("subtree_root:")
    let metricsSource = readFile(metricsSourceFile())
    let b = acceptBinding(
        "blockchain_module",
        Opt.some(v4),
        interfaces = [metricsSource, readFile(publicReadFile), readFile(publicSendFile)],
        extends = [v1, v2, v3],
      )
      .expect("the binding")
    let contract = b.primary.get.model
    let first = buildSchema(v1, pinnedContext()).expect("v1")
    check b.primary.get.root == schemaRoot(contract)
    check callSurfaceDescriptor(b).expect("a descriptor") ==
      rustMod.bytesAfter("static CALL_SURFACE:")
    echo "contract root (v4) ", schemaRoot(contract).toHex
    echo "v1 root ", schemaRoot(first).toHex
    echo "configuration schema root ", schemaRoot(config).toHex

  test "frozen declarations":
    let v1Root = schemaRoot(buildSchema(v1, pinnedContext()).get)
    # Only adds: accepted, and the descriptor lists v1.
    let b = acceptBinding("blockchain_module", Opt.some(added), extends = [v1])
    check b.isOk
    if b.isOk:
      let v2Root = b.get.primary.get.root
      check matchesContracts(b.get, Opt.some(v2Root), [], [v1Root])
      # Without v1 under `extends`, a record that names it does not match.
      let bare = acceptBinding("blockchain_module", Opt.some(added)).expect("v2 alone")
      check not matchesContracts(bare, Opt.some(v2Root), [], [v1Root])
      check matchesContracts(bare, Opt.some(v2Root), [], [])
    # Changes a v1 response: refused.
    let c = acceptBinding("blockchain_module", Opt.some(changed), extends = [v1])
    check c.isErr
    if c.isErr:
      echo "refused: ", c.error
    # The generator says the same.
    let dir = getTempDir() / ("lbm-frozen-" & $getCurrentProcessId())
    createDir(dir)
    writeFile(dir / "v2_added.cddl", added)
    writeFile(dir / "v2_changed.cddl", changed)
    check run(
      ["kit", "--out:" & dir / "a", "--extends:" & v1File, dir / "v2_added.cddl"]
    )[1] == 0
    check run(
      ["kit", "--out:" & dir / "c", "--extends:" & v1File, dir / "v2_changed.cddl"]
    )[1] != 0
    removeDir(dir)
