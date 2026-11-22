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
#include <pthread.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <time.h>
#include <unistd.h>

#include "logos_blockchain.h"

void lcn_kit_post(void *poster, void (*fn)(void *), void *payload);

#ifdef LCN_TEST_HOOKS
/* The library's test-only entry (cargo feature lcn-test-hooks) and its marker,
 * referenced so the archive member that holds them is linked in. */
struct OperationStatus lb_test_stop_services(const struct LogosBlockchainNode *node);
extern const unsigned char lcn_test_hooks_blockchain_c[];
#endif

enum { J_FREE = 0, J_QUEUED, J_RUNNING, J_DONE, J_ABANDONED };
#define LBG_WORKERS 4      /* [IMPL] §3.5 */
#define LBG_MAX_JOBS 256   /* [IMPL] a full table answers 0 at submit */
#define LBG_MAX_COPIES 4096 /* [IMPL] events beyond it are counted and dropped */

typedef struct {
  uint64_t id;
  int state;
  int kind;
  char *text, *text2;
  uint16_t threads;
  LbgResult res;
} Job;

typedef struct {
  uint64_t id;
  char *json; /* NULL with end set: the stream ended */
  int end;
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
static char *test_state_dir;
static uint64_t test_last_job_id, test_last_copy_id;
static int test_block_captured;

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

/* One job's library call, on a worker, with no lock held. */
static void run_job(Job *j, struct LogosBlockchainNode *n) {
  LbgResult *r = &j->res;
  memset(r, 0, sizeof *r);
  int needs_node = j->kind != LBG_START && j->kind != LBG_PEER_ID && j->kind != LBG_GENCONFIG;
  if (needs_node && !n) {
    r->code = LBG_NO_NODE;
    snprintf(r->message, sizeof r->message, "the node is not running");
    return;
  }
  switch (j->kind) {
  case LBG_START: {
    EmbeddedStartOptions o = {.runtime_threads = j->threads};
    FfiInitializedLogosBlockchainNodeResult s = start_lb_node_embedded(j->text, j->text2, o);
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
  case LBG_PEER_ID: {
    FfiGetPeerIdResult s = get_peer_id(j->text);
    take_status(r, s.error);
    if (r->code == Ok) take_text(r, r->text, LBG_PEER_ID_LEN + 1, s.value);
    break;
  }
  case LBG_SUBSCRIBE:
    take_status(r, subscribe_to_processed_blocks(n, on_block));
    break;
  case LBG_GENCONFIG: {
    struct GenerateConfigArgs a;
    memset(&a, 0, sizeof a);
    a.output = j->text;
    a.kms_file = j->text2;
    take_status(r, generate_user_config(a));
    break;
  }
  case LBG_STOP_SERVICES:
#ifdef LCN_TEST_HOOKS
    take_status(r, lb_test_stop_services(n));
#else
    r->code = LBG_UNSUPPORTED;
    snprintf(r->message, sizeof r->message, "not a test-hook build");
#endif
    break;
  default:
    r->code = LBG_UNSUPPORTED;
    snprintf(r->message, sizeof r->message, "unknown job kind %d", j->kind);
  }
}

static void release_job(Job *j) {
  free(j->text);
  free(j->text2);
  memset(j, 0, sizeof *j);
  counters.jobs_freed++;
}

static Job *find_job(uint64_t id) {
  if (!jobs || id == 0) return NULL;
  for (int i = 0; i < LBG_MAX_JOBS; i++)
    if (jobs[i].state != J_FREE && jobs[i].id == id) return &jobs[i];
  return NULL;
}

static void *worker(void *arg) {
  (void)arg;
  pthread_mutex_lock(&mu);
  for (;;) {
    Job *j = NULL;
    while (!closed) {
      for (int i = 0; i < LBG_MAX_JOBS; i++)
        if (jobs[i].state == J_QUEUED) {
          j = &jobs[i];
          break;
        }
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

/* The subscription's callback, on one of the node's threads. */
static void on_block(const char *data) {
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
  ncopies++;
  counters.copies_made++;
#ifdef LCN_TEST_HOOKS
  test_last_copy_id = id;
  const char *capture_dir = NULL;
  if (data && !test_block_captured && test_state_dir) {
    test_block_captured = 1;
    capture_dir = test_state_dir; /* freed only by the next lbg_setup */
  }
#endif
  void *p = poster;
  lbg_post_fn fn = post_event;
  pthread_mutex_unlock(&mu);
#ifdef LCN_TEST_HOOKS
  if (capture_dir) capture_block(capture_dir, data);
#endif
  lcn_kit_post(p, fn, (void *)(uintptr_t)id);
}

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
  free(test_state_dir);
  test_state_dir = state_dir ? strdup(state_dir) : NULL;
  test_block_captured = 0;
  test_last_job_id = test_last_copy_id = 0;
  (void)*(volatile const unsigned char *)lcn_test_hooks_blockchain_c;
#else
  (void)state_dir;
#endif
  closed = 0;
  pthread_mutex_unlock(&mu);
  nworkers = 0;
  for (int i = 0; i < LBG_WORKERS; i++) {
    if (pthread_create(&workers[i], NULL, worker, NULL) != 0) {
      LbgDestroyReport ignored;
      lbg_destroy(&ignored);
      return -1;
    }
    nworkers++;
  }
  return 0;
}

uint64_t lbg_submit(int kind, const char *text, const char *text2, uint16_t threads) {
  uint64_t id = 0;
  pthread_mutex_lock(&mu);
  if (!closed && jobs) {
    for (int i = 0; i < LBG_MAX_JOBS; i++) {
      if (jobs[i].state != J_FREE) continue;
      Job *j = &jobs[i];
      memset(j, 0, sizeof *j);
      j->text = text ? strdup(text) : NULL;
      j->text2 = text2 ? strdup(text2) : NULL;
      if ((text && !j->text) || (text2 && !j->text2)) {
        free(j->text);
        free(j->text2);
        memset(j, 0, sizeof *j);
        break;
      }
      j->id = id = next_id++;
      j->kind = kind;
      j->threads = threads;
      j->state = J_QUEUED;
      counters.jobs_made++;
      pthread_cond_signal(&work_cv);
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

int lbg_take_event(uint64_t id, char **json, int *end) {
  int rc = 0;
  *json = NULL;
  *end = 0;
  pthread_mutex_lock(&mu);
  if (closed) {
    counters.takes_after_close++;
    rc = -1;
  } else {
    for (size_t i = 0; i < ncopies; i++) {
      if (copies[i].id != id) continue;
      *json = copies[i].json;
      *end = copies[i].end;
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
    char path[4200];
    snprintf(path, sizeof path, "%s/lcn-test-hooks.late", p->dir);
    FILE *f = fopen(path, "w");
    if (f) {
      fprintf(f, "take=%d take_event=%d\n", a, b);
      fclose(f);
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
          "copies_overflowed=%llu callbacks_after_close=%llu takes_after_close=%llu\n",
          r->abandoned, r->wait_ms, r->shutdown_ms, r->join_ms, r->total_ms, r->shutdown_code,
          (unsigned long long)c->jobs_made, (unsigned long long)c->jobs_freed,
          (unsigned long long)c->abandoned_freed, (unsigned long long)c->queued_cancelled,
          (unsigned long long)c->done_freed_at_destroy, (unsigned long long)c->queued_dropped,
          (unsigned long long)c->copies_made, (unsigned long long)c->copies_freed,
          (unsigned long long)c->copies_freed_at_destroy,
          (unsigned long long)c->copies_overflowed,
          (unsigned long long)c->callbacks_after_close,
          (unsigned long long)c->takes_after_close);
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

/* SHA-256 (FIPS 180-4), for the deployment file's digest (§3.3). */
typedef struct {
  uint32_t h[8];
  uint64_t len;
  uint8_t buf[64];
  size_t used;
} Sha256;

static const uint32_t K[64] = {
    0x428a2f98, 0x71374491, 0xb5c0fbcf, 0xe9b5dba5, 0x3956c25b, 0x59f111f1, 0x923f82a4,
    0xab1c5ed5, 0xd807aa98, 0x12835b01, 0x243185be, 0x550c7dc3, 0x72be5d74, 0x80deb1fe,
    0x9bdc06a7, 0xc19bf174, 0xe49b69c1, 0xefbe4786, 0x0fc19dc6, 0x240ca1cc, 0x2de92c6f,
    0x4a7484aa, 0x5cb0a9dc, 0x76f988da, 0x983e5152, 0xa831c66d, 0xb00327c8, 0xbf597fc7,
    0xc6e00bf3, 0xd5a79147, 0x06ca6351, 0x14292967, 0x27b70a85, 0x2e1b2138, 0x4d2c6dfc,
    0x53380d13, 0x650a7354, 0x766a0abb, 0x81c2c92e, 0x92722c85, 0xa2bfe8a1, 0xa81a664b,
    0xc24b8b70, 0xc76c51a3, 0xd192e819, 0xd6990624, 0xf40e3585, 0x106aa070, 0x19a4c116,
    0x1e376c08, 0x2748774c, 0x34b0bcb5, 0x391c0cb3, 0x4ed8aa4a, 0x5b9cca4f, 0x682e6ff3,
    0x748f82ee, 0x78a5636f, 0x84c87814, 0x8cc70208, 0x90befffa, 0xa4506ceb, 0xbef9a3f7,
    0xc67178f2};

#define ROTR(x, n) (((x) >> (n)) | ((x) << (32 - (n))))

static void sha_block(Sha256 *s, const uint8_t *p) {
  uint32_t w[64];
  for (int i = 0; i < 16; i++)
    w[i] = (uint32_t)p[4 * i] << 24 | (uint32_t)p[4 * i + 1] << 16 |
           (uint32_t)p[4 * i + 2] << 8 | (uint32_t)p[4 * i + 3];
  for (int i = 16; i < 64; i++) {
    uint32_t s0 = ROTR(w[i - 15], 7) ^ ROTR(w[i - 15], 18) ^ (w[i - 15] >> 3);
    uint32_t s1 = ROTR(w[i - 2], 17) ^ ROTR(w[i - 2], 19) ^ (w[i - 2] >> 10);
    w[i] = w[i - 16] + s0 + w[i - 7] + s1;
  }
  uint32_t a = s->h[0], b = s->h[1], c = s->h[2], d = s->h[3], e = s->h[4], f = s->h[5],
           g = s->h[6], h = s->h[7];
  for (int i = 0; i < 64; i++) {
    uint32_t t1 = h + (ROTR(e, 6) ^ ROTR(e, 11) ^ ROTR(e, 25)) + ((e & f) ^ (~e & g)) + K[i] + w[i];
    uint32_t t2 = (ROTR(a, 2) ^ ROTR(a, 13) ^ ROTR(a, 22)) + ((a & b) ^ (a & c) ^ (b & c));
    h = g;
    g = f;
    f = e;
    e = d + t1;
    d = c;
    c = b;
    b = a;
    a = t1 + t2;
  }
  s->h[0] += a;
  s->h[1] += b;
  s->h[2] += c;
  s->h[3] += d;
  s->h[4] += e;
  s->h[5] += f;
  s->h[6] += g;
  s->h[7] += h;
}

static void sha_init(Sha256 *s) {
  static const uint32_t iv[8] = {0x6a09e667, 0xbb67ae85, 0x3c6ef372, 0xa54ff53a,
                                 0x510e527f, 0x9b05688c, 0x1f83d9ab, 0x5be0cd19};
  memcpy(s->h, iv, sizeof iv);
  s->len = 0;
  s->used = 0;
}

static void sha_update(Sha256 *s, const uint8_t *p, size_t n) {
  s->len += n;
  while (n > 0) {
    size_t take = 64 - s->used < n ? 64 - s->used : n;
    memcpy(s->buf + s->used, p, take);
    s->used += take;
    p += take;
    n -= take;
    if (s->used == 64) {
      sha_block(s, s->buf);
      s->used = 0;
    }
  }
}

static void sha_final(Sha256 *s, uint8_t out[32]) {
  uint64_t bits = s->len * 8;
  uint8_t pad = 0x80;
  sha_update(s, &pad, 1);
  uint8_t zero = 0;
  while (s->used != 56) sha_update(s, &zero, 1);
  uint8_t l[8];
  for (int i = 0; i < 8; i++) l[i] = (uint8_t)(bits >> (56 - 8 * i));
  sha_update(s, l, 8);
  for (int i = 0; i < 8; i++) {
    out[4 * i] = (uint8_t)(s->h[i] >> 24);
    out[4 * i + 1] = (uint8_t)(s->h[i] >> 16);
    out[4 * i + 2] = (uint8_t)(s->h[i] >> 8);
    out[4 * i + 3] = (uint8_t)s->h[i];
  }
}

void lbg_sha256(const uint8_t *data, size_t len, uint8_t digest[32]) {
  Sha256 s;
  sha_init(&s);
  sha_update(&s, data, len);
  sha_final(&s, digest);
}

int lbg_sha256_file(const char *path, uint8_t digest[32], char *error, size_t error_len) {
  FILE *f = fopen(path, "rb");
  if (!f) {
    snprintf(error, error_len, "%s", strerror(errno));
    return -1;
  }
  Sha256 s;
  sha_init(&s);
  uint8_t buf[8192];
  size_t n;
  while ((n = fread(buf, 1, sizeof buf, f)) > 0) sha_update(&s, buf, n);
  int failed = ferror(f);
  fclose(f);
  if (failed) {
    snprintf(error, error_len, "read error");
    return -1;
  }
  sha_final(&s, digest);
  return 0;
}
