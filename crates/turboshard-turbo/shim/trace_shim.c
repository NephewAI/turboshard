// LD_PRELOAD shim that records the files a task's process tree touches.
//
// Every process that loads it appends lines to $TURBOSHARD_TRACE_DIR/<pid>.log:
//   <kind> <absolute path>
// where kind is one of
//   o read   w write   d directory listing   s stat   a access   l readlink
//   r realpath   x program about to start   F that start failed
//   p this process announces itself   U something the shim could not see
// A trace is complete only when every started program announced itself.
//
// Needs glibc 2.34 or later at run time and uses no newer symbol versions.
#define _GNU_SOURCE
#include <dirent.h>
#include <dlfcn.h>
#include <errno.h>
#include <fcntl.h>
#include <limits.h>
#include <linux/audit.h>
#include <linux/filter.h>
#include <linux/seccomp.h>
#include <pthread.h>
#include <spawn.h>
#include <stdarg.h>
#include <stddef.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <sys/ioctl.h>
#include <sys/prctl.h>
#include <sys/stat.h>
#include <sys/syscall.h>
#include <unistd.h>

#define SET_BITS 18
#define FLUSH_MICROS 50000

static uint64_t set[1u << SET_BITS];
static char buf[1 << 20];
static size_t used;
static pthread_mutex_t lock = PTHREAD_MUTEX_INITIALIZER;
static __thread int busy;
static int out_fd = -1;
static pid_t out_pid;
static pid_t owner_pid;
static pid_t flusher_pid;
static char out_dir[PATH_MAX];
static int active;

static int open_log(void) {
  char name[PATH_MAX + 32];
  snprintf(name, sizeof name, "%s/%d.log", out_dir, (int)getpid());
  return (int)syscall(SYS_openat, AT_FDCWD, name,
                      O_WRONLY | O_CREAT | O_APPEND | O_CLOEXEC, 0644);
}

// A process made by vfork or clone shares this memory without running the
// fork handler, so it is not the owner: it writes to a file of its own and
// leaves the owner's descriptor and threads alone.
static void flush_locked(void) {
  int was_busy = busy;
  busy = 1;
  int borrowed = getpid() != owner_pid;
  if (!borrowed && getpid() != out_pid) {
    out_fd = open_log();
    out_pid = getpid();
  }
  int fd = borrowed ? open_log() : out_fd;
  size_t off = 0;
  while (fd >= 0 && off < used) {
    ssize_t n = (ssize_t)syscall(SYS_write, fd, buf + off, used - off);
    if (n <= 0)
      break;
    off += (size_t)n;
  }
  if (borrowed && fd >= 0)
    close(fd);
  used = 0;
  busy = was_busy;
}

static void flush_all(void) {
  if (!active)
    return;
  pthread_mutex_lock(&lock);
  flush_locked();
  pthread_mutex_unlock(&lock);
}

static void* flusher(void* arg) {
  busy = 1;
  for (;;) {
    usleep(FLUSH_MICROS);
    pthread_mutex_lock(&lock);
    if (used)
      flush_locked();
    pthread_mutex_unlock(&lock);
  }
  return arg;
}

static void start_flusher(void) {
  if (getpid() != owner_pid || flusher_pid == getpid())
    return;
  flusher_pid = getpid();
  pthread_t t;
  if (pthread_create(&t, NULL, flusher, NULL) == 0)
    pthread_detach(t);
}

static void after_fork(void) {
  pthread_mutex_init(&lock, NULL);
  used = 0;
  if (out_fd >= 0)
    close(out_fd);
  out_fd = -1;
  out_pid = 0;
  owner_pid = getpid();
}

static uint64_t hash(char kind, const char* s) {
  uint64_t h = 1469598103934665603ull ^ (uint64_t)kind;
  for (; *s; s++) h = (h ^ (uint8_t)*s) * 1099511628211ull;
  return h | 1;
}

// Adds one line. Accesses a process already logged are dropped; program
// starts and announcements are counted, so each one stays.
static void emit(char kind, const char* full) {
  uint64_t h = hash(kind, full);
  int counted = kind == 'x' || kind == 'F' || kind == 'p';
  pthread_mutex_lock(&lock);
  size_t i = h & ((1u << SET_BITS) - 1);
  int seen = 0;
  for (size_t probes = 0; !counted && probes < 64;
       probes++, i = (i + 1) & ((1u << SET_BITS) - 1)) {
    if (set[i] == h) {
      seen = 1;
      break;
    }
    if (!set[i]) {
      set[i] = h;
      break;
    }
  }
  if (!seen) {
    size_t len = strlen(full);
    if (len > PATH_MAX)
      len = PATH_MAX;
    if (used + len + 4 > sizeof buf)
      flush_locked();
    buf[used++] = kind;
    buf[used++] = ' ';
    memcpy(buf + used, full, len);
    used += len;
    buf[used++] = '\n';
  }
  pthread_mutex_unlock(&lock);
  start_flusher();
}

static void log_path(char kind, int dirfd, const char* path) {
  if (!active || !path || busy)
    return;
  busy = 1;
  char full[PATH_MAX * 2];
  if (path[0] != '/') {
    char base[PATH_MAX];
    ssize_t n;
    if (dirfd == AT_FDCWD) {
      n = getcwd(base, sizeof base) ? (ssize_t)strlen(base) : -1;
    } else {
      char link[64];
      snprintf(link, sizeof link, "/proc/self/fd/%d", dirfd);
      n = (ssize_t)syscall(SYS_readlinkat, AT_FDCWD, link, base,
                           sizeof base - 1);
      if (n > 0)
        base[n] = 0;
    }
    if (n < 0) {
      emit('U', "/");
      busy = 0;
      return;
    }
    snprintf(full, sizeof full, "%s/%s", base, path);
  } else {
    snprintf(full, sizeof full, "%s", path);
  }
  emit(kind, full);
  busy = 0;
}

// Writes the line at once, which a process that gets killed would not flush.
static void announce(void) {
  char exe[PATH_MAX];
  ssize_t n = (ssize_t)syscall(SYS_readlinkat, AT_FDCWD, "/proc/self/exe", exe,
                               sizeof exe - 1);
  exe[n > 0 ? n : 0] = 0;
  busy = 1;
  emit('p', exe);
  pthread_mutex_lock(&lock);
  flush_locked();
  pthread_mutex_unlock(&lock);
  busy = 0;
}

static void note_unseen(void) {
  if (!active || busy)
    return;
  busy = 1;
  emit('U', "/");
  busy = 0;
}

static char open_kind(int fl) {
  if (fl & (O_WRONLY | O_RDWR | O_CREAT | O_TRUNC))
    return 'w';
  return (fl & O_DIRECTORY) ? 'd' : 'o';
}

static char mode_kind(const char* mode) {
  return mode && strpbrk(mode, "wa+") ? 'w' : 'o';
}

#define NEXT(ret, name, args)    \
  static ret(*real_##name) args; \
  if (!real_##name)              \
  real_##name = dlsym(RTLD_NEXT, #name)

int open(const char* p, int fl, ...) {
  NEXT(int, open, (const char*, int, ...));
  mode_t m = 0;
  va_list a;
  va_start(a, fl);
  m = va_arg(a, mode_t);
  va_end(a);
  log_path(open_kind(fl), AT_FDCWD, p);
  return real_open(p, fl, m);
}
int open64(const char* p, int fl, ...) {
  NEXT(int, open64, (const char*, int, ...));
  mode_t m = 0;
  va_list a;
  va_start(a, fl);
  m = va_arg(a, mode_t);
  va_end(a);
  log_path(open_kind(fl), AT_FDCWD, p);
  return real_open64(p, fl, m);
}
int openat(int d, const char* p, int fl, ...) {
  NEXT(int, openat, (int, const char*, int, ...));
  mode_t m = 0;
  va_list a;
  va_start(a, fl);
  m = va_arg(a, mode_t);
  va_end(a);
  log_path(open_kind(fl), d, p);
  return real_openat(d, p, fl, m);
}
int openat64(int d, const char* p, int fl, ...) {
  NEXT(int, openat64, (int, const char*, int, ...));
  mode_t m = 0;
  va_list a;
  va_start(a, fl);
  m = va_arg(a, mode_t);
  va_end(a);
  log_path(open_kind(fl), d, p);
  return real_openat64(d, p, fl, m);
}
int creat(const char* p, mode_t m) {
  NEXT(int, creat, (const char*, mode_t));
  log_path('w', AT_FDCWD, p);
  return real_creat(p, m);
}
int creat64(const char* p, mode_t m) {
  NEXT(int, creat64, (const char*, mode_t));
  log_path('w', AT_FDCWD, p);
  return real_creat64(p, m);
}

// Fortified callers reach open through these, which skip the plain symbols.
int __open_2(const char* p, int fl) {
  NEXT(int, __open_2, (const char*, int));
  log_path(open_kind(fl), AT_FDCWD, p);
  return real___open_2(p, fl);
}
int __open64_2(const char* p, int fl) {
  NEXT(int, __open64_2, (const char*, int));
  log_path(open_kind(fl), AT_FDCWD, p);
  return real___open64_2(p, fl);
}
int __openat_2(int d, const char* p, int fl) {
  NEXT(int, __openat_2, (int, const char*, int));
  log_path(open_kind(fl), d, p);
  return real___openat_2(d, p, fl);
}
int __openat64_2(int d, const char* p, int fl) {
  NEXT(int, __openat64_2, (int, const char*, int));
  log_path(open_kind(fl), d, p);
  return real___openat64_2(d, p, fl);
}

FILE* fopen(const char* p, const char* m) {
  NEXT(FILE*, fopen, (const char*, const char*));
  log_path(mode_kind(m), AT_FDCWD, p);
  return real_fopen(p, m);
}
FILE* fopen64(const char* p, const char* m) {
  NEXT(FILE*, fopen64, (const char*, const char*));
  log_path(mode_kind(m), AT_FDCWD, p);
  return real_fopen64(p, m);
}
FILE* freopen(const char* p, const char* m, FILE* f) {
  NEXT(FILE*, freopen, (const char*, const char*, FILE*));
  log_path(mode_kind(m), AT_FDCWD, p);
  return real_freopen(p, m, f);
}
FILE* freopen64(const char* p, const char* m, FILE* f) {
  NEXT(FILE*, freopen64, (const char*, const char*, FILE*));
  log_path(mode_kind(m), AT_FDCWD, p);
  return real_freopen64(p, m, f);
}

int stat(const char* p, struct stat* s) {
  NEXT(int, stat, (const char*, struct stat*));
  log_path('s', AT_FDCWD, p);
  return real_stat(p, s);
}
int lstat(const char* p, struct stat* s) {
  NEXT(int, lstat, (const char*, struct stat*));
  log_path('s', AT_FDCWD, p);
  return real_lstat(p, s);
}
int stat64(const char* p, struct stat64* s) {
  NEXT(int, stat64, (const char*, struct stat64*));
  log_path('s', AT_FDCWD, p);
  return real_stat64(p, s);
}
int lstat64(const char* p, struct stat64* s) {
  NEXT(int, lstat64, (const char*, struct stat64*));
  log_path('s', AT_FDCWD, p);
  return real_lstat64(p, s);
}
int fstatat(int d, const char* p, struct stat* s, int f) {
  NEXT(int, fstatat, (int, const char*, struct stat*, int));
  log_path('s', d, p);
  return real_fstatat(d, p, s, f);
}
int fstatat64(int d, const char* p, struct stat64* s, int f) {
  NEXT(int, fstatat64, (int, const char*, struct stat64*, int));
  log_path('s', d, p);
  return real_fstatat64(d, p, s, f);
}
int statx(int d, const char* p, int f, unsigned m, struct statx* s) {
  NEXT(int, statx, (int, const char*, int, unsigned, struct statx*));
  log_path('s', d, p);
  return real_statx(d, p, f, m, s);
}
int access(const char* p, int m) {
  NEXT(int, access, (const char*, int));
  log_path('a', AT_FDCWD, p);
  return real_access(p, m);
}
int faccessat(int d, const char* p, int m, int f) {
  NEXT(int, faccessat, (int, const char*, int, int));
  log_path('a', d, p);
  return real_faccessat(d, p, m, f);
}
ssize_t readlink(const char* p, char* b, size_t n) {
  NEXT(ssize_t, readlink, (const char*, char*, size_t));
  log_path('l', AT_FDCWD, p);
  return real_readlink(p, b, n);
}
ssize_t readlinkat(int d, const char* p, char* b, size_t n) {
  NEXT(ssize_t, readlinkat, (int, const char*, char*, size_t));
  log_path('l', d, p);
  return real_readlinkat(d, p, b, n);
}
char* realpath(const char* p, char* r) {
  NEXT(char*, realpath, (const char*, char*));
  log_path('r', AT_FDCWD, p);
  char* out = real_realpath(p, r);
  if (out)
    log_path('r', AT_FDCWD, out);
  return out;
}

DIR* opendir(const char* p) {
  NEXT(DIR*, opendir, (const char*));
  log_path('d', AT_FDCWD, p);
  return real_opendir(p);
}
DIR* opendir64(const char* p) {
  NEXT(DIR*, opendir64, (const char*));
  log_path('d', AT_FDCWD, p);
  return real_opendir64(p);
}
DIR* fdopendir(int fd) {
  NEXT(DIR*, fdopendir, (int));
  if (active && !busy) {
    char link[64], base[PATH_MAX];
    snprintf(link, sizeof link, "/proc/self/fd/%d", fd);
    busy = 1;
    ssize_t n =
        (ssize_t)syscall(SYS_readlinkat, AT_FDCWD, link, base, sizeof base - 1);
    busy = 0;
    if (n > 0) {
      base[n] = 0;
      log_path('d', AT_FDCWD, base);
    }
  }
  return real_fdopendir(fd);
}
int scandir(const char* p, struct dirent*** l, int (*f)(const struct dirent*),
            int (*c)(const struct dirent**, const struct dirent**)) {
  NEXT(int, scandir,
       (const char*, struct dirent***, int (*)(const struct dirent*),
        int (*)(const struct dirent**, const struct dirent**)));
  log_path('d', AT_FDCWD, p);
  return real_scandir(p, l, f, c);
}
int scandir64(const char* p, struct dirent64*** l,
              int (*f)(const struct dirent64*),
              int (*c)(const struct dirent64**, const struct dirent64**)) {
  NEXT(int, scandir64,
       (const char*, struct dirent64***, int (*)(const struct dirent64*),
        int (*)(const struct dirent64**, const struct dirent64**)));
  log_path('d', AT_FDCWD, p);
  return real_scandir64(p, l, f, c);
}

// These walk directories inside libc, where no call can be seen.
int glob(const char* p, int f, void* e, void* g) {
  NEXT(int, glob, (const char*, int, void*, void*));
  note_unseen();
  return real_glob(p, f, e, g);
}
int glob64(const char* p, int f, void* e, void* g) {
  NEXT(int, glob64, (const char*, int, void*, void*));
  note_unseen();
  return real_glob64(p, f, e, g);
}
int ftw(const char* p, void* fn, int d) {
  NEXT(int, ftw, (const char*, void*, int));
  note_unseen();
  return real_ftw(p, fn, d);
}
int ftw64(const char* p, void* fn, int d) {
  NEXT(int, ftw64, (const char*, void*, int));
  note_unseen();
  return real_ftw64(p, fn, d);
}
int nftw(const char* p, void* fn, int d, int f) {
  NEXT(int, nftw, (const char*, void*, int, int));
  note_unseen();
  return real_nftw(p, fn, d, f);
}
int nftw64(const char* p, void* fn, int d, int f) {
  NEXT(int, nftw64, (const char*, void*, int, int));
  note_unseen();
  return real_nftw64(p, fn, d, f);
}
void* fts_open(char* const* p, int o, void* c) {
  NEXT(void*, fts_open, (char* const*, int, void*));
  note_unseen();
  return real_fts_open(p, o, c);
}

// libuv calls statx and a few others through syscall(2) directly.
long syscall(long n, ...) {
  NEXT(long, syscall, (long, ...));
  va_list ap;
  va_start(ap, n);
  long a1 = va_arg(ap, long), a2 = va_arg(ap, long), a3 = va_arg(ap, long),
       a4 = va_arg(ap, long), a5 = va_arg(ap, long), a6 = va_arg(ap, long);
  va_end(ap);
  if (n == SYS_statx)
    log_path('s', (int)a1, (const char*)a2);
  else if (n == SYS_openat)
    log_path(open_kind((int)a3), (int)a1, (const char*)a2);
#ifdef SYS_newfstatat
  else if (n == SYS_newfstatat)
    log_path('s', (int)a1, (const char*)a2);
#endif
  return real_syscall(n, a1, a2, a3, a4, a5, a6);
}

extern char** environ;

static const char* find_in_path(const char* file, char* out, size_t n) {
  if (strchr(file, '/'))
    return file;
  const char* p = getenv("PATH");
  if (!p)
    p = "/usr/bin:/bin";
  while (*p) {
    const char* e = strchr(p, ':');
    size_t len = e ? (size_t)(e - p) : strlen(p);
    snprintf(out, n, "%.*s/%s", (int)len, p, file);
    if (access(out, X_OK) == 0)
      return out;
    if (!e)
      break;
    p = e + 1;
  }
  return file;
}

// Logs the program a call is about to start, and flushes since the program
// may replace this process.
static void log_exec(const char* path) {
  log_path('x', AT_FDCWD, path);
  if (active && !busy)
    flush_all();
}

static void log_exec_failed(const char* path) {
  int saved = errno;
  log_path('F', AT_FDCWD, path);
  errno = saved;
}

int execve(const char* p, char* const a[], char* const e[]) {
  NEXT(int, execve, (const char*, char* const[], char* const[]));
  log_exec(p);
  int r = real_execve(p, a, e);
  log_exec_failed(p);
  return r;
}
int execv(const char* p, char* const a[]) {
  NEXT(int, execv, (const char*, char* const[]));
  log_exec(p);
  int r = real_execv(p, a);
  log_exec_failed(p);
  return r;
}
int execvp(const char* f, char* const a[]) {
  NEXT(int, execvp, (const char*, char* const[]));
  char b[PATH_MAX];
  const char* p = find_in_path(f, b, sizeof b);
  log_exec(p);
  int r = real_execvp(f, a);
  log_exec_failed(p);
  return r;
}
int execvpe(const char* f, char* const a[], char* const e[]) {
  NEXT(int, execvpe, (const char*, char* const[], char* const[]));
  char b[PATH_MAX];
  const char* p = find_in_path(f, b, sizeof b);
  log_exec(p);
  int r = real_execvpe(f, a, e);
  log_exec_failed(p);
  return r;
}
int fexecve(int fd, char* const a[], char* const e[]) {
  NEXT(int, fexecve, (int, char* const[], char* const[]));
  note_unseen();
  return real_fexecve(fd, a, e);
}

#define MAX_ARGS 1024
static int collect_args(const char* first, va_list ap, char* args[]) {
  int n = 0;
  args[n++] = (char*)first;
  while (n < MAX_ARGS && args[n - 1]) args[n++] = va_arg(ap, char*);
  return n;
}
int execl(const char* p, const char* arg, ...) {
  char* args[MAX_ARGS + 1];
  va_list ap;
  va_start(ap, arg);
  collect_args(arg, ap, args);
  va_end(ap);
  return execv(p, args);
}
int execlp(const char* f, const char* arg, ...) {
  char* args[MAX_ARGS + 1];
  va_list ap;
  va_start(ap, arg);
  collect_args(arg, ap, args);
  va_end(ap);
  return execvp(f, args);
}
int execle(const char* p, const char* arg, ...) {
  char* args[MAX_ARGS + 1];
  va_list ap;
  va_start(ap, arg);
  collect_args(arg, ap, args);
  char* const* envp = va_arg(ap, char* const*);
  va_end(ap);
  return execve(p, args, envp);
}

int posix_spawn(pid_t* pid, const char* p, const posix_spawn_file_actions_t* fa,
                const posix_spawnattr_t* at, char* const a[], char* const e[]) {
  NEXT(int, posix_spawn,
       (pid_t*, const char*, const posix_spawn_file_actions_t*,
        const posix_spawnattr_t*, char* const[], char* const[]));
  log_exec(p);
  int r = real_posix_spawn(pid, p, fa, at, a, e);
  if (r)
    log_exec_failed(p);
  return r;
}
int posix_spawnp(pid_t* pid, const char* f,
                 const posix_spawn_file_actions_t* fa,
                 const posix_spawnattr_t* at, char* const a[],
                 char* const e[]) {
  NEXT(int, posix_spawnp,
       (pid_t*, const char*, const posix_spawn_file_actions_t*,
        const posix_spawnattr_t*, char* const[], char* const[]));
  char b[PATH_MAX];
  const char* p = find_in_path(f, b, sizeof b);
  log_exec(p);
  int r = real_posix_spawnp(pid, f, fa, at, a, e);
  if (r)
    log_exec_failed(p);
  return r;
}

// Raw syscalls from native addons (oxc's resolver, Rust) skip libc. Their
// statx calls ask only for the file type, which libc callers never do, so a
// seccomp filter sends exactly those to a listener thread that logs the path
// and lets the call go on. Only one filter of a process tree may have a
// listener, and its thread ends when its image execs, so only a Node image
// installs it; its descendants are served by it.
#ifndef SECCOMP_USER_NOTIF_FLAG_CONTINUE
#define SECCOMP_USER_NOTIF_FLAG_CONTINUE (1UL << 0)
#endif
#ifdef __x86_64__
#define FILTER_ARCH AUDIT_ARCH_X86_64
#elif defined(__aarch64__)
#define FILTER_ARCH AUDIT_ARCH_AARCH64
#endif
#define STATX_TYPE_ONLY 1

static void absolute_path(const struct seccomp_notif* req, char* full,
                          size_t size) {
  char path[PATH_MAX], mem[64];
  full[0] = 0;
  snprintf(mem, sizeof mem, "/proc/%u/mem", (unsigned)req->pid);
  int m = (int)syscall(SYS_openat, AT_FDCWD, mem, O_RDONLY);
  ssize_t n =
      m >= 0 ? pread(m, path, sizeof path - 1, (off_t)req->data.args[1]) : -1;
  if (m >= 0)
    close(m);
  if (n <= 0)
    return;
  path[n] = 0;
  path[strnlen(path, (size_t)n)] = 0;
  if (path[0] == '/') {
    snprintf(full, size, "%s", path);
  } else if (path[0]) {
    char link[64], base[PATH_MAX];
    int dirfd = (int)req->data.args[0];
    if (dirfd == AT_FDCWD)
      snprintf(link, sizeof link, "/proc/%u/cwd", (unsigned)req->pid);
    else
      snprintf(link, sizeof link, "/proc/%u/fd/%d", (unsigned)req->pid, dirfd);
    ssize_t k =
        (ssize_t)syscall(SYS_readlinkat, AT_FDCWD, link, base, sizeof base - 1);
    if (k > 0) {
      base[k] = 0;
      snprintf(full, size, "%s/%s", base, path);
    }
  }
}

static void* serve_listener(void* arg) {
  int fd = (int)(intptr_t)arg;
  busy = 1;
  struct seccomp_notif_sizes sizes;
  syscall(SYS_seccomp, SECCOMP_GET_NOTIF_SIZES, 0, &sizes);
  struct seccomp_notif* req = calloc(1, sizes.seccomp_notif);
  struct seccomp_notif_resp* resp = calloc(1, sizes.seccomp_notif_resp);
  for (;;) {
    memset(req, 0, sizes.seccomp_notif);
    if (ioctl(fd, SECCOMP_IOCTL_NOTIF_RECV, req) < 0) {
      if (errno == EINTR)
        continue;
      break;
    }
    char full[PATH_MAX * 2];
    absolute_path(req, full, sizeof full);
    if (full[0])
      emit('s', full);
    else
      emit('U', "/");
    int valid = ioctl(fd, SECCOMP_IOCTL_NOTIF_ID_VALID, &req->id) == 0;
    memset(resp, 0, sizeof *resp);
    resp->id = req->id;
    resp->flags = SECCOMP_USER_NOTIF_FLAG_CONTINUE;
    if (valid)
      ioctl(fd, SECCOMP_IOCTL_NOTIF_SEND, resp);
  }
  free(req);
  free(resp);
  return NULL;
}

// Installs the filter, which also fails io_uring_setup because its calls would
// hide the files. Fails with EBUSY when an ancestor already has a listener.
static int install_filter(void) {
#ifdef FILTER_ARCH
  struct sock_filter code[] = {
      BPF_STMT(BPF_LD | BPF_W | BPF_ABS, offsetof(struct seccomp_data, arch)),
      BPF_JUMP(BPF_JMP | BPF_JEQ | BPF_K, FILTER_ARCH, 1, 0),
      BPF_STMT(BPF_RET | BPF_K, SECCOMP_RET_ALLOW),
      BPF_STMT(BPF_LD | BPF_W | BPF_ABS, offsetof(struct seccomp_data, nr)),
      BPF_JUMP(BPF_JMP | BPF_JEQ | BPF_K, SYS_io_uring_setup, 0, 1),
      BPF_STMT(BPF_RET | BPF_K, SECCOMP_RET_ERRNO | ENOSYS),
      BPF_JUMP(BPF_JMP | BPF_JEQ | BPF_K, SYS_statx, 0, 2),
      BPF_STMT(BPF_LD | BPF_W | BPF_ABS,
               offsetof(struct seccomp_data, args) + 3 * sizeof(uint64_t)),
      BPF_JUMP(BPF_JMP | BPF_JEQ | BPF_K, STATX_TYPE_ONLY, 1, 0),
      BPF_STMT(BPF_RET | BPF_K, SECCOMP_RET_ALLOW),
      BPF_STMT(BPF_RET | BPF_K, SECCOMP_RET_USER_NOTIF),
  };
  struct sock_fprog prog = {sizeof code / sizeof code[0], code};
  if (prctl(PR_SET_NO_NEW_PRIVS, 1, 0, 0, 0))
    return -1;
  return (int)syscall(SYS_seccomp, SECCOMP_SET_MODE_FILTER,
                      SECCOMP_FILTER_FLAG_NEW_LISTENER, &prog);
#else
  return -1;
#endif
}

static int is_node_image(void) {
  char exe[PATH_MAX];
  ssize_t n = (ssize_t)syscall(SYS_readlinkat, AT_FDCWD, "/proc/self/exe", exe,
                               sizeof exe - 1);
  if (n <= 0)
    return 0;
  exe[n] = 0;
  const char* name = strrchr(exe, '/');
  return !strncmp(name ? name + 1 : exe, "node", 4);
}

// Starts the listener, or notes that raw calls may go unseen.
static void watch_raw_calls(void) {
  int fd = install_filter();
  pthread_t t;
  if (fd >= 0 &&
      pthread_create(&t, NULL, serve_listener, (void*)(intptr_t)fd) == 0)
    pthread_detach(t);
  else if (errno != EBUSY)
    note_unseen();
}

__attribute__((constructor)) static void init(void) {
  const char* dir = getenv("TURBOSHARD_TRACE_DIR");
  if (!dir || !*dir || strlen(dir) >= sizeof out_dir)
    return;
  snprintf(out_dir, sizeof out_dir, "%s", dir);
  active = 1;
  owner_pid = getpid();
  atexit(flush_all);
  pthread_atfork(NULL, NULL, after_fork);
  announce();
  if (is_node_image())
    watch_raw_calls();
}
