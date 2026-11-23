/* The blockchain module's C glue (logos-core-nim tier5-plans/stepN-3-plan.md
 * §3.5, §3.6; DECISIONS G420, G423; stepN-5-plan.md §4.3, G471): the worker
 * pool that makes the library's blocking calls, the job table, the event
 * copies and destroy's waits.
 *
 * Nothing here touches Nim memory or calls Nim code. The module thread calls
 * these functions; workers and the library's threads reach the module thread
 * only through `lcn_kit_post`, with an id as the payload. */
#ifndef LBGLUE_H
#define LBGLUE_H

#include <stddef.h>
#include <stdint.h>

#include "lbmlib.h"

#ifdef __cplusplus
extern "C" {
#endif

typedef void (*lbg_post_fn)(void *payload);

enum {
  LBG_START = 1,       /* start_lb_node(text, text2 or NULL) */
  LBG_CRYPTARCHIA = 2, /* get_cryptarchia_info */
  LBG_NETWORK = 3,     /* get_network_info */
  LBG_NODE_INFO = 4,   /* get_chain_id, then get_cryptarchia_info as the liveness check */
  LBG_PEER_ID = 5,     /* get_peer_id(text) */
  LBG_SUBSCRIBE = 6,   /* subscribe_to_processed_blocks */
  LBG_GENCONFIG = 7,   /* generate_user_config(output = text, kms_file = text2) */
  /* 8: unused (N-3's test-hook stop, removed with the library's hooks) */
  /* v2's reads (stepN-5-plan.md §3). `a`, `b`: LbgArgs' 32-byte arguments. */
  LBG_FORK_DIGEST = 9,         /* get_fork_digest: big */
  /* The block reads answer the core form: no header id, no transaction hash
   * (ISSUES.md 214). */
  LBG_BLOCK = 10,              /* get_block(a): big (JSON) */
  LBG_TRANSACTION = 11,        /* get_transaction(a): big (JSON) */
  LBG_BLOCKS = 12,             /* get_blocks(n1, n2): big (JSON) */
  LBG_BLOCK_EVENTS = 13,       /* get_block_events(a): big (JSON) */
  LBG_TIME_INFO = 14,          /* get_time_info: v.time, items (EraTiming) */
  LBG_OPEN_METRICS = 15,       /* get_open_metrics: big (text) */
  /* get_deployment_info(text = user config, text2 = deployment or NULL), no
   * node needed:
   * value = genesis_time; strs = chain_id, node_version, then the protocol
   * names blend, cryptarchia, kademlia, identify, chain_sync, mempool. */
  LBG_DEPLOYMENT_INFO = 16,
  LBG_PARTICIPATE = 17,        /* participate(text, text2): status only */
  LBG_KNOWN_ADDRESSES = 18,    /* get_known_addresses: items (32 bytes each) */
  LBG_BALANCE = 19,            /* get_balance(a, b?): value */
  LBG_WALLET_NOTES = 20,       /* get_wallet_notes(a, b?): v.notes, items (WalletNote) */
  LBG_LEADER_AGED_NOTES = 21,  /* get_leader_aged_notes(b?): v.aged, items (LeaderAgedNote) */
  LBG_CLAIMABLE_VOUCHERS = 22, /* get_claimable_vouchers(b?): v.vouchers, items (ClaimableVoucher) */
  LBG_CHANNEL_STATE = 23,      /* get_channel_state(a): big (JSON) */
  LBG_POW_STATUS = 24,         /* pow_status: v.pow, items (PoWClaimTargetStatus) */
  LBG_POW_REWARDS = 25,        /* pow_claimable_rewards: v.rewards, items (uint64_t) */
  LBG_BLEND_INFO = 26,         /* blend_info: big (JSON) */
  LBG_BLEND_REQUIREMENTS = 27, /* blend_requirements: v.blend_requirements */
  LBG_BLEND_REWARDS = 28,      /* blend_rewards: v.blend_rewards */
  LBG_BLEND_STATUS = 29,       /* blend_status: v.blend, strs (the locators) */
  LBG_SUBSCRIBE_LIB = 30,      /* subscribe_to_lib_blocks */
  LBG_POW_START_MINING = 31,   /* pow_start_mining */
  /* N-5.2's spends and the two calls beside them (stepN-5-plan.md §4.3,
   * §4.4): always on the long worker, whatever class the submit names. Each
   * sets `call_ms`, the library call's own time. `b`: the tip, when has_b. */
  LBG_TRANSFER = 32,       /* transfer_funds(change a, funding list, recipient c, amount n1): hash */
  LBG_DEPOSIT = 33,        /* channel_deposit(channel a, funding c, amount n1, metadata blob): hash */
  /* channel_deposit_with_notes(channel a, notes list2, metadata blob,
   * change c, funding list, max fee n1): hash */
  LBG_DEPOSIT_NOTES = 34,
  LBG_WALLET_FUND = 35,    /* wallet_fund_tx(text): big (JSON) */
  LBG_SUBMIT_TX = 36,      /* submit_signed_transaction(text): hash */
  LBG_LEADER_CLAIM = 37,   /* leader_claim: hash */
  LBG_POW_CLAIM = 38,      /* pow_claim(a when has_a, else NULL): hash */
  LBG_BLEND_JOIN = 39,     /* blend_join_as_core_node(text, a when has_a): hash (the declaration id) */
  LBG_BLEND_WITHDRAW = 40, /* blend_withdraw: hash (tx), value (unlocks_at_epoch) */
  /* [IMPL] §4.4: the spend records off the module thread. `data` at the path
   * `text`, as keystore.nim's `writeDurable` writes a file: a new
   * `<text>.tmp`, 0600 from its creation, written, synced and renamed over
   * the path, then the directory synced; on Darwin each sync is
   * F_FULLFSYNC (fsync when the file system refuses it). Always on the store
   * worker; no node needed. `call_ms`: the write's own time. */
  LBG_WRITE_DURABLE = 41,
  /* N-5.3's key methods (stepN-5-plan.md §4.5, G473): no node needed; on a
   * short worker, one at a time (the module submits the next once the last
   * is done). `text`: the keystore; `text2`: the title; n1: the library's
   * KeyType (0 ed25519, 1 zk). The keystore's title is checked first
   * (LBG_KEY_TITLE_EXISTS). The keystore is then copied to a new
   * `<text>.tmp` (one name: one key job runs at a time), 0600 from its
   * creation; the library changes the copy, which is synced, read back and
   * renamed over the keystore, and the directory synced, each sync as
   * LBG_WRITE_DURABLE's. The directory's open is tried twice, its flush once
   * [IMPL]: after a refused flush a later success would not show that the
   * rename reached the medium. When it is not synced the job answers
   * LBG_KEY_NOT_SYNCED, the new keystore in place. `big`: the new keystore's
   * `public_keys:` lines, also with LBG_KEY_NOT_SYNCED. No secret leaves the
   * job: a library refusal's `message` is the glue's own, and every buffer
   * that held the keystore or a key is erased. */
  LBG_GENERATE_KEY = 42, /* generate_key: `text`, the new key's id */
  /* add_key with the key placed at `text3`, checked in this order: opened
   * O_NOFOLLOW | O_NONBLOCK (none: LBG_KEY_MISSING); on the descriptor, a
   * regular file with one link, mode 0600, the process's user, at most 256
   * bytes (else LBG_KEY_UNSAFE); read; 64 hex digits and at most one '\n'
   * (else LBG_KEY_MALFORMED). Once read, `value` is 1 while the file is
   * there: after a refusal, and when its removal failed. Once the keystore
   * is in place and its directory synced, the file is overwritten with
   * zeros, synced and removed, and the directory synced. With
   * LBG_KEY_NOT_SYNCED the file is left as it is: it may be the key's only
   * copy on the medium. */
  LBG_ADD_PLACED_KEY = 43
};

/* The worker classes (G471): four short workers, one for the watchdog, so the
 * liveness check never waits behind another call, one long worker, which
 * serializes the module's spends (N-5.2), and one store worker, for the spend
 * records' writes (§4.4: over 5 ms on the slowest machine). Each class has
 * its own queue. [IMPL] The store worker runs one job at a time, and the
 * module submits one at a time (the records' whole table, at most
 * LBG_MAX_DATA, 4 MiB): LBG_WRITE_DURABLE's fixed `<text>.tmp` relies on
 * it. */
enum { LBG_SHORT = 0, LBG_WATCH = 1, LBG_LONG = 2, LBG_STORE = 3 };

/* Events: which subscription a copy came from. */
enum { LBG_STREAM_BLOCKS = 0, LBG_STREAM_LIB = 1 };

/* `code` values of the glue's own, beside the library's OperationStatusCode
 * (0 = Ok, 13 = NodeStopped). */
enum {
  LBG_NO_NODE = -2,   /* no node: not started, or already shut down */
  LBG_TRUNCATED = -3, /* the library's answer does not fit the contract */
  LBG_UNSUPPORTED = -4, /* a job kind this build does not have */
  LBG_TOO_LARGE = -5,   /* `big` passed the job's `max_big` */
  LBG_NO_MEMORY = -6,   /* the glue's copy could not be made */
  LBG_IO_ERROR = -7,    /* LBG_WRITE_DURABLE, the key jobs: a file was not written; `message` says why */
  /* The key jobs' refusals (stepN-5-plan.md §4.5). */
  LBG_KEY_TITLE_EXISTS = -8, /* the keystore holds the title */
  LBG_KEY_MISSING = -9,      /* no file at the placed key's path */
  LBG_KEY_UNSAFE = -10,      /* not a private regular file of this user, one link, ≤ 256 bytes */
  LBG_KEY_MALFORMED = -11,   /* not 64 hex digits and at most one newline */
  LBG_KEY_NOT_SYNCED = -12   /* the new keystore is in place, its directory not synced */
};

enum { LBG_MESSAGE_LEN = 512, LBG_CHAIN_ID_LEN = 256, LBG_PEER_ID_LEN = 128 };

/* [IMPL] A spend's lists: at most 255 entries of 32 bytes (the library's
 * MAX_INPUTS), and at most 1024 bytes of metadata (the contract's bound).
 * Longer ones answer 0 at submit. */
enum { LBG_MAX_LIST = 255, LBG_MAX_BLOB = 1024 };

/* [IMPL] LBG_WRITE_DURABLE's bytes: at most 4 MiB (the records' table is
 * about 150 KB, §4.4). More answers 0 at submit. */
enum { LBG_MAX_DATA = 4 << 20 };

/* A job's arguments; the strings are copied at submit. */
typedef struct {
  const char *text, *text2;
  int32_t has_a, has_b;
  uint8_t a[32], b[32];
  uint64_t n1, n2;
  /* `big` longer than this answers LBG_TOO_LARGE (0: no bound but the glue's). */
  uint64_t max_big;
  /* N-5.2's spends: a third 32-byte argument, two lists of 32-byte entries
   * and a byte string, all copied at submit. */
  int32_t has_c;
  uint8_t c[32];
  const uint8_t *list;  /* nlist entries */
  size_t nlist;
  const uint8_t *list2; /* nlist2 entries */
  size_t nlist2;
  const uint8_t *blob;
  size_t blob_len;
  /* LBG_WRITE_DURABLE: the file's bytes, copied at submit. */
  const uint8_t *data;
  size_t data_len;
  /* LBG_ADD_PLACED_KEY: the placed key's path, copied at submit. */
  const char *text3;
} LbgArgs;

/* A library value, copied, with every pointer it held cleared: the arrays go
 * to `items`, the strings to `strs`. Only the member the kind names is set. */
typedef union {
  struct TimeInfo time;
  struct WalletNotes notes;
  struct LeaderAgedNotes aged;
  struct ClaimableVouchers vouchers;
  struct PoWStatus pow;
  struct PoWClaimableRewards rewards;
  struct BlendRequirements blend_requirements;
  struct BlendRewards blend_rewards;
  struct BlendStatus blend;
} LbgValue;

typedef struct {
  int32_t code;                       /* the library's OperationStatusCode, or LBG_* */
  char message[LBG_MESSAGE_LEN + 1];  /* the library's message, cut to 512 bytes */
  /* LBG_CRYPTARCHIA; LBG_NODE_INFO's liveness check */
  uint8_t tip[32], lib[32];
  uint64_t slot, lib_slot, height;
  int32_t mode;                       /* the library's State */
  /* LBG_NETWORK */
  uint64_t peers, discovered_peers;
  uint32_t connections, pending_connections;
  /* LBG_NODE_INFO, LBG_PEER_ID */
  char text[LBG_CHAIN_ID_LEN + 1];
  /* v2. The three pointers are the glue's malloc'd copies, never the
   * library's; lbg_release frees them. */
  int32_t kind;
  uint64_t value;                     /* LBG_BALANCE; LBG_DEPLOYMENT_INFO's genesis_time */
  LbgValue v;
  char *big;                          /* NUL-terminated */
  size_t big_len;
  void *items;                        /* nitems elements of the kind's type */
  size_t nitems;
  char *strs;                         /* nstrs NUL-terminated strings, back to back */
  size_t strs_len, nstrs;
  /* N-5.2's spends: the transaction's hash (LBG_BLEND_JOIN: the declaration
   * id) and the library call's own time, without a test hook's delay. */
  uint8_t hash[32];
  double call_ms;
} LbgResult;

/* Counts the tests read; every field only grows within one instance. */
typedef struct {
  uint64_t jobs_made, jobs_freed;
  uint64_t abandoned_freed;        /* by the worker whose call returned after its caller left */
  uint64_t queued_cancelled;       /* removed while queued */
  uint64_t done_freed_at_destroy;  /* done, but the kit dropped its lbg_done */
  uint64_t queued_dropped;         /* queued when destroy closed the queue */
  uint64_t copies_made, copies_freed;
  uint64_t copies_freed_at_destroy; /* the kit dropped their lbg_event */
  uint64_t copies_overflowed;      /* not copied: the table was full */
  uint64_t callbacks_after_close;  /* library callbacks that met the closed mark */
  uint64_t takes_after_close;      /* lbg_take / lbg_take_event that met it */
  uint64_t long_refused;           /* lbg_submit_with refusals: the long queue was full */
} LbgCounters;

typedef struct {
  int32_t shutdown_code;              /* shutdown_node's status; 0 also with no node */
  char shutdown_message[LBG_MESSAGE_LEN + 1];
  int32_t abandoned;                  /* running jobs destroy found */
  double wait_ms, shutdown_ms, join_ms, total_ms;
  LbgCounters counters;
} LbgDestroyReport;

/* The instance's start (initModule). Refused (-1) while an instance is live:
 * one per process (G111). `state_dir` is only used by test-hook builds. */
int lbg_setup(void *poster, lbg_post_fn on_done, lbg_post_fn on_event, const char *state_dir);

/* A job; its strings are copied. The id, or 0 when the queue is closed or full. */
uint64_t lbg_submit(int kind, const char *text, const char *text2);

/* The same in a worker class (LBG_SHORT, LBG_WATCH, LBG_LONG, LBG_STORE),
 * with typed arguments. A spend always goes to LBG_LONG and LBG_WRITE_DURABLE
 * to LBG_STORE, which takes no other kind. 0 also when the class's queue is
 * full (LBG_LONG: 8 queued), or a list, the blob or the data is over its
 * bound. */
uint64_t lbg_submit_with(int kind, int cls, const LbgArgs *args);

/* How many long jobs submitted now would be queued: the long queue's room
 * (8 queued), bounded by the job table's; 0 when the glue is closed. Only
 * the module thread submits, so the answer holds until its next submit. */
int lbg_long_room(void);

/* Frees what a taken result's pointers hold, and clears them. */
void lbg_release(LbgResult *r);

/* On the module thread, from the posted callback: 1 with the result (the job
 * is removed), 0 when the job is gone, -1 when the glue is closed. */
int lbg_take(uint64_t id, LbgResult *out);

/* A cancelled call: a queued job is removed, a running one abandoned (its
 * worker frees its result), a done one freed. */
void lbg_cancel(uint64_t id);

/* A cancelled spend (stepN-5-plan.md §4.3): 1 when the job was queued and is
 * removed, never to run; 0 otherwise, and a running or done job is left as
 * it is, never abandoned. */
int lbg_cancel_queued(uint64_t id);

/* On the module thread, from the posted callback: 1 with the event's JSON
 * (free it with lbg_free_event) or with *end set (the stream ended), 0 when the
 * copy is gone, -1 when the glue is closed. */
int lbg_take_event(uint64_t id, char **json, int *end);
/* The same, with the copy's stream (LBG_STREAM_*). */
int lbg_take_event_from(uint64_t id, char **json, int *end, int *stream);
void lbg_free_event(char *json);

/* destroyModule's steps 2-6 (§3.6), on the module thread, which it blocks. */
void lbg_destroy(LbgDestroyReport *report);

#ifdef LCN_TEST_HOOKS
/* Test-hook builds only (core's no-test-hooks rule): every LBG_NETWORK job
 * first sleeps `network_slow_ms`. */
void lbg_test_configure(uint32_t network_slow_ms);
/* Test-hook builds only (T7, T16): every long job first sleeps
 * `long_slow_ms`, outside its `call_ms`. */
void lbg_test_long_slow(uint32_t long_slow_ms);
/* Test-hook builds only (G479's condition 4): `blend_withdraw` answers a
 * stock success with this hash (32 bytes) and epoch, in place of the call. */
void lbg_test_withdraw_stub(const uint8_t *tx_hash, uint32_t unlocks_at_epoch);
/* Test-hook builds only (T17): a key job that has its new keystore copy
 * writes `<state_dir>/lcn-test-hooks.key-paused` and sleeps `pause_ms` before
 * the rename, so a test can kill the process there. */
void lbg_test_key_pause(uint32_t pause_ms);
/* Test-hook builds only (T17): after a key job's rename, 1: the directory's
 * flush fails (EIO); 2: its first open fails (EMFILE), so the second is
 * tried; 0: neither. */
void lbg_test_key_dir_fail(int mode);
/* Test-hook builds only: every `big` and every event, as the library wrote
 * it, also goes to `<dir>/<seq>-<name>.json` (the golden capture, T13); NULL
 * stops it. */
void lbg_test_capture(const char *dir);
/* Test-hook builds only (T14): the stream's `end_at`th event (from 1; 0:
 * never) ends it as the library's NULL would, and the module's next subscribe
 * re-arms it; its `corrupt_at`th becomes a malformed payload. */
void lbg_test_stream_faults(int stream, uint64_t end_at, uint64_t corrupt_at);
#endif

#ifdef __cplusplus
}
#endif

#endif
