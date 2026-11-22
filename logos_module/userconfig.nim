## The typed configuration as the library's user configuration (logos-core-nim
## tier5-plans/stepN-3-plan.md §3.3, §3.4; DECISIONS G422).
##
## `check` is `initModule`'s step 1: what the schema cannot say. `render` is the
## sparse user configuration the library reads (`UserConfig::load` merges it
## onto the keystore's values; serde's defaults fill the rest), written at
## every `_init` to `<state_dir>/run/user_config.yaml`. It holds no secret: the
## keys stay in the keystore, which `kms.keystore` names.

{.push raises: [], gcsafe.}

import std/[json, strutils]
import results
import ./generated/blockchain_module_configuration_types

export results

const
  # [IMPL] the bounds the configuration schema's comments give (§3.3).
  maxInitialPeers* = 64
  maxUpdateInterval* = 86400'u32
  maxBootstrapPeriod* = 86400'u32
  # [IMPL] G474's bounds.
  maxPowThreads* = 64'u16
  maxPowTickets* = 64'u16
  maxClaimTick* = 86400'u32
  apiListenAddress* = "127.0.0.1:0"
    ## [IMPL] the library's HTTP API (the owner's (b)): loopback, a port the
    ## system picks at each start; the configuration has no setting for it

type Rendered* = object
  yaml*: string
  bootstrapPeriod*: Opt[uint32] ## the configured period, when one is set

func digitsValue(s: string): int =
  ## The value of a short run of decimal digits, already checked.
  for c in s:
    result = result * 10 + (ord(c) - ord('0'))

func isIpv4Literal*(s: string): bool =
  ## Four decimal octets, no leading zeros. The library takes IPv4 only for
  ## the swarm's host (`update_network`: "Unsupported ip version").
  let parts = s.split('.')
  if parts.len != 4:
    return false
  for p in parts:
    if p.len == 0 or p.len > 3 or (p.len > 1 and p[0] == '0'):
      return false
    for c in p:
      if c notin Digits:
        return false
    if digitsValue(p) > 255:
      return false
  true

func plainText(s: string): bool =
  ## No white space or control character: a multiaddr, a host, a path segment.
  for c in s:
    if ord(c) <= 0x20 or ord(c) == 0x7F:
      return false
  true

func isMultiaddr*(s: string): bool =
  s.len > 1 and s[0] == '/' and s.plainText

func peerIdOf*(multiaddr: string): Opt[string] =
  ## The text after the last `/p2p/`: the peer id the library's initial block
  ## download dials, as `config init` takes it (`cli/config/init.rs`).
  let at = multiaddr.rfind("/p2p/")
  if at < 0:
    return Opt.none(string)
  let id = multiaddr[at + 5 .. ^1]
  if id.len == 0 or '/' in id:
    return Opt.none(string)
  Opt.some(id)

func validPort(s: string): bool =
  if s.len == 0 or s.len > 5:
    return false
  for c in s:
    if c notin Digits:
      return false
  let n = digitsValue(s)
  n >= 1 and n <= 65535

func isHostPort*(s: string): bool =
  ## `host:port`, the host a name, an IPv4 literal or a bracketed IPv6 one.
  if not s.plainText:
    return false
  if s.startsWith("["):
    let close = s.find("]:")
    return close > 1 and validPort(s[close + 2 .. ^1])
  let at = s.rfind(':')
  if at <= 0 or ':' in s[0 ..< at]:
    return false
  validPort(s[at + 1 .. ^1])

func levelName(l: BlockchainConfigLogLevelChoice): string =
  case l.kind
  of BlockchainConfigLogLevelChoiceKind.Error: "ERROR"
  of BlockchainConfigLogLevelChoiceKind.Warn: "WARN"
  of BlockchainConfigLogLevelChoiceKind.Info: "INFO"
  of BlockchainConfigLogLevelChoiceKind.Debug: "DEBUG"
  of BlockchainConfigLogLevelChoiceKind.Trace: "TRACE"

func filterEntries*(filter: string): Result[seq[(string, string)], string] =
  ## `target=level` items separated by commas, as `RUST_LOG` writes them; a
  ## bare level is the default target `*`.
  var entries: seq[(string, string)]
  for raw in filter.split(','):
    let item = raw.strip
    if item.len == 0:
      return err("log.filter has an empty item")
    let at = item.find('=')
    let (target, level) =
      if at < 0:
        ("*", item)
      else:
        (item[0 ..< at], item[at + 1 .. ^1])
    if target.len == 0 or not target.plainText:
      return err("log.filter names an invalid target: " & item)
    let up = level.toUpperAscii
    if up notin ["ERROR", "WARN", "INFO", "DEBUG", "TRACE"]:
      return err("log.filter names an invalid level: " & item)
    entries.add((target, up))
  ok(entries)

proc check*(c: BlockchainConfigRoot): Result[void, string] =
  ## [IMPL] §3.6 `initModule` step 1: the bounds and forms the schema leaves
  ## to the module.
  let n = c.network
  if not n.listen_host.isIpv4Literal:
    return err("network.listen_host must be an IPv4 literal: " & n.listen_host)
  if n.port == 0:
    return err("network.port must be 1 to 65535")
  if c.blend.port == 0:
    return err("blend.port must be 1 to 65535")
  if c.blend.port == n.port:
    return err("network.port and blend.port must differ")
  if n.initial_peers.isSome:
    let peers = n.initial_peers.get
    if peers.len > maxInitialPeers:
      return
        err("network.initial_peers holds more than " & $maxInitialPeers & " entries")
    for p in peers:
      if not p.isMultiaddr:
        return err("network.initial_peers holds a value that is not a multiaddr: " & p)
  case n.nat.kind
  of BlockchainConfigNetworkNatChoiceKind.Static:
    if n.external_address.isNone:
      return err("network.nat \"static\" needs network.external_address")
    if not n.external_address.get.isMultiaddr:
      return err("network.external_address is not a multiaddr")
  of BlockchainConfigNetworkNatChoiceKind.Traversal:
    if n.external_address.isSome:
      return err("network.external_address is only taken with network.nat \"static\"")
  if not c.time.ntp_server.isHostPort:
    return err("time.ntp_server must be host:port: " & c.time.ntp_server)
  if c.time.update_interval.isSome:
    let s = c.time.update_interval.get
    if s < 1 or s > maxUpdateInterval:
      return err("time.update_interval must be 1 to " & $maxUpdateInterval & " seconds")
  if c.cryptarchia.isSome:
    if c.cryptarchia.get.prolonged_bootstrap_period > maxBootstrapPeriod:
      return err(
        "cryptarchia.prolonged_bootstrap_period must be 0 to " & $maxBootstrapPeriod &
          " seconds"
      )
  if c.log.isSome and c.log.get.filter.isSome:
    let entries = filterEntries(c.log.get.filter.get)
    if entries.isErr:
      return err(entries.error)
  if c.pow.isSome:
    let p = c.pow.get
    if p.max_threads.isSome and
        (p.max_threads.get < 1 or p.max_threads.get > maxPowThreads):
      return err("pow.max_threads must be 1 to " & $maxPowThreads)
    if p.max_tickets_per_block.isSome and
        (p.max_tickets_per_block.get < 1 or p.max_tickets_per_block.get > maxPowTickets):
      return err("pow.max_tickets_per_block must be 1 to " & $maxPowTickets)
    if p.claim_tick_seconds.isSome and
        (p.claim_tick_seconds.get < 1 or p.claim_tick_seconds.get > maxClaimTick):
      return err("pow.claim_tick_seconds must be 1 to " & $maxClaimTick)
  case c.deployment.kind
  of BlockchainConfigRootDeploymentChoiceKind.Built_in:
    discard
  of BlockchainConfigRootDeploymentChoiceKind.blockchain_config_Deployment_file:
    let f = c.deployment.arm_blockchain_config_Deployment_file.file
    if not f.startsWith("/"):
      return err("deployment.file must be an absolute path: " & f)
  ok()

func q(s: string): string =
  ## A YAML double-quoted scalar: JSON's escapes are a subset of YAML's.
  escapeJson(s)

proc render*(c: BlockchainConfigRoot, stateDir, version: string): Rendered =
  ## The sparse user configuration for `c`, `stateDir` absolute, `version` the
  ## library's own config version (H14: the file is never upgraded and
  ## rewritten by the library). Only call it after `check` passed.
  var y = newStringOfCap(2048)
  template line(indent: int, s: string) =
    y.add repeat(' ', indent)
    y.add s
    y.add '\n'

  line 0, "version: " & q(version)
  line 0, "kms:"
  line 2, "keystore: " & q(stateDir & "/keystore.yaml")
  line 0, "state:"
  line 2, "base_folder: " & q(stateDir & "/node")
  let n = c.network
  line 0, "network:"
  line 2, "backend:"
  line 4, "swarm:"
  line 6, "host: " & q(n.listen_host)
  line 6, "port: " & $n.port
  line 6, "nat:"
  case n.nat.kind
  of BlockchainConfigNetworkNatChoiceKind.Static:
    line 8, "type: static"
    line 8, "external_address: " & q(n.external_address.get)
  of BlockchainConfigNetworkNatChoiceKind.Traversal:
    line 8, "type: traversal"
  var peers, peerIds: seq[string]
  for p in n.initial_peers.get(@[]):
    peers.add q(p)
    let id = p.peerIdOf
    if id.isSome:
      peerIds.add q(id.get)
  line 4, "initial_peers: [" & peers.join(", ") & "]"
  line 0, "blend:"
  line 2, "core:"
  line 4, "backend:"
  line 6,
    "listening_address: " &
      q("/ip4/" & n.listen_host & "/udp/" & $c.blend.port & "/quic-v1")
  line 0, "cryptarchia:"
  if c.cryptarchia.isSome:
    result.bootstrapPeriod = Opt.some(c.cryptarchia.get.prolonged_bootstrap_period)
    line 2, "service:"
    line 4, "bootstrap:"
    line 6,
      "prolonged_bootstrap_period: " &
        q($c.cryptarchia.get.prolonged_bootstrap_period & "s")
  line 2, "network:"
  line 4, "bootstrap:"
  line 6, "ibd:"
  line 8, "peers: [" & peerIds.join(", ") & "]"
  # [IMPL] The owner's (b) of 2026-11-22: the stock start serves the
  # library's HTTP API, which has no authentication, so it listens on a
  # loopback port the system picks, never on an address the configuration
  # names. `cors_origins` and `allowed_hosts` keep the library's defaults (none;
  # both levels are `#[serde(default)]`, config/api/serde.rs). README, "The
  # HTTP API".
  line 0, "api:"
  line 2, "backend:"
  line 4, "listen_address: " & q(apiListenAddress)
  line 0, "time:"
  line 2, "backend:"
  line 4, "server: " & q(c.time.ntp_server)
  if c.time.update_interval.isSome:
    line 4, "update_interval: " & q($c.time.update_interval.get & "s")
  # Standard error only (§3.3): no file sink in the state directory, no remote
  # exporter, whose headers would be credentials.
  line 0, "tracing:"
  line 2, "logger:"
  line 4, "file: null"
  line 4, "loki: null"
  line 4, "gelf: null"
  line 4, "otlp: null"
  line 4, "stdout: false"
  line 4, "stderr: true"
  if c.log.isSome:
    let l = c.log.get
    line 2, "level: " & q(l.level.levelName)
    if l.filter.isSome:
      line 2, "filter: !Env"
      line 4, "filters:"
      for (target, level) in filterEntries(l.filter.get).get(@[]):
        line 6, q(target) & ": " & q(level)
  # [G474] PoW. `mining` is no user-config field: the module calls
  # `pow_start_mining` after the start. The library merges this file over the
  # keystore's values, a list replacing a list (`config/mod.rs:163-171`), so
  # `targets: []` empties the keystore's one claim target, and auto-claim,
  # armed exactly when targets are set (`services/pow/src/service.rs:598`),
  # never arms. Absent, the keystore's target stands.
  # No bare `pow:`: a null there would replace the keystore's whole `pow`.
  let pw = c.pow.get(BlockchainConfigPow())
  let anyMining = pw.max_threads.isSome or pw.max_tickets_per_block.isSome
  let anyClaim =
    (pw.auto_claim.isSome and not pw.auto_claim.get) or pw.claim_tick_seconds.isSome
  if anyMining or anyClaim:
    let p = pw
    line 0, "pow:"
    if anyMining:
      line 2, "mining:"
      if p.max_threads.isSome:
        line 4, "max_threads: " & $p.max_threads.get
      if p.max_tickets_per_block.isSome:
        line 4, "max_tickets_per_block: " & $p.max_tickets_per_block.get
    if anyClaim:
      line 2, "auto_claim:"
      if p.auto_claim.isSome and not p.auto_claim.get:
        line 4, "targets: []"
      if p.claim_tick_seconds.isSome:
        line 4, "tick:"
        line 6, "unit: seconds"
        line 6, "value: " & $p.claim_tick_seconds.get
  result.yaml = y

{.pop.}
