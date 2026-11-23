/* The blockchain module's C glue (logos-core-nim tier5-plans/stepN-3-plan.md
 * §3.5, §3.6; DECISIONS G420, G423). See lbglue.h.
 *
 * State, in two parts:
 * - static, never freed: the mutex, the conditions, the `closed` mark, the id
 *   counter, the poster and the two posted functions. A callback that runs
 *   late can always test them;
 * - per instance, freed by destroy's step 6: the job table, the event-copy
 *   table, the workers and the node.
 * Ids come from the static counter, never reset, so an id is never reused in
 * the process: a post left over from an earlier instance finds nothing.
 *
 * A job is queued, running, done or abandoned; every change is made under the
 * mutex, so exactly one side frees a job. Rust memory is freed only with the
 * library's own free functions, inside the trampolines; Nim never sees it. */
#include "lbglue.h"

#include <errno.h>
#include <fcntl.h>
#include <pthread.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <time.h>
#include <unistd.h>

#include "lbmlib.h"

void lcn_kit_post(void *poster, void (*fn)(void *), void *payload);

enum { J_FREE = 0, J_QUEUED, J_RUNNING, J_DONE, J_ABANDONED };
/* [IMPL] G471: four short workers (N-3's §3.5), one watchdog, one long, and
 * N-5.2's store worker (§4.4). */
#define LBG_SHORT_WORKERS 4
#define LBG_WORKERS (LBG_SHORT_WORKERS + 3)
#define LBG_LONG_QUEUE 8   /* [IMPL] queued long jobs; more answer 0 at submit */
#define LBG_MAX_BIG ((size_t)256 << 20) /* [IMPL] no `big` copy above 256 MiB */
#define LBG_MAX_JOBS 256   /* [IMPL] a full table answers 0 at submit */
#define LBG_MAX_COPIES 4096 /* [IMPL] events beyond it are counted and dropped */

typedef struct {
  uint64_t id;
  int state;
  int kind;
  int cls;
  char *text, *text2;
  int32_t has_a, has_b;
  uint8_t a[32], b[32];
  uint64_t n1, n2, max_big;
  int32_t has_c;
  uint8_t c[32];
  uint8_t *list, *list2, *blob, *data; /* the glue's copies */
  size_t nlist, nlist2, blob_len, data_len;
  LbgResult res;
} Job;

typedef struct {
  uint64_t id;
  char *json; /* NULL with end set: the stream ended */
  int end;
  int stream; /* LBG_STREAM_* */
} Copy;

/* Static part: never freed. */
static pthread_mutex_t mu = PTHREAD_MUTEX_INITIALIZER;
static pthread_cond_t work_cv = PTHREAD_COND_INITIALIZER;
static pthread_cond_t idle_cv = PTHREAD_COND_INITIALIZER;
static int closed = 1;
static uint64_t next_id = 1;
static void *poster;
static lbg_post_fn post_done, post_event;
static LbgCounters counters;

/* Per instance: made by lbg_setup, freed by lbg_destroy. */
static Job *jobs;
static Copy *copies;
static size_t ncopies;
static int running;
static pthread_t workers[LBG_WORKERS];
static int nworkers;
static struct LogosBlockchainNode *node;

#ifdef LCN_TEST_HOOKS
static uint32_t test_network_slow_ms;
static uint32_t test_long_slow_ms;
/* `withdraw_stub`: the success the library's `blend_withdraw` would answer,
 * in place of the call (G479's condition 4). */
static int test_withdraw_set;
static uint8_t test_withdraw_hash[32];
static uint32_t test_withdraw_epoch;
static char *test_state_dir;
static uint64_t test_last_job_id, test_last_copy_id;
static int test_block_captured;
static char *test_capture_dir; /* every `big` and event, as the library wrote it */
static uint64_t test_capture_seq;
/* T14's stream faults, per stream: the event number that ends it (as the
 * library's NULL), that one replaced by a malformed payload, and whether the
 * stream is ended until the module subscribes again. That subscribe re-arms
 * the library's live subscription instead of opening a second one, whose
 * events would come twice. */
static uint64_t test_end_at[2], test_corrupt_at[2], test_seen[2];
static int test_ended[2];

/* The golden capture (stepN-5-plan.md §4.2): `<dir>/<seq>-<name>.json`, the
 * library's own text, written under a temporary name and renamed. */
static void capture_text(const char *name, const char *data) {
  pthread_mutex_lock(&mu);
  char *dir = test_capture_dir ? strdup(test_capture_dir) : NULL;
  uint64_t seq = ++test_capture_seq;
  pthread_mutex_unlock(&mu);
  if (!dir || !data) {
    free(dir);
    return;
  }
  char path[4300], tmp[4310];
  snprintf(path, sizeof path, "%s/%06llu-%s.json", dir, (unsigned long long)seq, name);
  snprintf(tmp, sizeof tmp, "%s.tmp", path);
  free(dir);
  FILE *f = fopen(tmp, "w");
  if (!f) return;
  fputs(data, f);
  if (fclose(f) == 0) rename(tmp, path);
}

/* T6: the first processed block as the library's serializer wrote it, for
 * the test to map against the event the module published. */
static void capture_block(const char *dir, const char *data) {
  char path[4200], tmp[4210];
  snprintf(path, sizeof path, "%s/lcn-test-hooks.first-block.json", dir);
  snprintf(tmp, sizeof tmp, "%s.tmp", path);
  FILE *f = fopen(tmp, "w");
  if (!f) return;
  fputs(data, f);
  if (fclose(f) == 0) rename(tmp, path);
}
#endif

static double now_ms(void) {
  struct timespec ts;
  clock_gettime(CLOCK_MONOTONIC, &ts);
  return (double)ts.tv_sec * 1e3 + (double)ts.tv_nsec / 1e6;
}

static void cut(char *dst, size_t cap, const char *src) {
  if (!src) {
    dst[0] = 0;
    return;
  }
  snprintf(dst, cap, "%s", src);
}

/* The status into the result: code and the library's message; frees it. */
static void take_status(LbgResult *r, struct OperationStatus st) {
  r->code = (int32_t)st.code;
  r->message[0] = 0;
  if (st.code != Ok) {
    cut(r->message, sizeof r->message, st.message);
    free_operation_status(st);
  }
}

static void free_text(char *s) {
  struct OperationStatus st = free_cstring(s);
  if (st.code != Ok) free_operation_status(st);
}

#ifdef LCN_TEST_HOOKS
static const char *kind_name(int kind) {
  switch (kind) {
  case LBG_FORK_DIGEST: return "fork_digest";
  case LBG_BLOCK: return "block";
  case LBG_TRANSACTION: return "transaction";
  case LBG_BLOCKS: return "blocks";
  case LBG_BLOCK_EVENTS: return "block_events";
  case LBG_OPEN_METRICS: return "open_metrics";
  case LBG_CHANNEL_STATE: return "channel_state";
  case LBG_BLEND_INFO: return "blend_info";
  case LBG_WALLET_FUND: return "wallet_fund";
  default: return "other";
  }
}
#endif

/* A library C string into `r->big`, the glue's copy; the library's is freed. */
static void take_big(LbgResult *r, char *s, uint64_t max, int kind) {
  if (!s) {
    r->code = LBG_TRUNCATED;
    snprintf(r->message, sizeof r->message, "the library answered no text");
    return;
  }
#ifdef LCN_TEST_HOOKS
  capture_text(kind_name(kind), s);
#else
  (void)kind;
#endif
  size_t n = strlen(s);
  if ((max && n > max) || n > LBG_MAX_BIG) {
    r->code = LBG_TOO_LARGE;
    snprintf(r->message, sizeof r->message, "the library's answer is %zu bytes", n);
  } else if (!(r->big = malloc(n + 1))) {
    r->code = LBG_NO_MEMORY;
    snprintf(r->message, sizeof r->message, "no memory for %zu bytes", n);
  } else {
    memcpy(r->big, s, n + 1);
    r->big_len = n;
  }
  free_text(s);
}

/* `n` elements of `size` bytes into `r->items`; 0 when they cannot be copied. */
static int take_items(LbgResult *r, const void *src, size_t n, size_t size) {
  r->nitems = 0;
  if (n == 0) return 1;
  if (!src || n > SIZE_MAX / size || !(r->items = malloc(n * size))) {
    r->code = LBG_NO_MEMORY;
    snprintf(r->message, sizeof r->message, "no memory for %zu items", n);
    return 0;
  }
  memcpy(r->items, src, n * size);
  r->nitems = n;
  return 1;
}

/* `n` C strings into `r->strs`, back to back, each with its NUL. */
static int take_strs(LbgResult *r, char *const *src, size_t n) {
  size_t total = 0;
  for (size_t i = 0; i < n; i++) total += (src[i] ? strlen(src[i]) : 0) + 1;
  r->nstrs = 0;
  r->strs_len = 0;
  if (n == 0) return 1;
  if (!(r->strs = malloc(total))) {
    r->code = LBG_NO_MEMORY;
    snprintf(r->message, sizeof r->message, "no memory for %zu strings", n);
    return 0;
  }
  size_t at = 0;
  for (size_t i = 0; i < n; i++) {
    size_t l = src[i] ? strlen(src[i]) : 0;
    if (l) memcpy(r->strs + at, src[i], l);
    r->strs[at + l] = 0;
    at += l + 1;
  }
  r->strs_len = total;
  r->nstrs = n;
  return 1;
}

static void drop_status(struct OperationStatus st) {
  if (st.code != Ok) free_operation_status(st);
}

void lbg_release(LbgResult *r) {
  free(r->big);
  free(r->items);
  free(r->strs);
  r->big = NULL;
  r->items = NULL;
  r->strs = NULL;
  r->big_len = r->nitems = r->strs_len = r->nstrs = 0;
}

/* A library C string into `dst`, freed with the library's free_cstring. */
static void take_text(LbgResult *r, char *dst, size_t cap, char *s) {
  if (!s) return;
  if (strlen(s) >= cap) {
    r->code = LBG_TRUNCATED;
    snprintf(r->message, sizeof r->message, "the library's answer is longer than %zu bytes",
             cap - 1);
  } else {
    memcpy(dst, s, strlen(s) + 1);
  }
  struct OperationStatus st = free_cstring(s);
  if (st.code != Ok) free_operation_status(st);
}

static void cryptarchia(LbgResult *r, struct LogosBlockchainNode *n) {
  FfiCryptarchiaInfoResult c = get_cryptarchia_info(n);
  take_status(r, c.error);
  if (r->code == Ok && c.value) {
    memcpy(r->tip, c.value->tip, 32);
    memcpy(r->lib, c.value->lib, 32);
    r->slot = c.value->slot;
    r->lib_slot = c.value->lib_slot;
    r->height = c.value->height;
    r->mode = (int32_t)c.value->mode;
    free_cryptarchia_info(c.value);
  }
}

static void on_block(const char *data);
static void on_lib(const char *data);

/* v2's reads with a struct value (stepN-5-plan.md §3): the value copied, its
 * arrays and strings to the result's own memory, then the library's freed. */
static void run_read(Job *j, struct LogosBlockchainNode *n) {
  LbgResult *r = &j->res;
  const HeaderId *tip = j->has_b ? (const HeaderId *)j->b : NULL;
  switch (j->kind) {
  case LBG_FORK_DIGEST: {
    FfiGetForkDigestResult s = get_fork_digest(n);
    take_status(r, s.error);
    if (r->code == Ok) take_big(r, s.value, j->max_big, j->kind);
    break;
  }
  case LBG_BLOCK: {
    FfiGetBlockResult s = get_block(n, (const HeaderId *)j->a);
    take_status(r, s.error);
    if (r->code == Ok) take_big(r, s.value, j->max_big, j->kind);
    break;
  }
  case LBG_TRANSACTION: {
    FfiGetTransactionResult s = get_transaction(n, (const TxHash *)j->a);
    take_status(r, s.error);
    if (r->code == Ok) take_big(r, s.value, j->max_big, j->kind);
    break;
  }
  case LBG_BLOCKS: {
    FfiGetBlocksResult s = get_blocks(n, j->n1, j->n2);
    take_status(r, s.error);
    if (r->code == Ok) take_big(r, s.value, j->max_big, j->kind);
    break;
  }
  case LBG_BLOCK_EVENTS: {
    FfiGetBlockEventsResult s = get_block_events(n, (const HeaderId *)j->a);
    take_status(r, s.error);
    if (r->code == Ok) take_big(r, s.value, j->max_big, j->kind);
    break;
  }
  case LBG_OPEN_METRICS: {
    FfiGetOpenMetricsResult s = get_open_metrics(n);
    take_status(r, s.error);
    if (r->code == Ok) take_big(r, s.value, j->max_big, j->kind);
    break;
  }
  case LBG_CHANNEL_STATE: {
    FfiGetChannelStateResult s = get_channel_state(n, j->a);
    take_status(r, s.error);
    if (r->code == Ok) take_big(r, s.value, j->max_big, j->kind);
    break;
  }
  case LBG_BLEND_INFO: {
    FfiBlendInfoResult s = blend_info(n);
    take_status(r, s.error);
    if (r->code == Ok) take_big(r, s.value, j->max_big, j->kind);
    break;
  }
  case LBG_TIME_INFO: {
    FfiTimeInfoResult s = get_time_info(n);
    take_status(r, s.error);
    if (r->code == Ok && s.value) {
      r->v.time = *s.value;
      r->v.time.era_timings = NULL;
      take_items(r, s.value->era_timings, s.value->era_timings_len, sizeof(struct EraTiming));
      drop_status(free_time_info(s.value));
    }
    break;
  }
  case LBG_KNOWN_ADDRESSES: {
    FfiKnownAddressesResult s = get_known_addresses(n);
    take_status(r, s.error);
    if (r->code == Ok) {
      size_t len = s.value.len;
      if (len > 0 && (len > SIZE_MAX / 32 || !(r->items = malloc(len * 32)))) {
        r->code = LBG_NO_MEMORY;
        snprintf(r->message, sizeof r->message, "no memory for %zu addresses", len);
      } else {
        for (size_t i = 0; i < len; i++) memcpy((uint8_t *)r->items + 32 * i, s.value.addresses[i], 32);
        r->nitems = len;
      }
      drop_status(free_known_addresses(s.value));
    }
    break;
  }
  case LBG_BALANCE: {
    FfiBalanceResult s = get_balance(n, j->a, tip);
    take_status(r, s.error);
    if (r->code == Ok) r->value = s.value;
    break;
  }
  case LBG_WALLET_NOTES: {
    FfiWalletNotesResult s = get_wallet_notes(n, j->a, tip);
    take_status(r, s.error);
    if (r->code == Ok) {
      r->v.notes = s.value;
      r->v.notes.notes = NULL;
      take_items(r, s.value.notes, s.value.len, sizeof(struct WalletNote));
      drop_status(free_wallet_notes(s.value));
    }
    break;
  }
  case LBG_LEADER_AGED_NOTES: {
    FfiLeaderAgedNotesResult s = get_leader_aged_notes(n, tip);
    take_status(r, s.error);
    if (r->code == Ok) {
      r->v.aged = s.value;
      r->v.aged.notes = NULL;
      take_items(r, s.value.notes, s.value.len, sizeof(struct LeaderAgedNote));
      drop_status(free_leader_aged_notes(s.value));
    }
    break;
  }
  case LBG_CLAIMABLE_VOUCHERS: {
    FfiClaimableVouchersResult s = get_claimable_vouchers(n, tip);
    take_status(r, s.error);
    if (r->code == Ok) {
      r->v.vouchers = s.value;
      r->v.vouchers.vouchers = NULL;
      take_items(r, s.value.vouchers, s.value.len, sizeof(struct ClaimableVoucher));
      drop_status(free_claimable_vouchers(s.value));
    }
    break;
  }
  case LBG_POW_STATUS: {
    FfiPoWStatusResult s = pow_status(n);
    take_status(r, s.error);
    if (r->code == Ok) {
      r->v.pow = s.value;
      r->v.pow.auto_claim.targets = NULL;
      take_items(r, s.value.auto_claim.targets, s.value.auto_claim.targets_len,
                 sizeof(struct PoWClaimTargetStatus));
      drop_status(free_pow_status(s.value));
    }
    break;
  }
  case LBG_POW_REWARDS: {
    FfiPoWClaimableRewardsResult s = pow_claimable_rewards(n);
    take_status(r, s.error);
    if (r->code == Ok) {
      r->v.rewards = s.value;
      r->v.rewards.slots_until_expiry = NULL;
      take_items(r, s.value.slots_until_expiry, s.value.len, sizeof(uint64_t));
      drop_status(free_pow_claimable_rewards(s.value));
    }
    break;
  }
  case LBG_BLEND_REQUIREMENTS: {
    FfiBlendRequirementsResult s = blend_requirements(n);
    take_status(r, s.error);
    if (r->code == Ok) r->v.blend_requirements = s.value;
    break;
  }
  case LBG_BLEND_REWARDS: {
    FfiBlendRewardsResult s = blend_rewards(n);
    take_status(r, s.error);
    if (r->code == Ok) r->v.blend_rewards = s.value;
    break;
  }
  case LBG_BLEND_STATUS: {
    FfiBlendStatusResult s = blend_status(n);
    take_status(r, s.error);
    if (r->code == Ok) {
      r->v.blend = s.value;
      struct Locators *l = &r->v.blend.sdp.declaration.value.declaration.locators;
      l->locators = NULL;
      if (s.value.sdp.declaration.is_some) {
        const struct Locators *src = &s.value.sdp.declaration.value.declaration.locators;
        take_strs(r, src->locators, src->len);
      }
      drop_status(free_blend_status(s.value));
    }
    break;
  }
  default:
    r->code = LBG_UNSUPPORTED;
    snprintf(r->message, sizeof r->message, "unknown job kind %d", j->kind);
  }
}

static int is_spend(int kind) { return kind >= LBG_TRANSFER && kind <= LBG_BLEND_WITHDRAW; }

/* N-5.2's spends and the two calls beside them, on the long worker
 * (stepN-5-plan.md §4.3). The stock entries, as they are: each runs
 * `block_on` on the node's runtime and returns once the mempool took the
 * transaction (`pow_claim`: once Blend published it). */
static void run_spend(Job *j, struct LogosBlockchainNode *n) {
  LbgResult *r = &j->res;
  const HeaderId *tip = j->has_b ? (const HeaderId *)j->b : NULL;
  const uint8_t *keys[LBG_MAX_LIST];
  for (size_t i = 0; i < j->nlist; i++) keys[i] = j->list + 32 * i;
  const uint8_t *meta = j->blob_len ? j->blob : NULL;
  double t0 = now_ms();
  switch (j->kind) {
  case LBG_TRANSFER: {
    TransferFundsArguments a = {
        .optional_tip = tip,
        .change_public_key = j->a,
        .funding_public_keys = keys,
        .funding_public_keys_len = j->nlist,
        .recipient_public_key = j->c,
        .amount = j->n1,
    };
    FfiTransferFundsResult s = transfer_funds(n, &a);
    take_status(r, s.error);
    if (r->code == Ok) memcpy(r->hash, s.value, 32);
    break;
  }
  case LBG_DEPOSIT: {
    ChannelDepositArguments a = {
        .optional_tip = tip,
        .channel_id = j->a,
        .funding_public_key = j->c,
        .amount = j->n1,
        .metadata = meta,
        .metadata_len = j->blob_len,
    };
    FfiChannelDepositResult s = channel_deposit(n, &a);
    take_status(r, s.error);
    if (r->code == Ok) memcpy(r->hash, s.value, 32);
    break;
  }
  case LBG_DEPOSIT_NOTES: {
    ChannelDepositWithNotesArguments a = {
        .optional_tip = tip,
        .channel_id = j->a,
        .input_note_ids = (const NoteId *)j->list2,
        .input_note_ids_len = j->nlist2,
        .metadata = meta,
        .metadata_len = j->blob_len,
        .change_public_key = j->c,
        .funding_public_keys = keys,
        .funding_public_keys_len = j->nlist,
        .max_tx_fee = j->n1,
    };
    FfiChannelDepositResult s = channel_deposit_with_notes(n, &a);
    take_status(r, s.error);
    if (r->code == Ok) memcpy(r->hash, s.value, 32);
    break;
  }
  case LBG_WALLET_FUND: {
    FfiWalletFundResult s = wallet_fund_tx(n, j->text ? j->text : "");
    take_status(r, s.error);
    if (r->code == Ok) take_big(r, s.value, j->max_big, j->kind);
    break;
  }
  case LBG_SUBMIT_TX: {
    FfiSubmitTransactionResult s = submit_signed_transaction(n, j->text ? j->text : "");
    take_status(r, s.error);
    if (r->code == Ok) memcpy(r->hash, s.value, 32);
    break;
  }
  case LBG_LEADER_CLAIM: {
    FfiLeaderClaimResult s = leader_claim(n);
    take_status(r, s.error);
    if (r->code == Ok) memcpy(r->hash, s.value, 32);
    break;
  }
  case LBG_POW_CLAIM: {
    FfiPoWClaimResult s = pow_claim(n, j->has_a ? j->a : NULL);
    take_status(r, s.error);
    if (r->code == Ok) memcpy(r->hash, s.value, 32);
    break;
  }
  case LBG_BLEND_JOIN: {
    FfiStatusResult_DeclarationId s =
        blend_join_as_core_node(n, j->text ? j->text : "", j->has_a ? j->a : NULL);
    take_status(r, s.error);
    if (r->code == Ok) memcpy(r->hash, s.value._0, 32);
    break;
  }
  case LBG_BLEND_WITHDRAW: {
    /* At e0d79cc25 it fails (ISSUES.md 217); wrapped as it is. */
    FfiStatusResult_BlendWithdrawal s;
#ifdef LCN_TEST_HOOKS
    /* A stock successful result, laid out as the library's header has it,
     * so the copy below, the record and the `withdrawn` answer are tested
     * without the library (G479's condition 4). */
    pthread_mutex_lock(&mu);
    int stub = test_withdraw_set;
    if (stub) {
      memset(&s, 0, sizeof s);
      s.error.code = Ok;
      s.error.message = NULL;
      memcpy(s.value.tx_hash, test_withdraw_hash, 32);
      s.value.unlocks_at_epoch = test_withdraw_epoch;
    }
    pthread_mutex_unlock(&mu);
    if (!stub)
#endif
      s = blend_withdraw(n);
    take_status(r, s.error);
    if (r->code == Ok) {
      memcpy(r->hash, s.value.tx_hash, 32);
      r->value = s.value.unlocks_at_epoch;
    }
    break;
  }
  default:
    r->code = LBG_UNSUPPORTED;
    snprintf(r->message, sizeof r->message, "unknown job kind %d", j->kind);
  }
  r->call_ms = now_ms() - t0;
}

/* One job's library call, on a worker, with no lock held. */
#ifdef LCN_TEST_HOOKS
/* A subscribe after a faked end: the library's subscription still runs. */
static int test_rearm(int stream) {
  pthread_mutex_lock(&mu);
  int was = test_ended[stream];
  test_ended[stream] = 0;
  pthread_mutex_unlock(&mu);
  return was;
}
#endif

/* LBG_WRITE_DURABLE: keystore.nim's `writePrivate`, then the directory synced
 * (`writeDurable`), so the rename is on the medium when the job ends. */
static void io_failed(LbgResult *r, int e, const char *what, const char *path) {
  r->code = LBG_IO_ERROR;
  snprintf(r->message, sizeof r->message, "%s %s: %s", what, path, strerror(e));
}

/* [IMPL] To the medium, not only to the drive (core's durable.nim
 * `flushFd`): on Darwin fsync stops at the drive's cache, and F_FULLFSYNC
 * goes on; a file system that refuses it gets fsync, the best there is.
 * Plain fsync elsewhere. */
static int flush_fd(int fd) {
#ifdef __APPLE__
  if (fcntl(fd, F_FULLFSYNC) == 0) return 0;
#endif
  return fsync(fd);
}

static void write_durable(LbgResult *r, const char *path, const uint8_t *data, size_t len) {
  double t0 = now_ms();
  char tmp[4200], dir[4200];
  /* One name, `<path>.tmp`, as core's: the store worker runs one write at a
   * time, and the module removes a leftover at _init. */
  if (!path || snprintf(tmp, sizeof tmp, "%s.tmp", path) >= (int)sizeof tmp) {
    r->code = LBG_IO_ERROR;
    snprintf(r->message, sizeof r->message, "the records' path is too long");
    return;
  }
  unlink(tmp);
  int fd = open(tmp, O_WRONLY | O_CREAT | O_EXCL | O_CLOEXEC, 0600);
  if (fd < 0) {
    io_failed(r, errno, "cannot create", tmp);
    return;
  }
  size_t off = 0;
  while (off < len) {
    ssize_t k = write(fd, data + off, len - off);
    if (k < 0 && errno == EINTR) continue;
    if (k <= 0) {
      int e = k < 0 ? errno : EIO;
      close(fd);
      unlink(tmp);
      io_failed(r, e, "cannot write", tmp);
      return;
    }
    off += (size_t)k;
  }
  int e = 0;
  if (flush_fd(fd) != 0) e = errno;
  if (close(fd) != 0 && !e) e = errno;
  if (e) {
    unlink(tmp);
    io_failed(r, e, "cannot finish", tmp);
    return;
  }
  if (rename(tmp, path) != 0) {
    e = errno;
    unlink(tmp);
    io_failed(r, e, "cannot move into place", tmp);
    return;
  }
  const char *slash = strrchr(path, '/');
  if (!slash) {
    snprintf(dir, sizeof dir, ".");
  } else if (slash == path) {
    snprintf(dir, sizeof dir, "/");
  } else {
    snprintf(dir, sizeof dir, "%.*s", (int)(slash - path), path);
  }
  int dfd = open(dir, O_RDONLY | O_CLOEXEC);
  if (dfd < 0) {
    io_failed(r, errno, "cannot open", dir);
    return;
  }
  if (flush_fd(dfd) != 0) e = errno;
  close(dfd);
  if (e) {
    io_failed(r, e, "cannot sync", dir);
    return;
  }
  r->code = Ok;
  r->call_ms = now_ms() - t0;
}

static void run_job(Job *j, struct LogosBlockchainNode *n) {
  LbgResult *r = &j->res;
  memset(r, 0, sizeof *r);
  r->kind = j->kind;
  int needs_node = j->kind != LBG_START && j->kind != LBG_PEER_ID && j->kind != LBG_GENCONFIG &&
                   j->kind != LBG_PARTICIPATE && j->kind != LBG_DEPLOYMENT_INFO &&
                   j->kind != LBG_WRITE_DURABLE;
  if (needs_node && !n) {
    r->code = LBG_NO_NODE;
    snprintf(r->message, sizeof r->message, "the node is not running");
    return;
  }
#ifdef LCN_TEST_HOOKS
  if (j->cls == LBG_LONG) {
    pthread_mutex_lock(&mu);
    uint32_t slow = test_long_slow_ms;
    pthread_mutex_unlock(&mu);
    if (slow) usleep((useconds_t)slow * 1000);
  }
#endif
  switch (j->kind) {
  case LBG_WRITE_DURABLE:
    write_durable(r, j->text, j->data, j->data_len);
    break;
  case LBG_START: {
    /* The stock start, as it is (the owner's (b) of 2026-11-22): it starts
     * every service, SystemSig (the process's SIGINT) and the HTTP API among
     * them, and reads the library's environment names (I133). */
    FfiInitializedLogosBlockchainNodeResult s = start_lb_node(j->text, j->text2);
    take_status(r, s.error);
    if (r->code == Ok) {
      /* Kept even when the job is abandoned: destroy shuts it down. */
      pthread_mutex_lock(&mu);
      node = s.value;
      pthread_mutex_unlock(&mu);
    }
    break;
  }
  case LBG_CRYPTARCHIA:
    cryptarchia(r, n);
    break;
  case LBG_NETWORK: {
#ifdef LCN_TEST_HOOKS
    pthread_mutex_lock(&mu);
    uint32_t slow = test_network_slow_ms;
    pthread_mutex_unlock(&mu);
    if (slow) usleep((useconds_t)slow * 1000);
#endif
    FfiNetworkInfoResult s = get_network_info(n);
    take_status(r, s.error);
    if (r->code == Ok) {
      r->peers = (uint64_t)s.value.n_peers;
      r->discovered_peers = (uint64_t)s.value.n_discovered_peers;
      r->connections = s.value.n_connections;
      r->pending_connections = s.value.n_pending_connections;
    }
    break;
  }
  case LBG_NODE_INFO: {
    FfiGetChainIdResult s = get_chain_id(n);
    take_status(r, s.error);
    if (r->code == Ok) take_text(r, r->text, sizeof r->text, s.value);
    /* get_chain_id reads a stored value and never asks the node. */
    if (r->code == Ok) cryptarchia(r, n);
    break;
  }
  case LBG_DEPLOYMENT_INFO: {
    /* The stock entry (I127 dropped, the owner's rule of 2026-11-22): text is
     * the user config, which it loads with the keystore; text2 the deployment
     * or NULL. The module keeps the answer for a short time (deploymentTtl). */
    FfiDeploymentInfoResult s = get_deployment_info(j->text, j->text2);
    take_status(r, s.error);
    if (r->code == Ok && s.value) {
      const DeploymentInfo *d = s.value;
      char *const names[8] = {
          d->chain_id,
          d->node_version,
          d->protocol_names.blend,
          d->protocol_names.cryptarchia,
          d->protocol_names.kademlia,
          d->protocol_names.identify,
          d->protocol_names.chain_sync,
          d->protocol_names.mempool,
      };
      r->value = d->genesis_time;
      for (int i = 0; i < 8; i++)
        if (!names[i]) {
          r->code = LBG_TRUNCATED;
          snprintf(r->message, sizeof r->message, "the library answered no text");
        }
      if (r->code == Ok) take_strs(r, names, 8);
      drop_status(free_deployment_info(s.value));
    }
    break;
  }
  case LBG_PEER_ID: {
    FfiGetPeerIdResult s = get_peer_id(j->text);
    take_status(r, s.error);
    if (r->code == Ok) take_text(r, r->text, LBG_PEER_ID_LEN + 1, s.value);
    break;
  }
  case LBG_SUBSCRIBE:
#ifdef LCN_TEST_HOOKS
    if (test_rearm(LBG_STREAM_BLOCKS)) {
      r->code = 0;
      break;
    }
#endif
    take_status(r, subscribe_to_processed_blocks(n, on_block));
    break;
  case LBG_SUBSCRIBE_LIB:
#ifdef LCN_TEST_HOOKS
    if (test_rearm(LBG_STREAM_LIB)) {
      r->code = 0;
      break;
    }
#endif
    take_status(r, subscribe_to_lib_blocks(n, on_lib));
    break;
  case LBG_POW_START_MINING:
    take_status(r, pow_start_mining(n));
    break;
  case LBG_PARTICIPATE:
    /* It prints one "Written:" line to the process's standard output. */
    take_status(r, participate(j->text, j->text2, NULL, NULL));
    break;
  case LBG_GENCONFIG: {
    struct GenerateConfigArgs a;
    memset(&a, 0, sizeof a);
    a.output = j->text;
    a.kms_file = j->text2;
    /* The stock entry reads the environment through clap and exits the
     * process on a value it cannot parse (ISSUES.md 206). The module wraps it
     * as it is (the owner's rule of 2026-11-22): `_init` refuses an
     * environment that holds any of the library's names (I133). */
    take_status(r, generate_user_config(a));
    break;
  }
  default:
    if (j->kind >= LBG_FORK_DIGEST && j->kind <= LBG_BLEND_STATUS) {
      run_read(j, n);
    } else if (is_spend(j->kind)) {
      run_spend(j, n);
    } else {
      r->code = LBG_UNSUPPORTED;
      snprintf(r->message, sizeof r->message, "unknown job kind %d", j->kind);
    }
  }
}

static void release_job(Job *j) {
  lbg_release(&j->res);
  free(j->text);
  free(j->text2);
  free(j->list);
  free(j->list2);
  free(j->blob);
  free(j->data);
  memset(j, 0, sizeof *j);
  counters.jobs_freed++;
}

static Job *find_job(uint64_t id) {
  if (!jobs || id == 0) return NULL;
  for (int i = 0; i < LBG_MAX_JOBS; i++)
    if (jobs[i].state != J_FREE && jobs[i].id == id) return &jobs[i];
  return NULL;
}

/* The worker's class: the short ones first, then the watchdog's, the long,
 * the store. */
static int class_of_worker(int i) {
  return i < LBG_SHORT_WORKERS        ? LBG_SHORT
         : i == LBG_SHORT_WORKERS     ? LBG_WATCH
         : i == LBG_SHORT_WORKERS + 1 ? LBG_LONG
                                      : LBG_STORE;
}

static void *worker(void *arg) {
  int cls = (int)(intptr_t)arg;
  pthread_mutex_lock(&mu);
  for (;;) {
    Job *j = NULL;
    while (!closed) {
      /* The class's oldest queued job: ids grow with submission. */
      for (int i = 0; i < LBG_MAX_JOBS; i++)
        if (jobs[i].state == J_QUEUED && jobs[i].cls == cls && (!j || jobs[i].id < j->id))
          j = &jobs[i];
      if (j) break;
      pthread_cond_wait(&work_cv, &mu);
    }
    if (!j) break; /* closed */
    j->state = J_RUNNING;
    running++;
    struct LogosBlockchainNode *n = node;
    pthread_mutex_unlock(&mu);
    run_job(j, n);
    pthread_mutex_lock(&mu);
    running--;
    uint64_t id = j->id;
    int post = 0;
    if (j->state == J_ABANDONED) {
      /* Its caller is gone: the result is plain C memory by now. */
      release_job(j);
      counters.abandoned_freed++;
    } else {
      j->state = J_DONE;
      post = 1;
    }
    pthread_cond_broadcast(&idle_cv);
    if (post) {
      void *p = poster;
      lbg_post_fn fn = post_done;
#ifdef LCN_TEST_HOOKS
      test_last_job_id = id;
#endif
      pthread_mutex_unlock(&mu);
      lcn_kit_post(p, fn, (void *)(uintptr_t)id);
      pthread_mutex_lock(&mu);
    }
  }
  pthread_mutex_unlock(&mu);
  return NULL;
}

/* A subscription's callback, on one of the node's threads. */
static void on_stream(int stream, const char *data) {
  pthread_mutex_lock(&mu);
  if (closed || !copies) {
    counters.callbacks_after_close++;
    pthread_mutex_unlock(&mu);
    return;
  }
  if (ncopies >= LBG_MAX_COPIES && data) {
    counters.copies_overflowed++;
    pthread_mutex_unlock(&mu);
    return;
  }
#ifdef LCN_TEST_HOOKS
  if (data && test_ended[stream]) {
    pthread_mutex_unlock(&mu);
    return;
  }
  if (data) {
    test_seen[stream]++;
    if (test_end_at[stream] && test_seen[stream] == test_end_at[stream]) {
      test_ended[stream] = 1;
      data = NULL;
    } else if (test_corrupt_at[stream] && test_seen[stream] == test_corrupt_at[stream]) {
      data = "{\"block\":";
    }
  }
#endif
  char *copy = NULL;
  if (data) {
    copy = strdup(data);
    if (!copy) {
      counters.copies_overflowed++;
      pthread_mutex_unlock(&mu);
      return;
    }
  }
  if (ncopies >= LBG_MAX_COPIES) {
    /* The end of the stream is always kept: one slot past the bound. */
    Copy *grown = realloc(copies, (ncopies + 1) * sizeof *copies);
    if (!grown) {
      pthread_mutex_unlock(&mu);
      return;
    }
    copies = grown;
  }
  uint64_t id = next_id++;
  copies[ncopies].id = id;
  copies[ncopies].json = copy;
  copies[ncopies].end = data == NULL;
  copies[ncopies].stream = stream;
  ncopies++;
  counters.copies_made++;
#ifdef LCN_TEST_HOOKS
  test_last_copy_id = id;
  const char *capture_dir = NULL;
  if (stream == LBG_STREAM_BLOCKS && data && !test_block_captured && test_state_dir) {
    test_block_captured = 1;
    capture_dir = test_state_dir; /* freed only by the next lbg_setup */
  }
#endif
  void *p = poster;
  lbg_post_fn fn = post_event;
  pthread_mutex_unlock(&mu);
#ifdef LCN_TEST_HOOKS
  if (capture_dir) capture_block(capture_dir, data);
  if (data) capture_text(stream == LBG_STREAM_LIB ? "lib_event" : "processed_block", data);
#endif
  lcn_kit_post(p, fn, (void *)(uintptr_t)id);
}

static void on_block(const char *data) { on_stream(LBG_STREAM_BLOCKS, data); }
static void on_lib(const char *data) { on_stream(LBG_STREAM_LIB, data); }

int lbg_setup(void *p, lbg_post_fn on_done, lbg_post_fn on_event, const char *state_dir) {
  pthread_mutex_lock(&mu);
  if (!closed || jobs) {
    pthread_mutex_unlock(&mu);
    return -1;
  }
  jobs = calloc(LBG_MAX_JOBS, sizeof *jobs);
  copies = calloc(LBG_MAX_COPIES, sizeof *copies);
  if (!jobs || !copies) {
    free(jobs);
    free(copies);
    jobs = NULL;
    copies = NULL;
    pthread_mutex_unlock(&mu);
    return -1;
  }
  ncopies = 0;
  running = 0;
  node = NULL;
  poster = p;
  post_done = on_done;
  post_event = on_event;
  memset(&counters, 0, sizeof counters);
#ifdef LCN_TEST_HOOKS
  test_network_slow_ms = 0;
  test_long_slow_ms = 0;
  test_withdraw_set = 0;
  free(test_state_dir);
  test_state_dir = state_dir ? strdup(state_dir) : NULL;
  test_block_captured = 0;
  test_last_job_id = test_last_copy_id = 0;
  free(test_capture_dir);
  test_capture_dir = NULL;
  test_capture_seq = 0;
  for (int k = 0; k < 2; k++) {
    test_end_at[k] = test_corrupt_at[k] = test_seen[k] = 0;
    test_ended[k] = 0;
  }
#else
  (void)state_dir;
#endif
  closed = 0;
  pthread_mutex_unlock(&mu);
  nworkers = 0;
  for (int i = 0; i < LBG_WORKERS; i++) {
    if (pthread_create(&workers[i], NULL, worker, (void *)(intptr_t)class_of_worker(i)) != 0) {
      LbgDestroyReport ignored;
      lbg_destroy(&ignored);
      return -1;
    }
    nworkers++;
  }
  return 0;
}

uint64_t lbg_submit(int kind, const char *text, const char *text2) {
  LbgArgs a;
  memset(&a, 0, sizeof a);
  a.text = text;
  a.text2 = text2;
  return lbg_submit_with(kind, LBG_SHORT, &a);
}

static uint8_t *copy_bytes(const uint8_t *src, size_t n, int *failed) {
  if (n == 0) return NULL;
  uint8_t *c = src ? malloc(n) : NULL;
  if (!c) {
    *failed = 1;
    return NULL;
  }
  memcpy(c, src, n);
  return c;
}

static int long_queued(void) {
  int queued = 0;
  for (int i = 0; i < LBG_MAX_JOBS; i++)
    if (jobs[i].state == J_QUEUED && jobs[i].cls == LBG_LONG) queued++;
  return queued;
}

int lbg_long_room(void) {
  int room = 0;
  pthread_mutex_lock(&mu);
  if (!closed && jobs) {
    int free_jobs = 0;
    for (int i = 0; i < LBG_MAX_JOBS; i++)
      if (jobs[i].state == J_FREE) free_jobs++;
    room = LBG_LONG_QUEUE - long_queued();
    if (room > free_jobs) room = free_jobs;
    if (room < 0) room = 0;
  }
  pthread_mutex_unlock(&mu);
  return room;
}

uint64_t lbg_submit_with(int kind, int cls, const LbgArgs *args) {
  uint64_t id = 0;
  const char *text = args->text, *text2 = args->text2;
  if (cls != LBG_SHORT && cls != LBG_WATCH && cls != LBG_LONG && cls != LBG_STORE) return 0;
  if (is_spend(kind)) cls = LBG_LONG;
  if (kind == LBG_WRITE_DURABLE) cls = LBG_STORE;
  else if (cls == LBG_STORE) return 0;
  if (args->nlist > LBG_MAX_LIST || args->nlist2 > LBG_MAX_LIST || args->blob_len > LBG_MAX_BLOB ||
      args->data_len > LBG_MAX_DATA)
    return 0;
  pthread_mutex_lock(&mu);
  int full = 0;
  if (!closed && jobs && cls == LBG_LONG) {
    if (long_queued() >= LBG_LONG_QUEUE) {
      full = 1;
      counters.long_refused++;
    }
  }
  if (!closed && jobs && !full) {
    for (int i = 0; i < LBG_MAX_JOBS; i++) {
      if (jobs[i].state != J_FREE) continue;
      Job *j = &jobs[i];
      memset(j, 0, sizeof *j);
      j->text = text ? strdup(text) : NULL;
      j->text2 = text2 ? strdup(text2) : NULL;
      int failed = (text && !j->text) || (text2 && !j->text2);
      j->list = copy_bytes(args->list, 32 * args->nlist, &failed);
      j->list2 = copy_bytes(args->list2, 32 * args->nlist2, &failed);
      j->blob = copy_bytes(args->blob, args->blob_len, &failed);
      j->data = copy_bytes(args->data, args->data_len, &failed);
      if (failed) {
        free(j->text);
        free(j->text2);
        free(j->list);
        free(j->list2);
        free(j->blob);
        free(j->data);
        memset(j, 0, sizeof *j);
        break;
      }
      j->nlist = args->nlist;
      j->nlist2 = args->nlist2;
      j->blob_len = args->blob_len;
      j->data_len = args->data_len;
      j->has_c = args->has_c;
      memcpy(j->c, args->c, 32);
      j->id = id = next_id++;
      j->kind = kind;
      j->cls = cls;
      j->has_a = args->has_a;
      j->has_b = args->has_b;
      memcpy(j->a, args->a, 32);
      memcpy(j->b, args->b, 32);
      j->n1 = args->n1;
      j->n2 = args->n2;
      j->max_big = args->max_big;
      j->state = J_QUEUED;
      counters.jobs_made++;
      /* Every worker waits on the one condition: each finds its class's job. */
      pthread_cond_broadcast(&work_cv);
      break;
    }
  }
  pthread_mutex_unlock(&mu);
  return id;
}

int lbg_take(uint64_t id, LbgResult *out) {
  int rc = 0;
  pthread_mutex_lock(&mu);
  if (closed) {
    counters.takes_after_close++;
    rc = -1;
  } else {
    Job *j = find_job(id);
    if (j && j->state == J_DONE) {
      *out = j->res;
      /* The copies' memory is the caller's now. */
      j->res.big = NULL;
      j->res.items = NULL;
      j->res.strs = NULL;
      release_job(j);
      rc = 1;
    }
  }
  pthread_mutex_unlock(&mu);
  return rc;
}

void lbg_cancel(uint64_t id) {
  pthread_mutex_lock(&mu);
  Job *j = find_job(id);
  if (j) {
    if (j->state == J_RUNNING) {
      j->state = J_ABANDONED;
    } else if (j->state == J_QUEUED) {
      release_job(j);
      counters.queued_cancelled++;
    } else if (j->state == J_DONE) {
      release_job(j);
    }
  }
  pthread_mutex_unlock(&mu);
}

int lbg_cancel_queued(uint64_t id) {
  int removed = 0;
  pthread_mutex_lock(&mu);
  Job *j = find_job(id);
  if (j && j->state == J_QUEUED) {
    release_job(j);
    counters.queued_cancelled++;
    removed = 1;
  }
  pthread_mutex_unlock(&mu);
  return removed;
}

int lbg_take_event(uint64_t id, char **json, int *end) {
  int stream;
  return lbg_take_event_from(id, json, end, &stream);
}

int lbg_take_event_from(uint64_t id, char **json, int *end, int *stream) {
  int rc = 0;
  *json = NULL;
  *end = 0;
  *stream = 0;
  pthread_mutex_lock(&mu);
  if (closed) {
    counters.takes_after_close++;
    rc = -1;
  } else {
    for (size_t i = 0; i < ncopies; i++) {
      if (copies[i].id != id) continue;
      *json = copies[i].json;
      *end = copies[i].end;
      *stream = copies[i].stream;
      copies[i] = copies[ncopies - 1];
      ncopies--;
      counters.copies_freed++; /* handed over; lbg_free_event frees the text */
      rc = 1;
      break;
    }
  }
  pthread_mutex_unlock(&mu);
  return rc;
}

void lbg_free_event(char *json) { free(json); }

#ifdef LCN_TEST_HOOKS
void lbg_test_configure(uint32_t network_slow_ms) {
  pthread_mutex_lock(&mu);
  test_network_slow_ms = network_slow_ms;
  pthread_mutex_unlock(&mu);
}

void lbg_test_long_slow(uint32_t long_slow_ms) {
  pthread_mutex_lock(&mu);
  test_long_slow_ms = long_slow_ms;
  pthread_mutex_unlock(&mu);
}

void lbg_test_withdraw_stub(const uint8_t *tx_hash, uint32_t unlocks_at_epoch) {
  pthread_mutex_lock(&mu);
  test_withdraw_set = 1;
  memcpy(test_withdraw_hash, tx_hash, 32);
  test_withdraw_epoch = unlocks_at_epoch;
  pthread_mutex_unlock(&mu);
}

void lbg_test_stream_faults(int stream, uint64_t end_at, uint64_t corrupt_at) {
  if (stream < 0 || stream > 1) return;
  pthread_mutex_lock(&mu);
  test_end_at[stream] = end_at;
  test_corrupt_at[stream] = corrupt_at;
  pthread_mutex_unlock(&mu);
}

void lbg_test_capture(const char *dir) {
  pthread_mutex_lock(&mu);
  free(test_capture_dir);
  test_capture_dir = dir ? strdup(dir) : NULL;
  pthread_mutex_unlock(&mu);
}

typedef struct {
  char *dir;
  uint64_t job, copy;
} LateProbe;

/* After destroy has returned: a lbg_done and a lbg_event that ran late, as the
 * module thread's posted functions would, stop at the closed mark. The result
 * goes to <state_dir>/lcn-test-hooks.late for the test. */
static void *late_probe(void *arg) {
  LateProbe *p = arg;
  usleep(200 * 1000);
  LbgResult r;
  char *json;
  int end;
  int a = lbg_take(p->job, &r);
  int b = lbg_take_event(p->copy, &json, &end);
  if (p->dir) {
    /* Written under a temporary name and renamed: the test polls for the
     * file, so it must never see it before the line is in it. */
    char path[4200], tmp[4208];
    snprintf(path, sizeof path, "%s/lcn-test-hooks.late", p->dir);
    snprintf(tmp, sizeof tmp, "%s.tmp", path);
    FILE *f = fopen(tmp, "w");
    if (f) {
      fprintf(f, "take=%d take_event=%d\n", a, b);
      if (fclose(f) == 0) rename(tmp, path);
    }
  }
  free(p->dir);
  free(p);
  return NULL;
}

static void write_report(const LbgDestroyReport *r) {
  if (!test_state_dir) return;
  char path[4200];
  snprintf(path, sizeof path, "%s/lcn-test-hooks.report", test_state_dir);
  FILE *f = fopen(path, "w");
  if (!f) return;
  const LbgCounters *c = &r->counters;
  fprintf(f,
          "abandoned=%d wait_ms=%.1f shutdown_ms=%.1f join_ms=%.1f total_ms=%.1f "
          "shutdown_code=%d jobs_made=%llu jobs_freed=%llu abandoned_freed=%llu "
          "queued_cancelled=%llu done_freed_at_destroy=%llu queued_dropped=%llu "
          "copies_made=%llu copies_freed=%llu copies_freed_at_destroy=%llu "
          "copies_overflowed=%llu callbacks_after_close=%llu takes_after_close=%llu "
          "long_refused=%llu\n",
          r->abandoned, r->wait_ms, r->shutdown_ms, r->join_ms, r->total_ms, r->shutdown_code,
          (unsigned long long)c->jobs_made, (unsigned long long)c->jobs_freed,
          (unsigned long long)c->abandoned_freed, (unsigned long long)c->queued_cancelled,
          (unsigned long long)c->done_freed_at_destroy, (unsigned long long)c->queued_dropped,
          (unsigned long long)c->copies_made, (unsigned long long)c->copies_freed,
          (unsigned long long)c->copies_freed_at_destroy,
          (unsigned long long)c->copies_overflowed,
          (unsigned long long)c->callbacks_after_close,
          (unsigned long long)c->takes_after_close, (unsigned long long)c->long_refused);
  fclose(f);
}
#endif

void lbg_destroy(LbgDestroyReport *report) {
  memset(report, 0, sizeof *report);
  double t0 = now_ms();
  /* 2-3: the mark, under the mutex; the queue closed, running jobs abandoned. */
  pthread_mutex_lock(&mu);
  closed = 1;
  if (jobs) {
    for (int i = 0; i < LBG_MAX_JOBS; i++) {
      if (jobs[i].state == J_QUEUED) {
        release_job(&jobs[i]);
        counters.queued_dropped++;
      } else if (jobs[i].state == J_RUNNING || jobs[i].state == J_ABANDONED) {
        /* Still inside the library, cancelled or not: destroy waits for it. */
        jobs[i].state = J_ABANDONED;
        report->abandoned++;
      }
    }
  }
  pthread_cond_broadcast(&work_cv);
  /* 4: wait for the running jobs, on the condition, without the event loop. */
  while (running > 0) pthread_cond_wait(&idle_cv, &mu);
  struct LogosBlockchainNode *n = node;
  node = NULL;
  pthread_mutex_unlock(&mu);
  double t1 = now_ms();
  /* 5: the library's shutdown, on this thread, which is not a tokio thread. */
  if (n) {
    struct OperationStatus st = shutdown_node(n);
    report->shutdown_code = (int32_t)st.code;
    if (st.code != Ok) {
      cut(report->shutdown_message, sizeof report->shutdown_message, st.message);
      free_operation_status(st);
    }
  }
  double t2 = now_ms();
  /* 6: join the workers; free what the tables still hold: done jobs and event
   * copies whose posted functions the kit dropped. */
  for (int i = 0; i < nworkers; i++) pthread_join(workers[i], NULL);
  nworkers = 0;
  pthread_mutex_lock(&mu);
  if (jobs) {
    for (int i = 0; i < LBG_MAX_JOBS; i++) {
      if (jobs[i].state == J_DONE) {
        release_job(&jobs[i]);
        counters.done_freed_at_destroy++;
      }
    }
    free(jobs);
    jobs = NULL;
  }
  if (copies) {
    for (size_t i = 0; i < ncopies; i++) {
      free(copies[i].json);
      counters.copies_freed++;
      counters.copies_freed_at_destroy++;
    }
    free(copies);
    copies = NULL;
    ncopies = 0;
  }
  report->counters = counters;
  pthread_mutex_unlock(&mu);
  double t3 = now_ms();
  report->wait_ms = t1 - t0;
  report->shutdown_ms = t2 - t1;
  report->join_ms = t3 - t2;
  report->total_ms = t3 - t0;
#ifdef LCN_TEST_HOOKS
  write_report(report);
  LateProbe *probe = calloc(1, sizeof *probe);
  if (probe) {
    pthread_mutex_lock(&mu);
    probe->dir = test_state_dir ? strdup(test_state_dir) : NULL;
    probe->job = test_last_job_id;
    probe->copy = test_last_copy_id;
    pthread_mutex_unlock(&mu);
    pthread_t t;
    if (pthread_create(&t, NULL, late_probe, probe) == 0) {
      pthread_detach(t);
    } else {
      free(probe->dir);
      free(probe);
    }
  }
#endif
}
