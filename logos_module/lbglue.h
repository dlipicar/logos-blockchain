/* The blockchain module's C glue (logos-core-nim tier5-plans/stepN-3-plan.md
 * §3.5, §3.6; DECISIONS G420, G423): the worker pool that makes the library's
 * blocking calls, the job table, the event copies and destroy's waits.
 *
 * Nothing here touches Nim memory or calls Nim code. The module thread calls
 * these functions; workers and the library's threads reach the module thread
 * only through `lcn_kit_post`, with an id as the payload. */
#ifndef LBGLUE_H
#define LBGLUE_H

#include <stddef.h>
#include <stdint.h>

#ifdef __cplusplus
extern "C" {
#endif

typedef void (*lbg_post_fn)(void *payload);

enum {
  LBG_START = 1,       /* start_lb_node_embedded(text, text2 or NULL, threads) */
  LBG_CRYPTARCHIA = 2, /* get_cryptarchia_info */
  LBG_NETWORK = 3,     /* get_network_info */
  LBG_NODE_INFO = 4,   /* get_chain_id, then get_cryptarchia_info as the liveness check */
  LBG_PEER_ID = 5,     /* get_peer_id(text) */
  LBG_SUBSCRIBE = 6,   /* subscribe_to_processed_blocks */
  LBG_GENCONFIG = 7,   /* generate_user_config(output = text, kms_file = text2) */
  LBG_STOP_SERVICES = 8 /* test-hook builds only: lb_test_stop_services */
};

/* `code` values of the glue's own, beside the library's OperationStatusCode
 * (0 = Ok, 13 = NodeStopped). */
enum {
  LBG_NO_NODE = -2,   /* no node: not started, or already shut down */
  LBG_TRUNCATED = -3, /* the library's answer does not fit the contract */
  LBG_UNSUPPORTED = -4 /* a job kind this build does not have */
};

enum { LBG_MESSAGE_LEN = 512, LBG_CHAIN_ID_LEN = 256, LBG_PEER_ID_LEN = 128 };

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
uint64_t lbg_submit(int kind, const char *text, const char *text2, uint16_t threads);

/* On the module thread, from the posted callback: 1 with the result (the job
 * is removed), 0 when the job is gone, -1 when the glue is closed. */
int lbg_take(uint64_t id, LbgResult *out);

/* A cancelled call: a queued job is removed, a running one abandoned (its
 * worker frees its result), a done one freed. */
void lbg_cancel(uint64_t id);

/* On the module thread, from the posted callback: 1 with the event's JSON
 * (free it with lbg_free_event) or with *end set (the stream ended), 0 when the
 * copy is gone, -1 when the glue is closed. */
int lbg_take_event(uint64_t id, char **json, int *end);
void lbg_free_event(char *json);

/* destroyModule's steps 2-6 (§3.6), on the module thread, which it blocks. */
void lbg_destroy(LbgDestroyReport *report);

/* The SHA-256 of a file's contents: 0, or -1 with `error` set. */
int lbg_sha256_file(const char *path, uint8_t digest[32], char *error, size_t error_len);

/* The SHA-256 of a buffer, for the digest's own test. */
void lbg_sha256(const uint8_t *data, size_t len, uint8_t digest[32]);

#ifdef LCN_TEST_HOOKS
/* Test-hook builds only (core's no-test-hooks rule): every LBG_NETWORK job
 * first sleeps `network_slow_ms`. */
void lbg_test_configure(uint32_t network_slow_ms);
#endif

#ifdef __cplusplus
}
#endif

#endif
