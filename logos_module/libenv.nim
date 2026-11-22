## [IMPL] I133: the library's environment names, which `_init` refuses.
##
## The library reads its process's environment through clap's `env =`
## attributes (nodes/node/binary/src/config/mod.rs) at call time:
## `generate_user_config` (exiting the process on a value it cannot parse,
## ISSUES.md 206), `get_deployment_info` (213) and `start_lb_node`. The module
## wraps those entries as they are (the owner's rule of 2026-11-22). A Module
## Host's environment is the Runtime's allow-list, `module_host_env`, and empty
## without one, so these names reach the library only if an operator lists
## them there or a host embeds the module in a process that has them. `_init`
## then refuses before any library call, naming the first one present: only
## presence counts, so an empty value counts as set.
##
## A test compares this list with the pinned source's attributes
## (tests/test_units.nim, "I133"). Third-party variables the library's dependencies
## read, such as tokio's `TOKIO_WORKER_THREADS`, are not checked (README).

{.push raises: [], gcsafe.}

import std/os
import results

const libraryEnvNames* = [
  "BLEND_ABSTAIN_ON_FAILURE", "BLEND_ADDR", "BLEND_SECRET_KEY_ID",
  "BLEND_SIGNING_KEY_ID", "CRYPTARCHIA_FUNDING_PK", "DEPLOYMENT", "HTTP_ALLOWED_HOST",
  "HTTP_CORS_ORIGIN", "HTTP_HOST", "LOG_ADDR", "LOG_APPENDER", "LOG_APPENDER_MAX_FILES",
  "LOG_BACKEND", "LOG_DIR", "LOG_FILTER", "LOG_FORMAT", "LOG_LEVEL", "LOG_PATH",
  "NET_HOST", "NET_INITIAL_PEERS", "NET_NODE_KEY", "NET_PORT", "SDP_FUNDING_PK",
  "STATE_PATH",
] ## sorted

proc libraryEnvPresent*(): Opt[string] =
  ## The first of `libraryEnvNames` set in this process's environment, empty
  ## or not.
  for name in libraryEnvNames:
    if existsEnv(name):
      return Opt.some(name)
  Opt.none(string)

func libraryEnvRefusal*(name: string): string =
  "the environment sets " & name &
    ", which the blockchain library reads in place of the module's configuration;" &
    " remove it from module_host_env or from the embedding process (I133)"
