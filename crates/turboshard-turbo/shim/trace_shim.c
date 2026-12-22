// LD_PRELOAD shim that records the files a task's process tree touches.
//
// Every process that loads it appends lines to $TURBOSHARD_TRACE_DIR/<pid>.log:
//   <kind> <absolute path, with \n, \r and \\ escaped>
// where kind is one of
//   o read   w write   d directory listing   s stat   a access   l readlink
//   r realpath   x program about to start   F that start failed
//   S start of a static program, which the filter sees and which therefore
//   announces nothing   T that start failed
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
#include <link.h>
#include <linux/audit.h>
#include <linux/filter.h>
#include <linux/seccomp.h>
#include <poll.h>
#include <pthread.h>
#include <signal.h>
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
#include <sys/time.h>
#include <sys/wait.h>
#include <unistd.h>
#include <wordexp.h>

#define SET_BITS 18

static uint64_t set[1u << SET_BITS];
static char buf[1 << 20];
static size_t used;
static pthread_mutex_t lock = PTHREAD_MUTEX_INITIALIZER;
static __thread int busy;
static char out_dir[PATH_MAX];
static char start_dir[PATH_MAX];
static int active;
static pid_t owner_pid;
static int out_fd = -1;
static dev_t out_dev;
static ino_t out_ino;

// The lowest descriptor the log moves to, above the numbers programs reuse.
#define LOG_FD_FLOOR 600

static int open_log(void) {
  char name[PATH_MAX + 32];
  snprintf(name, sizeof name, "%s/%d.log", out_dir, (int)getpid());
  return (int)syscall(SYS_openat, AT_FDCWD, name,
                      O_WRONLY | O_CREAT | O_APPEND | O_CLOEXEC, 0644);
}

// Whether the kept descriptor still refers to this process's log. A program
// that closes every inherited descriptor frees the number for its own files.
static int is_log_kept(void) {
  struct stat now;
  return out_fd >= 0 && fstat(out_fd, &now) == 0 && now.st_dev == out_dev &&
         now.st_ino == out_ino;
}

// Opens the log and keeps it on a high descriptor, or -1.
static int keep_log(void) {
  int low = open_log();
  if (low < 0)
    return -1;
  int high = fcntl(low, F_DUPFD_CLOEXEC, LOG_FD_FLOOR);
  syscall(SYS_close, low);
  struct stat opened;
  if (high < 0 || fstat(high, &opened) != 0)
    return -1;
  out_dev = opened.st_dev;
  out_ino = opened.st_ino;
  return high;
}

// The process keeps its log open on a high descriptor and checks it before
// each write, reopening it when a program closed or reused the number. A
// vfork or clone child shares this memory, so it opens a file of its own
// for each write and leaves the kept descriptor alone.
static void flush_locked(void) {
  int was_busy = busy;
  busy = 1;
  int borrowed = getpid() != owner_pid;
  if (!borrowed && !is_log_kept())
    out_fd = keep_log();
  int fd = borrowed ? open_log() : out_fd;
  size_t off = 0;
  while (fd >= 0 && off < used) {
    ssize_t n = (ssize_t)syscall(SYS_write, fd, buf + off, used - off);
    if (n <= 0)
      break;
    off += (size_t)n;
  }
  if (borrowed && fd >= 0)
    syscall(SYS_close, fd);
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

// Runs in a forked child before its program goes on, so the parent's log
// descriptor is still the shim's own to close.
static void after_fork(void) {
  pthread_mutex_init(&lock, NULL);
  used = 0;
  if (is_log_kept())
    syscall(SYS_close, out_fd);
  out_fd = -1;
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
  int counted =
      kind == 'x' || kind == 'F' || kind == 'p' || kind == 'S' || kind == 'T';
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
    size_t len = strnlen(full, PATH_MAX * 2);
    if (used + len * 2 + 4 > sizeof buf)
      flush_locked();
    buf[used++] = kind;
    buf[used++] = ' ';
    // A name may hold a newline, which would split the line, so it is escaped.
    for (size_t at = 0; at < len; at++) {
      char c = full[at];
      if (c == '\n' || c == '\r' || c == '\\') {
        buf[used++] = '\\';
        c = c == '\n' ? 'n' : c == '\r' ? 'r' : '\\';
      }
      buf[used++] = c;
    }
    buf[used++] = '\n';
    flush_locked();
  }
  pthread_mutex_unlock(&lock);
}

// Logs the directory below which a program that opens the index of a git
// repository lists tracked files: where the program started, or the whole
// repository when `from` is not inside it.
static void log_index(const char* full, const char* from) {
  static const char index[] = "/.git/index";
  size_t length = strlen(full), tail = sizeof index - 1;
  if (length <= tail || strcmp(full + length - tail, index) != 0)
    return;
  char top[PATH_MAX * 2];
  size_t kept = length - tail;
  memcpy(top, full, kept);
  top[kept] = 0;
  int inside = strncmp(from, top, kept) == 0 &&
               (from[kept] == '/' || from[kept] == 0);
  emit('i', inside ? from : top);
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
  if (kind == 'o')
    log_index(full, start_dir);
  busy = 0;
}

// Logs a library that the loader mapped from a file, apart from the shim
// itself, which `own` names. The loader's opens are out of every other sight.
static int log_object(struct dl_phdr_info* info, size_t size, void* own) {
  (void)size;
  const char* name = info->dlpi_name;
  if (name && strchr(name, '/') && strcmp(name, (const char*)own) != 0)
    log_path('o', AT_FDCWD, name);
  return 0;
}

// Logs every library the process has loaded.
static void log_loaded(void) {
  Dl_info own;
  if (active && !busy && dladdr((void*)log_loaded, &own) && own.dli_fname)
    dl_iterate_phdr(log_object, (void*)own.dli_fname);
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

// Calls that change a path without opening it for writing count as writes, so
// a file the task renames into place or touches is not taken for an input
// that changed under it.
int rename(const char* o, const char* n) {
  NEXT(int, rename, (const char*, const char*));
  log_path('w', AT_FDCWD, o);
  log_path('w', AT_FDCWD, n);
  return real_rename(o, n);
}
int renameat(int od, const char* o, int nd, const char* n) {
  NEXT(int, renameat, (int, const char*, int, const char*));
  log_path('w', od, o);
  log_path('w', nd, n);
  return real_renameat(od, o, nd, n);
}
int renameat2(int od, const char* o, int nd, const char* n, unsigned f) {
  NEXT(int, renameat2, (int, const char*, int, const char*, unsigned));
  log_path('w', od, o);
  log_path('w', nd, n);
  return real_renameat2(od, o, nd, n, f);
}
int unlink(const char* p) {
  NEXT(int, unlink, (const char*));
  log_path('w', AT_FDCWD, p);
  return real_unlink(p);
}
int unlinkat(int d, const char* p, int f) {
  NEXT(int, unlinkat, (int, const char*, int));
  log_path('w', d, p);
  return real_unlinkat(d, p, f);
}
int truncate(const char* p, off_t l) {
  NEXT(int, truncate, (const char*, off_t));
  log_path('w', AT_FDCWD, p);
  return real_truncate(p, l);
}
int truncate64(const char* p, off64_t l) {
  NEXT(int, truncate64, (const char*, off64_t));
  log_path('w', AT_FDCWD, p);
  return real_truncate64(p, l);
}
int link(const char* o, const char* n) {
  NEXT(int, link, (const char*, const char*));
  log_path('w', AT_FDCWD, n);
  return real_link(o, n);
}
int linkat(int od, const char* o, int nd, const char* n, int f) {
  NEXT(int, linkat, (int, const char*, int, const char*, int));
  log_path('w', nd, n);
  return real_linkat(od, o, nd, n, f);
}
int symlink(const char* t, const char* n) {
  NEXT(int, symlink, (const char*, const char*));
  log_path('w', AT_FDCWD, n);
  return real_symlink(t, n);
}
int symlinkat(const char* t, int d, const char* n) {
  NEXT(int, symlinkat, (const char*, int, const char*));
  log_path('w', d, n);
  return real_symlinkat(t, d, n);
}
int chmod(const char* p, mode_t m) {
  NEXT(int, chmod, (const char*, mode_t));
  log_path('w', AT_FDCWD, p);
  return real_chmod(p, m);
}
int fchmodat(int d, const char* p, mode_t m, int f) {
  NEXT(int, fchmodat, (int, const char*, mode_t, int));
  log_path('w', d, p);
  return real_fchmodat(d, p, m, f);
}
int utimensat(int d, const char* p, const struct timespec t[2], int f) {
  NEXT(int, utimensat, (int, const char*, const struct timespec*, int));
  log_path('w', d, p);
  return real_utimensat(d, p, t, f);
}
int utimes(const char* p, const struct timeval t[2]) {
  NEXT(int, utimes, (const char*, const struct timeval*));
  log_path('w', AT_FDCWD, p);
  return real_utimes(p, t);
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

static void log_exec(const char* path);

// A library loaded by a path is logged at once, with what it needs. A name
// that is searched for depends on who asks, so glibc must see the program's
// own call: that one is a jump, not a call, and it is logged at exit.
void* dlopen(const char* file, int mode) {
  NEXT(void*, dlopen, (const char*, int));
  if (!file || !strchr(file, '/') || strchr(file, '$'))
    return real_dlopen(file, mode);
  log_path('o', AT_FDCWD, file);
  void* handle = real_dlopen(file, mode);
  log_loaded();
  return handle;
}

// Logs the file call that `syscall` is about to make by its number.
static void log_numbered(long n, long a1, long a2, long a3) {
  if (n == SYS_statx || n == SYS_newfstatat)
    log_path('s', (int)a1, (const char*)a2);
  else if (n == SYS_openat)
    log_path(open_kind((int)a3), (int)a1, (const char*)a2);
  else if (n == SYS_openat2)
    log_path(open_kind(a3 ? (int)*(const uint64_t*)a3 : 0), (int)a1,
             (const char*)a2);
  else if (n == SYS_faccessat || n == SYS_faccessat2)
    log_path('a', (int)a1, (const char*)a2);
  else if (n == SYS_readlinkat)
    log_path('l', (int)a1, (const char*)a2);
  else if (n == SYS_getdents64)
    log_path('d', (int)a1, ".");
  else if (n == SYS_execve)
    log_exec((const char*)a1);
  else if (n == SYS_execveat)
    note_unseen();
#ifdef SYS_open
  else if (n == SYS_open)
    log_path(open_kind((int)a2), AT_FDCWD, (const char*)a1);
  else if (n == SYS_stat || n == SYS_lstat)
    log_path('s', AT_FDCWD, (const char*)a1);
  else if (n == SYS_access)
    log_path('a', AT_FDCWD, (const char*)a1);
  else if (n == SYS_readlink)
    log_path('l', AT_FDCWD, (const char*)a1);
  else if (n == SYS_getdents)
    log_path('d', (int)a1, ".");
#endif
}

// libuv calls statx and a few others through syscall(2) directly.
long syscall(long n, ...) {
  NEXT(long, syscall, (long, ...));
  va_list ap;
  va_start(ap, n);
  long a1 = va_arg(ap, long), a2 = va_arg(ap, long), a3 = va_arg(ap, long),
       a4 = va_arg(ap, long), a5 = va_arg(ap, long), a6 = va_arg(ap, long);
  va_end(ap);
  log_numbered(n, a1, a2, a3);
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
static int find_static_elf(const char* path);

// Logs the program a call is about to start, and flushes since the program
// may replace this process. A static program at a fixed address is seen
// through the filter; one that is position-independent maps among the
// libraries, where the filter cannot tell it apart, so it marks the log.
static void log_exec(const char* path) {
  if (!active || busy)
    return;
  busy = 1;
  int found = find_static_elf(path);
  busy = 0;
  log_loaded();
  log_path('x', AT_FDCWD, path);
  if (found == 3)
    note_unseen();
  else if (found == 2)
    log_path('S', AT_FDCWD, path);
  flush_all();
}

static void log_exec_failed(const char* path) {
  int saved = errno;
  log_path('F', AT_FDCWD, path);
  if (active && !busy) {
    busy = 1;
    int found = find_static_elf(path);
    busy = 0;
    if (found == 2)
      log_path('T', AT_FDCWD, path);
  }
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

// These start a shell from inside libc, where no exec wrapper sees it, though
// the shell announces itself.
int system(const char* c) {
  NEXT(int, system, (const char*));
  log_exec("/bin/sh");
  int r = real_system(c);
  if (r == -1)
    log_exec_failed("/bin/sh");
  return r;
}
FILE* popen(const char* c, const char* mode) {
  NEXT(FILE*, popen, (const char*, const char*));
  log_exec("/bin/sh");
  FILE* stream = real_popen(c, mode);
  if (!stream)
    log_exec_failed("/bin/sh");
  return stream;
}
// Expands patterns and may run commands, out of sight.
int wordexp(const char* words, wordexp_t* out, int flags) {
  NEXT(int, wordexp, (const char*, wordexp_t*, int));
  note_unseen();
  return real_wordexp(words, out, flags);
}

// Raw syscalls skip libc and so skip the wrappers above: native addons (oxc's
// resolver, Rust) make them, and so does a static program, which has no libc to
// preload. A seccomp filter sends such calls to a listener, which logs the path
// and lets the call go on:
//  - a statx that asks only for the file type, which libc callers never do;
//  - any file call made from code below the shared-library region, where a
//    static program's own text lies. Libraries, and so libc's wrappers, map
//    above it.
// A filter chain may have one listener only, and the listener must be an
// ancestor of every process it reads, or Yama refuses to show it their memory.
// So the first image installs the filter, forks, runs its program in the child
// and stays behind as the listener: the parent of the whole tree, the
// subreaper of its orphans, and the one the task's caller waits for.
#ifndef SECCOMP_USER_NOTIF_FLAG_CONTINUE
#define SECCOMP_USER_NOTIF_FLAG_CONTINUE (1UL << 0)
#endif
#ifdef __x86_64__
#define FILTER_ARCH AUDIT_ARCH_X86_64
#elif defined(__aarch64__)
#define FILTER_ARCH AUDIT_ARCH_AARCH64
#endif
#define STATX_TYPE_ONLY 1

static const long file_calls[] = {
#ifdef SYS_open
    SYS_open,      SYS_stat,       SYS_lstat,      SYS_access,
    SYS_readlink,  SYS_getdents,
#endif
    SYS_openat,    SYS_openat2,    SYS_newfstatat, SYS_statx,
    SYS_faccessat, SYS_faccessat2, SYS_readlinkat, SYS_execve,
    SYS_execveat,  SYS_getdents64,
};
#define FILE_CALLS (sizeof file_calls / sizeof file_calls[0])

static int read_remote(pid_t pid, uint64_t at, void* out, size_t size) {
  char mem[64];
  snprintf(mem, sizeof mem, "/proc/%u/mem", (unsigned)pid);
  int m = (int)syscall(SYS_openat, AT_FDCWD, mem, O_RDONLY);
  ssize_t n = m >= 0 ? pread(m, out, size, (off_t)at) : -1;
  if (m >= 0)
    close(m);
  return (int)n;
}

// Writes the absolute path that a call names, which stays empty when it cannot
// be read. Returns 0 for a call that names no path: it asks about an open
// descriptor, whose path the open logged.
static int join_path(const struct seccomp_notif* req, int dirfd, uint64_t at,
                     char* full, size_t size) {
  char path[PATH_MAX];
  full[0] = 0;
  if (at == 0)
    return 0;
  int n = read_remote(req->pid, at, path, sizeof path - 1);
  if (n <= 0)
    return 1;
  path[n] = 0;
  path[strnlen(path, (size_t)n)] = 0;
  if (path[0] == 0)
    return 0;
  if (path[0] == '/') {
    snprintf(full, size, "%s", path);
  } else {
    char link[64], base[PATH_MAX];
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
  return 1;
}

static void fd_path(const struct seccomp_notif* req, int fd, char* full,
                    size_t size) {
  char link[64];
  snprintf(link, sizeof link, "/proc/%u/fd/%d", (unsigned)req->pid, fd);
  ssize_t k = (ssize_t)syscall(SYS_readlinkat, AT_FDCWD, link, full, size - 1);
  full[k > 0 ? k : 0] = 0;
}

// Names the kind and absolute path that a notified call touches; the kind is
// zero for a call that touches none, and the path is empty when it cannot be
// read.
static char decode_call(const struct seccomp_notif* req, char* full,
                        size_t size) {
  const __u64* a = req->data.args;
  long nr = req->data.nr;
  char kind = 's';
  int dirfd = AT_FDCWD;
  uint64_t path = 0;
  full[0] = 0;
  if (nr == SYS_statx || nr == SYS_newfstatat) {
    dirfd = (int)a[0];
    path = a[1];
  } else if (nr == SYS_openat) {
    dirfd = (int)a[0];
    path = a[1];
    kind = open_kind((int)a[2]);
  } else if (nr == SYS_openat2) {
    uint64_t flags = 0;
    read_remote(req->pid, a[2], &flags, sizeof flags);
    dirfd = (int)a[0];
    path = a[1];
    kind = open_kind((int)flags);
  } else if (nr == SYS_faccessat || nr == SYS_faccessat2) {
    dirfd = (int)a[0];
    path = a[1];
    kind = 'a';
  } else if (nr == SYS_readlinkat) {
    dirfd = (int)a[0];
    path = a[1];
    kind = 'l';
  } else if (nr == SYS_execve) {
    path = a[0];
    kind = 'x';
  } else if (nr == SYS_execveat) {
    dirfd = (int)a[0];
    path = a[1];
    kind = 'x';
#ifdef SYS_getdents
  } else if (nr == SYS_getdents || nr == SYS_getdents64) {
#else
  } else if (nr == SYS_getdents64) {
#endif
    fd_path(req, (int)a[0], full, size);
    return 'd';
#ifdef SYS_open
  } else if (nr == SYS_open) {
    path = a[0];
    kind = open_kind((int)a[1]);
  } else if (nr == SYS_access) {
    path = a[0];
    kind = 'a';
  } else if (nr == SYS_readlink) {
    path = a[0];
    kind = 'l';
  } else if (nr == SYS_stat || nr == SYS_lstat) {
    path = a[0];
#endif
  } else {
    return 0;
  }
  return join_path(req, dirfd, path, full, size) ? kind : 0;
}

// Logs the next call that the filter paused, and lets it go on. Each new line
// is written at once, since the task may end the moment its last call does.
static void serve_one(int fd, struct seccomp_notif* req,
                      struct seccomp_notif_resp* resp, size_t request_size,
                      size_t response_size) {
  memset(req, 0, request_size);
  if (ioctl(fd, SECCOMP_IOCTL_NOTIF_RECV, req) < 0)
    return;
  char full[PATH_MAX * 2];
  char kind = decode_call(req, full, sizeof full);
  if (full[0]) {
    emit(kind, full);
    if (kind == 'o')
      log_index(full, "");
  }
  else if (kind)
    emit('U', "/");
  flush_all();
  int valid = ioctl(fd, SECCOMP_IOCTL_NOTIF_ID_VALID, &req->id) == 0;
  memset(resp, 0, response_size);
  resp->id = req->id;
  resp->flags = SECCOMP_USER_NOTIF_FLAG_CONTINUE;
  if (valid)
    ioctl(fd, SECCOMP_IOCTL_NOTIF_SEND, resp);
}

static int wake_pipe[2];
static pid_t program_pid;

static void on_child_exit(int signal_number) {
  int saved = errno;
  (void)signal_number;
  (void)!write(wake_pipe[1], "c", 1);
  errno = saved;
}

static void pass_signal_on(int signal_number) {
  if (program_pid > 0)
    kill(program_pid, signal_number);
}

// Reaps every child that has ended, and returns the status of the program's.
static int reap_children(int status) {
  int seen = status;
  int done;
  pid_t pid;
  while ((pid = waitpid(-1, &done, WNOHANG)) > 0)
    if (pid == program_pid)
      seen = done;
  return seen;
}

// Ends this process the way the program ended.
static void finish_like(int status) {
  if (WIFSIGNALED(status)) {
    signal(WTERMSIG(status), SIG_DFL);
    raise(WTERMSIG(status));
  }
  _exit(WIFEXITED(status) ? WEXITSTATUS(status) : 255);
}

// How long what a program leaves running has to end before it counts.
#define LEFTOVER_GRACE_MS 1000

static long read_clock_ms(void) {
  struct timespec now;
  clock_gettime(CLOCK_MONOTONIC, &now);
  return (long)now.tv_sec * 1000 + now.tv_nsec / 1000000;
}

// Serves what the ended program left running for a moment, and tells whether
// any of it goes on: what it reads from then on is out of sight.
static int is_outlived(int fd, struct seccomp_notif* req,
                       struct seccomp_notif_resp* resp,
                       const struct seccomp_notif_sizes* sizes) {
  long deadline = read_clock_ms() + LEFTOVER_GRACE_MS;
  for (;;) {
    pid_t pid;
    int done;
    while ((pid = waitpid(-1, &done, WNOHANG)) > 0) {
    }
    if (pid < 0 || read_clock_ms() >= deadline)
      return pid == 0;
    struct pollfd waiting = {fd, POLLIN, 0};
    if (poll(&waiting, 1, 10) > 0 && (waiting.revents & POLLIN))
      serve_one(fd, req, resp, sizes->seccomp_notif, sizes->seccomp_notif_resp);
  }
}

// Serves the listener until the program has ended; never returns.
static void supervise(int fd) {
  busy = 1;
  struct seccomp_notif_sizes sizes;
  syscall(SYS_seccomp, SECCOMP_GET_NOTIF_SIZES, 0, &sizes);
  struct seccomp_notif* req = calloc(1, sizes.seccomp_notif);
  struct seccomp_notif_resp* resp = calloc(1, sizes.seccomp_notif_resp);
  struct pollfd waiting[2] = {{fd, POLLIN, 0}, {wake_pipe[0], POLLIN, 0}};
  /* a program that ended before the handler was in place woke nothing */
  int status = reap_children(-1);
  while (status < 0) {
    if (poll(waiting, 2, -1) < 0 && errno != EINTR)
      break;
    if (waiting[1].revents & POLLIN) {
      char drain[16];
      (void)!read(wake_pipe[0], drain, sizeof drain);
      status = reap_children(-1);
    }
    if (status < 0 && (waiting[0].revents & POLLIN))
      serve_one(fd, req, resp, sizes.seccomp_notif, sizes.seccomp_notif_resp);
  }
  if (is_outlived(fd, req, resp, &sizes)) {
    emit('U', "/");
    flush_all();
  }
  finish_like(status < 0 ? 0 : status);
}

// Installs the filter and returns its listener. Calls from code at or above
// `limit` are libc's and the libraries', which the wrappers above log.
static int install_filter(void) {
#ifdef FILTER_ARCH
  int probe = 0;
  int bits = 0;
  for (uintptr_t sp = (uintptr_t)&probe; sp; sp >>= 1) bits++;
  /* 13/16 of the address space: above where executables load, below where
     libraries map, on both architectures and with the widest randomisation. */
  uint32_t limit_high = (uint32_t)((uint64_t)13 << (bits - 4) >> 32);
  size_t m = FILE_CALLS;
  size_t total = m + 15;
  struct sock_filter c[64];
  size_t n = 0;
  c[n++] = (struct sock_filter)BPF_STMT(BPF_LD | BPF_W | BPF_ABS,
                                        offsetof(struct seccomp_data, arch));
  c[n++] = (struct sock_filter)BPF_JUMP(BPF_JMP | BPF_JEQ | BPF_K, FILTER_ARCH,
                                        1, 0);
  c[n++] = (struct sock_filter)BPF_STMT(BPF_RET | BPF_K, SECCOMP_RET_ALLOW);
  c[n++] = (struct sock_filter)BPF_STMT(BPF_LD | BPF_W | BPF_ABS,
                                        offsetof(struct seccomp_data, nr));
  c[n++] = (struct sock_filter)BPF_JUMP(BPF_JMP | BPF_JEQ | BPF_K,
                                        SYS_io_uring_setup, 0, 1);
  c[n++] =
      (struct sock_filter)BPF_STMT(BPF_RET | BPF_K, SECCOMP_RET_ERRNO | ENOSYS);
  /* a statx that asks only for the type is notified from anywhere */
  c[n++] =
      (struct sock_filter)BPF_JUMP(BPF_JMP | BPF_JEQ | BPF_K, SYS_statx, 0, 2);
  c[n++] = (struct sock_filter)BPF_STMT(
      BPF_LD | BPF_W | BPF_ABS,
      offsetof(struct seccomp_data, args) + 3 * sizeof(uint64_t));
  c[n++] = (struct sock_filter)BPF_JUMP(BPF_JMP | BPF_JEQ | BPF_K,
                                        STATX_TYPE_ONLY, (unsigned)(m + 4), 0);
  c[n++] = (struct sock_filter)BPF_STMT(BPF_LD | BPF_W | BPF_ABS,
                                        offsetof(struct seccomp_data, nr));
  for (size_t i = 0; i < m; i++)
    c[n++] = (struct sock_filter)BPF_JUMP(BPF_JMP | BPF_JEQ | BPF_K,
                                          (unsigned)file_calls[i],
                                          (unsigned)(m - i), 0);
  c[n++] = (struct sock_filter)BPF_STMT(BPF_RET | BPF_K, SECCOMP_RET_ALLOW);
  c[n++] = (struct sock_filter)BPF_STMT(
      BPF_LD | BPF_W | BPF_ABS,
      offsetof(struct seccomp_data, instruction_pointer) + 4);
  c[n++] =
      (struct sock_filter)BPF_JUMP(BPF_JMP | BPF_JGE | BPF_K, limit_high, 1, 0);
  c[n++] =
      (struct sock_filter)BPF_STMT(BPF_RET | BPF_K, SECCOMP_RET_USER_NOTIF);
  c[n++] = (struct sock_filter)BPF_STMT(BPF_RET | BPF_K, SECCOMP_RET_ALLOW);
  if (n != total)
    return -1;
  struct sock_fprog prog = {(unsigned short)n, c};
  if (prctl(PR_SET_NO_NEW_PRIVS, 1, 0, 0, 0))
    return -1;
  return (int)syscall(SYS_seccomp, SECCOMP_SET_MODE_FILTER,
                      SECCOMP_FILTER_FLAG_NEW_LISTENER, &prog);
#else
  return -1;
#endif
}

// Installs the filter and splits the image in two: the program carries on in
// the child, and this process listens for it. An ancestor image that did so
// already has the listener, which shows as EBUSY.
static void watch_raw_calls(void) {
  int fd = install_filter();
  if (fd < 0) {
    if (errno != EBUSY)
      note_unseen();
    return;
  }
  if (pipe2(wake_pipe, O_CLOEXEC | O_NONBLOCK) != 0)
    return note_unseen();
  pid_t parent = getpid();
  pid_t child = fork();
  if (child < 0)
    return note_unseen();
  if (child == 0) {
    close(fd);
    close(wake_pipe[0]);
    close(wake_pipe[1]);
    prctl(PR_SET_PDEATHSIG, SIGKILL);
    if (getppid() != parent)
      _exit(1);
    after_fork();
    return;
  }
  program_pid = child;
  prctl(PR_SET_CHILD_SUBREAPER, 1, 0, 0, 0);
  struct sigaction on_exit = {0};
  on_exit.sa_handler = on_child_exit;
  on_exit.sa_flags = SA_RESTART | SA_NOCLDSTOP;
  sigaction(SIGCHLD, &on_exit, NULL);
  struct sigaction pass = {0};
  pass.sa_handler = pass_signal_on;
  pass.sa_flags = SA_RESTART;
  const int passed[] = {SIGINT, SIGTERM, SIGHUP, SIGQUIT, SIGUSR1, SIGUSR2};
  for (size_t i = 0; i < sizeof passed / sizeof passed[0]; i++)
    sigaction(passed[i], &pass, NULL);
  supervise(fd);
}

// Whether the file is an ELF program with no interpreter, which no preload
// can reach; the result is 3 for a position-independent one, whose code maps
// among the libraries where the filter cannot tell it apart, and 2 for one at
// a fixed address, whose calls the filter does see.
static int find_static_elf(const char* path) {
  unsigned char head[64];
  int f = (int)syscall(SYS_openat, AT_FDCWD, path, O_RDONLY | O_CLOEXEC);
  if (f < 0)
    return 0;
  ssize_t n = pread(f, head, sizeof head, 0);
  int found = 0;
  if (n == (ssize_t)sizeof head && !memcmp(head, "\177ELF", 4) &&
      head[4] == 2) {
    uint64_t phoff;
    uint16_t type, phentsize, phnum;
    memcpy(&type, head + 16, sizeof type);
    memcpy(&phoff, head + 32, sizeof phoff);
    memcpy(&phentsize, head + 54, sizeof phentsize);
    memcpy(&phnum, head + 56, sizeof phnum);
    found = type == 3 ? 3 : 2;
    for (uint16_t i = 0; i < phnum && phentsize >= 4 && found; i++) {
      uint32_t kind;
      off_t at = (off_t)(phoff + (uint64_t)i * phentsize);
      if (pread(f, &kind, sizeof kind, at) != (ssize_t)sizeof kind || kind == 3)
        found = 0;
    }
  }
  close(f);
  return found;
}

__attribute__((constructor)) static void init(void) {
  const char* dir = getenv("TURBOSHARD_TRACE_DIR");
  if (!dir || !*dir || strlen(dir) >= sizeof out_dir)
    return;
  snprintf(out_dir, sizeof out_dir, "%s", dir);
  active = 1;
  owner_pid = getpid();
  if (!getcwd(start_dir, sizeof start_dir))
    start_dir[0] = 0;
  atexit(flush_all);
  atexit(log_loaded);
  announce();
  watch_raw_calls();
  log_loaded();
  pthread_atfork(NULL, NULL, after_fork);
}
