## SHA-256 for the deployment's digest (blockchain_config.cddl `deployment.sha256`; DECISIONS G441):
## BearSSL's `br_sha256` through nim-bearssl. Only its hash ABI module is imported, so only BearSSL's
## hash sources compile into the module library; the kit's export list keeps their symbols private.
## nim-bearssl is chronos's own dependency, so it adds no package to the lock.

import bearssl/abi/bearssl_hash

type Sha256Digest* = array[32, byte]

proc sha256*(data: openArray[byte]): Sha256Digest =
  var ctx: Sha256Context
  sha256Init(ctx)
  if data.len > 0:
    sha256Update(ctx, unsafeAddr data[0], csize_t(data.len))
  sha256Out(ctx, addr result[0])

proc sha256*(data: string): Sha256Digest =
  sha256(data.toOpenArrayByte(0, data.high))
