## What every node a suite starts is configured with (stepN-3-plan.md §6): the
## swarm, blend and the address of the library's HTTP API (which the module does
## not start) on 127.0.0.1, static NAT with a loopback external address and the
## offline time server. Static NAT keeps the library's traversal off: no gateway
## lookup, no autonat, and no PCP, NAT-PMP or UPnP mapping, so nothing can reach
## the LAN's router. `lbtest.start` refuses any other configuration before the
## node starts and checks the file the module wrote after it; test_units checks
## that these refuse traversal.

import std/strutils
import results
import ../generated/blockchain_module_configuration_types

const
  loopbackHost* = "127.0.0.1"
  offlineNtp* = "127.0.0.1:9"

proc loopbackOnly*(c: BlockchainConfigRoot): Result[void, string] =
  ## The typed configuration.
  let n = c.network
  if n.listen_host != loopbackHost:
    return err("network.listen_host is " & n.listen_host & ", not " & loopbackHost)
  if n.nat.kind != BlockchainConfigNetworkNatChoiceKind.Static:
    return err("network.nat is not static")
  if n.external_address.isNone or
      not n.external_address.get.startsWith("/ip4/" & loopbackHost & "/"):
    return err("network.external_address is not on " & loopbackHost)
  for p in n.initial_peers.get(@[]):
    if not p.startsWith("/ip4/" & loopbackHost & "/"):
      return err("an initial peer is not on " & loopbackHost & ": " & p)
  if c.time.ntp_server != offlineNtp:
    return err("time.ntp_server is " & c.time.ntp_server & ", not " & offlineNtp)
  ok()

proc renderedLoopbackOnly*(yaml: string): Result[void, string] =
  ## The user configuration the module gives the library. It is sparse, so a
  ## missing `nat` block would leave the library's default (traversal).
  let lines = yaml.splitLines
  var nat = -1
  for i, l in lines:
    if l.strip == "nat:":
      if nat >= 0:
        return err("two nat blocks")
      nat = i
  if nat < 0:
    return err("no nat block: the library's default would apply")
  if nat + 2 >= lines.len or lines[nat + 1].strip != "type: static" or
      not lines[nat + 2].strip.startsWith(
        "external_address: \"/ip4/" & loopbackHost & "/"
      ):
    return err("the nat block is not static NAT on " & loopbackHost)
  var host, blend, ntp, api = false
  for l in lines:
    let s = l.strip
    if "traversal" in s or "0.0.0.0" in s:
      return err("the configuration has " & s)
    if s.startsWith("host: "):
      if s != "host: \"" & loopbackHost & "\"":
        return err("the swarm has " & s)
      host = true
    if s.startsWith("listening_address: "):
      if not s.startsWith("listening_address: \"/ip4/" & loopbackHost & "/"):
        return err("blend has " & s)
      blend = true
    if s.startsWith("server: "):
      if s != "server: \"" & offlineNtp & "\"":
        return err("the time backend has " & s)
      ntp = true
    if s.startsWith("listen_address: "):
      if not s.startsWith("listen_address: \"" & loopbackHost & ":"):
        return err("the HTTP API has " & s)
      api = true
  if not (host and blend and ntp and api):
    return err(
      "the swarm host, the blend address, the time server or the HTTP API's address is missing"
    )
  ok()
