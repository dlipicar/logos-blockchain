/* What the suites read about their own process (stepN-3-plan.md §6 T5, T11):
 * the threads and their names, the files still open, the sockets bound.
 * Linux reads /proc/self; macOS asks the kernel through libproc. Each list is
 * written into the caller's buffer as lines; the return value is the count,
 * or -1 when the buffer is too small or the call fails. */

#include <stdio.h>
#include <string.h>
#include <unistd.h>

#ifdef __APPLE__
#include <libproc.h>
#include <mach/mach.h>
#include <sys/proc_info.h>
#include <netinet/in.h>
#include <arpa/inet.h>

static int add(char *out, size_t cap, size_t *at, const char *line) {
  size_t n = strlen(line);
  if (*at + n + 2 > cap) return -1;
  memcpy(out + *at, line, n);
  *at += n;
  out[(*at)++] = '\n';
  out[*at] = 0;
  return 0;
}

int lbt_threads(char *out, size_t cap) {
  thread_act_array_t list;
  mach_msg_type_number_t count;
  size_t at = 0;
  out[0] = 0;
  if (task_threads(mach_task_self(), &list, &count) != KERN_SUCCESS) return -1;
  int n = 0;
  for (mach_msg_type_number_t i = 0; i < count; i++) {
    thread_identifier_info_data_t ident;
    mach_msg_type_number_t ic = THREAD_IDENTIFIER_INFO_COUNT;
    char name[MAXTHREADNAMESIZE + 1] = "";
    if (thread_info(list[i], THREAD_IDENTIFIER_INFO, (thread_info_t)&ident, &ic) ==
        KERN_SUCCESS) {
      struct proc_threadinfo pti;
      if (proc_pidinfo(getpid(), PROC_PIDTHREADINFO, ident.thread_handle, &pti,
                       sizeof pti) == (int)sizeof pti)
        snprintf(name, sizeof name, "%s", pti.pth_name);
    }
    if (add(out, cap, &at, name) != 0) n = -1;
    else if (n >= 0) n++;
    mach_port_deallocate(mach_task_self(), list[i]);
  }
  vm_deallocate(mach_task_self(), (vm_address_t)list, count * sizeof(thread_act_t));
  return n;
}

int lbt_open_files(char *out, size_t cap) {
  struct proc_fdinfo fds[4096];
  size_t at = 0;
  out[0] = 0;
  int bytes = proc_pidinfo(getpid(), PROC_PIDLISTFDS, 0, fds, sizeof fds);
  if (bytes <= 0) return -1;
  int n = 0;
  for (int i = 0; i < bytes / (int)sizeof fds[0]; i++) {
    if (fds[i].proc_fdtype != PROX_FDTYPE_VNODE) continue;
    struct vnode_fdinfowithpath vi;
    if (proc_pidfdinfo(getpid(), fds[i].proc_fd, PROC_PIDFDVNODEPATHINFO, &vi,
                       sizeof vi) != (int)sizeof vi)
      continue;
    if (add(out, cap, &at, vi.pvip.vip_path) != 0) return -1;
    n++;
  }
  return n;
}

/* "<tcp|udp> <address> <port> <listen|bound>" */
int lbt_sockets(char *out, size_t cap) {
  struct proc_fdinfo fds[4096];
  size_t at = 0;
  out[0] = 0;
  int bytes = proc_pidinfo(getpid(), PROC_PIDLISTFDS, 0, fds, sizeof fds);
  if (bytes <= 0) return -1;
  int n = 0;
  for (int i = 0; i < bytes / (int)sizeof fds[0]; i++) {
    if (fds[i].proc_fdtype != PROX_FDTYPE_SOCKET) continue;
    struct socket_fdinfo si;
    if (proc_pidfdinfo(getpid(), fds[i].proc_fd, PROC_PIDFDSOCKETINFO, &si,
                       sizeof si) != (int)sizeof si)
      continue;
    int family = si.psi.soi_family;
    if (family != AF_INET && family != AF_INET6) continue;
    const char *proto;
    int listening = 0;
    struct in_sockinfo *in;
    if (si.psi.soi_kind == SOCKINFO_TCP) {
      proto = "tcp";
      in = &si.psi.soi_proto.pri_tcp.tcpsi_ini;
      listening = si.psi.soi_proto.pri_tcp.tcpsi_state == TSI_S_LISTEN;
      if (!listening) continue; /* connections are not listeners */
    } else if (si.psi.soi_kind == SOCKINFO_IN) {
      proto = "udp";
      in = &si.psi.soi_proto.pri_in;
    } else {
      continue;
    }
    char addr[INET6_ADDRSTRLEN] = "?";
    if (family == AF_INET)
      inet_ntop(AF_INET, &in->insi_laddr.ina_46.i46a_addr4, addr, sizeof addr);
    else
      inet_ntop(AF_INET6, &in->insi_laddr.ina_6, addr, sizeof addr);
    char line[128];
    snprintf(line, sizeof line, "%s %s %d %s", proto, addr, ntohs((uint16_t)in->insi_lport),
             listening ? "listen" : "bound");
    if (add(out, cap, &at, line) != 0) return -1;
    n++;
  }
  return n;
}

#else /* Linux */
#include <arpa/inet.h>
#include <dirent.h>
#include <netinet/in.h>
#include <stdint.h>
#include <stdlib.h>
#include <sys/stat.h>

static int add(char *out, size_t cap, size_t *at, const char *line) {
  size_t n = strlen(line);
  if (*at + n + 2 > cap) return -1;
  memcpy(out + *at, line, n);
  *at += n;
  out[(*at)++] = '\n';
  out[*at] = 0;
  return 0;
}

int lbt_threads(char *out, size_t cap) {
  size_t at = 0;
  out[0] = 0;
  DIR *d = opendir("/proc/self/task");
  if (!d) return -1;
  int n = 0;
  struct dirent *e;
  while ((e = readdir(d))) {
    if (e->d_name[0] == '.') continue;
    char path[300], name[64] = "";
    snprintf(path, sizeof path, "/proc/self/task/%s/comm", e->d_name);
    FILE *f = fopen(path, "r");
    if (f) {
      if (fgets(name, sizeof name, f)) name[strcspn(name, "\n")] = 0;
      fclose(f);
    }
    if (add(out, cap, &at, name) != 0) { n = -1; break; }
    n++;
  }
  closedir(d);
  return n;
}

int lbt_open_files(char *out, size_t cap) {
  size_t at = 0;
  out[0] = 0;
  DIR *d = opendir("/proc/self/fd");
  if (!d) return -1;
  int n = 0;
  struct dirent *e;
  while ((e = readdir(d))) {
    if (e->d_name[0] == '.') continue;
    char path[300], target[4097];
    snprintf(path, sizeof path, "/proc/self/fd/%s", e->d_name);
    ssize_t len = readlink(path, target, sizeof target - 1);
    if (len <= 0) continue;
    target[len] = 0;
    if (target[0] != '/') continue; /* sockets, pipes, anon inodes */
    if (add(out, cap, &at, target) != 0) { n = -1; break; }
    n++;
  }
  closedir(d);
  return n;
}

/* The socket inodes this process holds, to pick its own rows out of the
 * namespace-wide /proc/net tables. */
static int own_inode(unsigned long inode) {
  DIR *d = opendir("/proc/self/fd");
  if (!d) return 0;
  struct dirent *e;
  char want[64];
  snprintf(want, sizeof want, "socket:[%lu]", inode);
  int found = 0;
  while (!found && (e = readdir(d))) {
    char path[300], target[128];
    snprintf(path, sizeof path, "/proc/self/fd/%s", e->d_name);
    ssize_t len = readlink(path, target, sizeof target - 1);
    if (len <= 0) continue;
    target[len] = 0;
    found = strcmp(target, want) == 0;
  }
  closedir(d);
  return found;
}

static int table(const char *file, const char *proto, int v6, char *out, size_t cap,
                 size_t *at) {
  FILE *f = fopen(file, "r");
  if (!f) return 0;
  char row[512];
  int n = 0;
  if (!fgets(row, sizeof row, f)) { fclose(f); return 0; }
  while (fgets(row, sizeof row, f)) {
    char local[64];
    unsigned st;
    unsigned long inode;
    /* sl local rem st tx:rx tr:tm retrnsmt uid timeout inode */
    if (sscanf(row, "%*s %63s %*s %x %*s %*s %*s %*s %*s %lu", local, &st, &inode) != 3)
      continue;
    int listening = strcmp(proto, "tcp") == 0 && st == 0x0A;
    if (strcmp(proto, "tcp") == 0 && !listening) continue;
    if (!own_inode(inode)) continue;
    char *colon = strchr(local, ':');
    if (!colon) continue;
    *colon = 0;
    unsigned port = (unsigned)strtoul(colon + 1, NULL, 16);
    char addr[64];
    if (!v6) {
      unsigned long a = strtoul(local, NULL, 16);
      snprintf(addr, sizeof addr, "%lu.%lu.%lu.%lu", a & 0xff, (a >> 8) & 0xff,
               (a >> 16) & 0xff, (a >> 24) & 0xff);
    } else {
      /* Four 32-bit words, each in host order. */
      struct in6_addr a6;
      if (strlen(local) != 32) continue;
      for (int w = 0; w < 4; w++) {
        char word[9];
        memcpy(word, local + 8 * w, 8);
        word[8] = 0;
        uint32_t v = (uint32_t)strtoul(word, NULL, 16);
        memcpy(&a6.s6_addr[4 * w], &v, 4);
      }
      inet_ntop(AF_INET6, &a6, addr, sizeof addr);
    }
    char line[160];
    snprintf(line, sizeof line, "%s %s %u %s", proto, addr, port, listening ? "listen" : "bound");
    if (add(out, cap, at, line) != 0) { fclose(f); return -1; }
    n++;
  }
  fclose(f);
  return n;
}

int lbt_sockets(char *out, size_t cap) {
  size_t at = 0;
  out[0] = 0;
  int total = 0;
  const char *files[4] = {"/proc/self/net/tcp", "/proc/self/net/tcp6", "/proc/self/net/udp",
                          "/proc/self/net/udp6"};
  const char *protos[4] = {"tcp", "tcp", "udp", "udp"};
  for (int i = 0; i < 4; i++) {
    int n = table(files[i], protos[i], i % 2, out, cap, &at);
    if (n < 0) return -1;
    total += n;
  }
  return total;
}
#endif
