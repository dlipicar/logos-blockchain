## T11 (stepN-3-plan.md §6): the configured ports are on 127.0.0.1, and
## nothing else listens: no TCP listener at all, since the module does not
## start the library's HTTP API (the owner's O5 of 2026-12-02, in place of the
## (b) of 2026-11-22; `node::start_lb_node`), and no UDP socket on an address
## other than loopback or the wildcard a client socket takes. The network port
## is bound at start. Blend binds its port only in core mode, once its
## membership reaches the era's `minimum_network_size` (2 in the standalone
## deployment): a single node stays in broadcast mode and binds none. Its port
## is checked in the configuration the module gave the library, and any blend
## socket on loopback; a bound blend port needs two nodes. The traffic check
## ("nothing beyond loopback") is N-6a's.

import std/[os, sequtils, strutils]
import unittest2
import support/lbtest

let module = loadModule(buildModule())
armReportStub()

proc show(s: Sock): string =
  s.proto & " " & s.address & ":" & $s.port & (if s.listening: " listen" else: "")

suite "T11 ports":
  test "only the configured ports, on loopback":
    let before = sockets()
    let port = freePort()
    let blendPort = freePort()
    let dir = scratchDir("ports")
    var inst = module.start(dir, testConfig(port = port, blendPort = blendPort)).expect(
        "a start"
      )
    check waitFor(
      "the network port",
      60.0,
      proc(): bool =
        sockets().anyIt(it.port == int(port)),
    )
    # Past the 5 s bootstrap period: the chain is Online and blend has chosen
    # its mode.
    sleep(8_000)
    let now = sockets().filterIt(it notin before)
    echo "sockets: ", now.map(show).join("; ")
    check now.anyIt(it.port == int(port) and it.address == "127.0.0.1")
    let rendered = readFile(dir / "run" / "user_config.yaml")
    check ("listening_address: \"/ip4/127.0.0.1/udp/" & $blendPort & "/quic-v1\"") in
      rendered
    check tcpListeners(now).len == 0
    for s in now:
      if s.listening:
        check s.port in [int(port), int(blendPort)]
        check s.address == "127.0.0.1"
      elif s.port in [int(port), int(blendPort)]:
        check s.address == "127.0.0.1"
      else:
        # A client socket (the time client's, say) takes the wildcard.
        check s.address in ["0.0.0.0", "::", "127.0.0.1", "::1"]
    discard inst.stop()
