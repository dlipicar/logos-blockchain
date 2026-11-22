## The library's processed-block JSON as `blockchain.chain_progress_event`
## (logos-core-nim tier5-plans/stepN-3-plan.md §3.2, "Mapping"), read by v2's
## strict reader (jreads.nim, stepN-5-plan.md §4.9). A field that is missing
## or malformed drops the event: the caller counts and logs it, and never
## publishes it half-filled.

{.push raises: [], gcsafe.}

import results
import ./generated/blockchain_module_types
import ./jreads

export results

proc parseProcessedBlock*(text: string): Result[BlockchainChainProgressEvent, string] =
  (?readProcessedBlock(text)).progress

{.pop.}
