## T20 (N-3's fix for rapidsnark's log; tier5-plans/stepN-5-spike.md F4): on
## Linux, rapidsnark's prover logs every proof to `MyLogFile.log` in the
## process's working directory, unrotated. While the node runs, the module's
## process works in `<state_dir>/prover/`, and the watchdog empties the file in
## place past its bound (keystore.nim `boundLog`).
##
## The devnet runs from an empty working directory, with a 16 KiB bound and a
## 200 ms watchdog (test hooks), and a 2 MiB log that an earlier process left
## in `prover/`. The case checks:
## - the working directory is `prover/` while the node runs, and the empty
##   directory again after destroy, still empty;
## - the earlier log is emptied before the node starts;
## - on Linux, the logger holds `<state_dir>/prover/MyLogFile.log` open, the
##   file was emptied again while the node ran, and it ends under its bound
##   plus one tick's lines;
## - no `MyLogFile.log` grew in the directory the suite started in.
##
## The logger opens its file once per process, at its first line, so this
## suite starts one devnet node only. Its keystore comes from a first start
## that makes no proof (its keys hold no stake).

import std/[os, strutils]
import unittest2
import support/lbtest
import ../keystore

let module = loadModule(buildModule())
armReportStub()

const
  bound = 16 * 1024
  slack = 64 * 1024 ## more than one 200 ms tick's lines (about 1.4 KB a proof)
  leftover = "left by an earlier process\n"

proc emptiedLines(log: string): int =
  for line in readFile(log).splitLines:
    if "[blockchain_module] the prover's MyLogFile.log passed " & $bound &
        " bytes and was emptied" in line:
      inc result

proc real(path: string): string =
  try:
    expandFilename(path)
  except OSError:
    path

suite "T20 the prover's log":
  test "in the instance's state directory, under its bound":
    let origin = getCurrentDir()
    let originLog = origin / proverLogName
    let before = (if fileExists(originLog): getFileSize(originLog)
    else: -1'i64)
    let dir = module.devnetStateDir("prover-log")
    createDir(dir / "prover")
    writeFile(proverLogPath(dir), leftover & repeat('x', 2 shl 20))
    writeFile(
      dir / "lcn-test-hooks", "watchdog_ms=200\nprover_log_bound=" & $bound & "\n"
    )
    let empty = scratchDir("cwd")
    setCurrentDir(empty)
    let log = dir.parentDir / "prover-log.stderr"
    captureStderr(log)
    var started = module.start(dir, testConfig())
    var inst: Instance
    var cwdWhileRunning, held: string
    if started.isOk:
      inst = started.get
      cwdWhileRunning = getCurrentDir()
      let h1 = inst.cryptarchia().arm_Ok.height
      when defined(linux):
        # The first emptying is the earlier log's, at `_init`; a second needs
        # more than 16 KiB of the node's own proofs.
        discard waitFor(
          "the log emptied while the node runs",
          180.0,
          proc(): bool =
            emptiedLines(log) >= 2,
        )
      for f in openFiles():
        if f.endsWith("/" & proverLogName):
          held = f
      discard waitFor(
        "five more blocks",
        60.0,
        proc(): bool =
          inst.cryptarchia().arm_Ok.height >= h1 + 5,
      )
      discard inst.stop()
    restoreStderr()
    check started.isOk
    if started.isErr:
      echo readFile(log)
      setCurrentDir(origin)
      return
    check real(cwdWhileRunning) == real(dir / "prover")
    check real(getCurrentDir()) == real(empty)
    var inEmpty: seq[string]
    for _, p in walkDir(empty):
      inEmpty.add p
    check inEmpty.len == 0
    setCurrentDir(origin)
    let path = proverLogPath(dir)
    let text = (if fileExists(path): readFile(path) else: "")
    check leftover notin text
    check text.len <= bound + slack
    let emptied = emptiedLines(log)
    when defined(linux):
      check real(held) == real(path)
      check emptied >= 2
      check "[TRACE]" in text or text.len == 0
    else:
      # No logger in iden3's macOS archive: only the earlier log is emptied.
      check emptied == 1
      check held.len == 0
    let after = (if fileExists(originLog): getFileSize(originLog)
    else: -1'i64)
    check after == before
    echo "emptied ",
      emptied, " times; the log ends at ", text.len, " bytes; held ", held
