// LD_PRELOAD shim that records the files a task's process tree touches.
//
// The task's first process forks. The child installs a seccomp filter, which
// every program it starts inherits and none can drop, and goes on as the task.
// The parent stays behind as the filter's listener: the filter pauses each call
// that names a file, the listener logs its path and lets it go on. That covers
// static programs, libraries that make calls of their own and programs that
// drop the preload.
//
// A pause is slow, so the shim also loads into each program and wraps the calls
// that programs make most. A wrapper logs the path itself and marks its call,
// which the filter then lets through.
//
// A process that logs appends lines to $TURBOSHARD_TRACE_DIR/<pid>.log:
//   <kind> <absolute path, with \n, \r and \\ escaped>
// where kind is one of
//   o read   w write   d directory listing   i git's index opened, with the
//   directory below which tracked files are listed   s stat   a access
//   l readlink   x program started   p package manifest read by the program
//   that runs the task's script, for itself   b directory listed by esbuild
//   c the listener saw all of the task, written last
//
// Needs glibc 2.34 or later at run time and uses no newer symbol versions.
#define _GNU_SOURCE
#include <dlfcn.h>
#include <errno.h>
#include <fcntl.h>
#include <limits.h>
#include <link.h>
#include <linux/audit.h>
#include <linux/filter.h>
#include <linux/openat2.h>
#include <linux/seccomp.h>
#include <poll.h>
#include <pthread.h>
#include <signal.h>
#include <stdarg.h>
#include <stddef.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <sys/ioctl.h>
#include <sys/prctl.h>
#include <sys/socket.h>
#include <sys/stat.h>
#include <sys/syscall.h>
#include <sys/uio.h>
#include <sys/wait.h>
#include <time.h>
#include <unistd.h>

#ifndef SECCOMP_FILTER_FLAG_WAIT_KILLABLE_RECV
#define SECCOMP_FILTER_FLAG_WAIT_KILLABLE_RECV (1UL << 5)
#endif
#ifdef __x86_64__
#define FILTER_ARCH AUDIT_ARCH_X86_64
#else
#define FILTER_ARCH AUDIT_ARCH_AARCH64
#endif

// What a call holds in its sixth register, which no file call uses: the high
// half says it is the shim's, the low half what it wants of the filter.
#define MARK_OWNER 0x74757262u
#define MARK_LOGGED 0x6c6f6767u
#define MARK_PROBE 0x70726f62u
// What the listener answers a probe that names its own log directory, one of
// those from the task's first process, and one that names another directory. No
// file call fails with any of them by itself.
#define PROBE_OWN EXFULL
#define PROBE_FIRST EL3HLT
#define PROBE_OTHER EL2HLT

// Makes a call whose second argument is a path. A mark is mixed with the path's
// address and cleared right after, so that one left in the register does not
// let a later call through.
static long make_call(uint32_t mark, long n, long a1, const void* path, long a3,
                      long a4, long a5) {
  uint64_t sixth =
      mark ? (uint64_t)MARK_OWNER << 32 | (mark ^ (uint32_t)(uintptr_t)path)
           : 0;
  long result;
#ifdef __x86_64__
  register long r10 __asm__("r10") = a4;
  register long r8 __asm__("r8") = a5;
  register uint64_t r9 __asm__("r9") = sixth;
  __asm__ volatile("syscall\n\txorl %%r9d, %%r9d"
                   : "=a"(result), "+r"(r9)
                   : "a"(n), "D"(a1), "S"(path), "d"(a3), "r"(r10), "r"(r8)
                   : "rcx", "r11", "cc", "memory");
#else
  register long x8 __asm__("x8") = n;
  register long x0 __asm__("x0") = a1;
  register const void* x1 __asm__("x1") = path;
  register long x2 __asm__("x2") = a3;
  register long x3 __asm__("x3") = a4;
  register long x4 __asm__("x4") = a5;
  register uint64_t x5 __asm__("x5") = sixth;
  __asm__ volatile("svc 0\n\tmov x5, xzr"
                   : "+r"(x0), "+r"(x5)
                   : "r"(x8), "r"(x1), "r"(x2), "r"(x3), "r"(x4)
                   : "cc", "memory");
  result = x0;
#endif
  if (result < 0 && result >= -4095) {
    errno = (int)-result;
    return -1;
  }
  return result;
}

#define SET_BITS 18

static uint64_t set[1u << SET_BITS];
static pthread_mutex_t lock = PTHREAD_MUTEX_INITIALIZER;
static __thread int busy;
static char out_dir[PATH_MAX];
static char start_dir[PATH_MAX];
// Where this library was loaded from, which every program's loader opens.
static const char* own_path = "";
static int active;
// Whether this is the task's first process, whichever program it runs by now.
static int is_first;
static pid_t owner_pid;
static int out_fd = -1;
static dev_t out_dev;
static ino_t out_ino;

// The lowest descriptor the log moves to, above the numbers programs reuse.
#define LOG_FD_FLOOR 600

static int open_log(void) {
  char name[PATH_MAX + 32];
  snprintf(name, sizeof name, "%s/%d.log", out_dir, (int)getpid());
  return (int)make_call(MARK_LOGGED, SYS_openat, AT_FDCWD, name,
                        O_WRONLY | O_CREAT | O_APPEND | O_CLOEXEC, 0644, 0);
}

// Whether the kept descriptor still refers to this process's log. A program
// that closes every inherited descriptor frees the number for its own files.
static int is_log_kept(void) {
  struct stat now;
  return out_fd >= 0 && syscall(SYS_fstat, out_fd, &now) == 0 &&
         now.st_dev == out_dev && now.st_ino == out_ino;
}

// Opens the log and keeps it on a high descriptor, or -1.
static int keep_log(void) {
  int low = open_log();
  if (low < 0)
    return -1;
  int high = fcntl(low, F_DUPFD_CLOEXEC, LOG_FD_FLOOR);
  syscall(SYS_close, low);
  struct stat opened;
  if (high < 0 || syscall(SYS_fstat, high, &opened) != 0)
    return -1;
  out_dev = opened.st_dev;
  out_ino = opened.st_ino;
  return high;
}

// Writes the line at once, since a process that gets killed writes no more. The
// process keeps its log open on a high descriptor and checks it before each
// write, reopening it when a program closed or reused the number. A vfork or
// clone child shares this memory, so it opens a file of its own for each line
// and leaves the kept descriptor alone.
// Returns whether the whole line was written.
static int write_line(const char* line, size_t length) {
  int borrowed = getpid() != owner_pid;
  if (!borrowed && !is_log_kept())
    out_fd = keep_log();
  int fd = borrowed ? open_log() : out_fd;
  size_t off = 0;
  while (fd >= 0 && off < length) {
    ssize_t n = (ssize_t)syscall(SYS_write, fd, line + off, length - off);
    if (n <= 0)
      break;
    off += (size_t)n;
  }
  if (borrowed && fd >= 0)
    syscall(SYS_close, fd);
  return off == length;
}

// Runs in a forked child before its program goes on, so the parent's log
// descriptor is still the shim's own to close.
static void after_fork(void) {
  pthread_mutex_init(&lock, NULL);
  if (is_log_kept())
    syscall(SYS_close, out_fd);
  out_fd = -1;
  owner_pid = getpid();
  is_first = 0;
}

static uint64_t hash(char kind, const char* s) {
  uint64_t h = 1469598103934665603ull ^ (uint64_t)kind;
  for (; *s; s++) h = (h ^ (uint8_t)*s) * 1099511628211ull;
  return h | 1;
}

// Finds where the set of logged lines holds this hash or has room for it, or
// returns null when the lines near it fill the set.
static uint64_t* find_slot(uint64_t h) {
  size_t i = h & ((1u << SET_BITS) - 1);
  for (size_t probes = 0; probes < 64; probes++) {
    if (set[i] == h || !set[i])
      return &set[i];
    i = (i + 1) & ((1u << SET_BITS) - 1);
  }
  return NULL;
}

// Adds one line, unless the process already logged the same or the path is this
// library's, which is no input of the task. Returns whether the log holds all
// that it has to.
static int emit(char kind, const char* full) {
  static char line[PATH_MAX * 4 + 4];
  if (strcmp(full, own_path) == 0)
    return 1;
  pthread_mutex_lock(&lock);
  uint64_t h = hash(kind, full);
  uint64_t* slot = find_slot(h);
  int logged = slot && *slot == h;
  if (!logged) {
    size_t used = 0;
    line[used++] = kind;
    line[used++] = ' ';
    // A name may hold a newline, which would split the line, so it is escaped.
    for (const char* at = full; *at && used < sizeof line - 3; at++) {
      char c = *at;
      if (c == '\n' || c == '\r' || c == '\\') {
        line[used++] = '\\';
        c = c == '\n' ? 'n' : c == '\r' ? 'r' : '\\';
      }
      line[used++] = c;
    }
    line[used++] = '\n';
    logged = write_line(line, used);
    active &= logged; /* half a line may be there, so the listener takes over */
    if (logged && slot)
      *slot = h;
  }
  pthread_mutex_unlock(&lock);
  return logged;
}

// Whether the path that an argument of `git ls-files` names may lie outside the
// directory git runs in.
static int leads_out(const char* argument) {
  int magic = argument[0] == ':';
  return argument[0] == '/' || strstr(argument, "..") ||
         (magic && (argument[1] != '(' || strstr(argument, "top")));
}

// Whether this program is a `git ls-files` that lists only what lies below the
// directory it started in.
static int is_local_listing(void) {
  static char arguments[1 << 16];
  int fd = (int)make_call(MARK_LOGGED, SYS_openat, AT_FDCWD,
                          "/proc/self/cmdline", O_RDONLY | O_CLOEXEC, 0, 0);
  ssize_t n = syscall(SYS_read, fd, arguments, sizeof arguments - 1);
  syscall(SYS_close, fd);
  if (n <= 0 || n == sizeof arguments - 1)
    return 0;
  const char *end = arguments + n, *at = arguments;
  arguments[n] = 0;
  const char* name = strrchr(at, '/');
  if (strcmp(name ? name + 1 : at, "git") != 0)
    return 0;
  at += strlen(at) + 1;
  if (at >= end || strcmp(at, "ls-files") != 0)
    return 0;
  for (at += strlen(at) + 1; at < end; at += strlen(at) + 1)
    if (leads_out(at))
      return 0;
  return 1;
}

// Logs the directory below which a program that opens the index of a git
// repository may list tracked files: `from` for a listing that stays below it,
// or the whole repository.
static int log_index(const char* full, const char* from) {
  static const char index[] = "/.git/index";
  size_t length = strlen(full), tail = sizeof index - 1;
  if (length <= tail || strcmp(full + length - tail, index) != 0)
    return 1;
  char top[PATH_MAX * 2];
  size_t kept = length - tail;
  memcpy(top, full, kept);
  top[kept] = 0;
  int inside = strncmp(from, top, kept) == 0 &&
               (from[kept] == '/' || from[kept] == 0) && is_local_listing();
  return emit('i', inside ? from : top);
}

// Writes the absolute path of `path` below the open directory, or below the
// working directory; returns 0 when the directory has no readable name.
static int join_own(int dirfd, const char* path, char* full, size_t size) {
  char link[64], base[PATH_MAX];
  if (path[0] == '/')
    return snprintf(full, size, "%s", path) > 0;
  snprintf(link, sizeof link, "/proc/self/fd/%d", dirfd);
  long n = dirfd == AT_FDCWD
               ? syscall(SYS_getcwd, base, sizeof base) - 1
               : make_call(MARK_LOGGED, SYS_readlinkat, AT_FDCWD, link,
                           (long)base, sizeof base - 1, 0);
  if (n <= 0)
    return 0;
  base[n] = 0;
  return snprintf(full, size, "%s/%s", base, path) > 0;
}

// Whether the path may run through a link that each process sees differently,
// such as /proc/self/cwd, which the listener follows.
static int is_process_path(const char* full) {
  return strncmp(full, "/proc/", 6) == 0 || strncmp(full, "/dev/fd/", 8) == 0;
}

// Whether the path names a package manifest.
static int is_manifest(const char* full) {
  const char* name = strrchr(full, '/');
  return name && strcmp(name, "/package.json") == 0;
}

// Logs the path that a call is about to touch, and returns the mark for the
// call: none when it was not logged, so that the filter sees it. The listener
// tells for whom the task's first process reads a manifest.
static uint32_t log_path(char kind, int dirfd, const char* path) {
  if (!active || !path || busy)
    return 0;
  if (!path[0])
    return MARK_LOGGED; /* asks about a descriptor, whose open was logged */
  int saved = errno;
  char full[PATH_MAX * 2];
  busy = 1;
  int logged = join_own(dirfd, path, full, sizeof full) &&
               !is_process_path(full) && !(is_first && is_manifest(full)) &&
               emit(kind, full) &&
               (kind != 'o' || log_index(full, start_dir));
  busy = 0;
  errno = saved;
  return logged ? MARK_LOGGED : 0;
}

static char open_kind(uint64_t flags) {
  if (flags & (O_WRONLY | O_RDWR | O_CREAT | O_TRUNC))
    return 'w';
  return (flags & O_DIRECTORY) ? 'd' : 'o';
}

static int open_file(int d, const char* p, int flags, mode_t mode) {
  uint32_t mark = log_path(open_kind((uint64_t)flags), d, p);
  return (int)make_call(mark, SYS_openat, d, p, flags, mode, 0);
}

static int stat_file(int d, const char* p, void* s, int flags) {
  uint32_t mark = log_path('s', d, p);
  return (int)make_call(mark, SYS_newfstatat, d, p, (long)s, flags, 0);
}

// Reads the mode that follows the flags of an open, and makes the call.
#define OPEN_WITH_MODE(d, p, flags)  \
  va_list rest;                      \
  va_start(rest, flags);             \
  mode_t mode = va_arg(rest, mode_t); \
  va_end(rest);                      \
  return open_file(d, p, flags, mode)

int open(const char* p, int flags, ...) {
  OPEN_WITH_MODE(AT_FDCWD, p, flags);
}
int open64(const char* p, int flags, ...) {
  OPEN_WITH_MODE(AT_FDCWD, p, flags);
}
int openat(int d, const char* p, int flags, ...) {
  OPEN_WITH_MODE(d, p, flags);
}
int openat64(int d, const char* p, int flags, ...) {
  OPEN_WITH_MODE(d, p, flags);
}
// Fortified callers reach open through these, which skip the plain symbols.
int __open_2(const char* p, int flags) {
  return open_file(AT_FDCWD, p, flags, 0);
}
int __open64_2(const char* p, int flags) {
  return open_file(AT_FDCWD, p, flags, 0);
}
int __openat_2(int d, const char* p, int flags) {
  return open_file(d, p, flags, 0);
}
int __openat64_2(int d, const char* p, int flags) {
  return open_file(d, p, flags, 0);
}

int stat(const char* p, struct stat* s) {
  return stat_file(AT_FDCWD, p, s, 0);
}
int stat64(const char* p, struct stat64* s) {
  return stat_file(AT_FDCWD, p, s, 0);
}
int lstat(const char* p, struct stat* s) {
  return stat_file(AT_FDCWD, p, s, AT_SYMLINK_NOFOLLOW);
}
int lstat64(const char* p, struct stat64* s) {
  return stat_file(AT_FDCWD, p, s, AT_SYMLINK_NOFOLLOW);
}
int fstatat(int d, const char* p, struct stat* s, int flags) {
  return stat_file(d, p, s, flags);
}
int fstatat64(int d, const char* p, struct stat64* s, int flags) {
  return stat_file(d, p, s, flags);
}
// glibc asks for these by an empty path, which the filter would pause.
int fstat(int fd, struct stat* s) {
  return (int)syscall(SYS_fstat, fd, s);
}
int fstat64(int fd, struct stat64* s) {
  return (int)syscall(SYS_fstat, fd, s);
}
int statx(int d, const char* p, int flags, unsigned mask, struct statx* s) {
  uint32_t mark = log_path('s', d, p);
  return (int)make_call(mark, SYS_statx, d, p, flags, mask, (long)s);
}
int access(const char* p, int mode) {
  uint32_t mark = log_path('a', AT_FDCWD, p);
  return (int)make_call(mark, SYS_faccessat, AT_FDCWD, p, mode, 0, 0);
}
ssize_t readlink(const char* p, char* b, size_t n) {
  uint32_t mark = log_path('l', AT_FDCWD, p);
  return make_call(mark, SYS_readlinkat, AT_FDCWD, p, (long)b, (long)n, 0);
}
ssize_t readlinkat(int d, const char* p, char* b, size_t n) {
  uint32_t mark = log_path('l', d, p);
  return make_call(mark, SYS_readlinkat, d, p, (long)b, (long)n, 0);
}

// Logs the file call that `syscall` is about to make by its number, if it is
// one that programs make often, and returns the mark for it.
static uint32_t log_numbered(long n, long a1, long a2, long a3) {
  if (n == SYS_statx || n == SYS_newfstatat)
    return log_path('s', (int)a1, (const char*)a2);
  if (n == SYS_openat)
    return log_path(open_kind((uint64_t)a3), (int)a1, (const char*)a2);
  return 0;
}

// libuv calls statx and a few others through syscall(2) directly.
long syscall(long n, ...) {
  static long (*real_syscall)(long, ...);
  if (!real_syscall)
    real_syscall = (long (*)(long, ...))dlsym(RTLD_NEXT, "syscall");
  va_list ap;
  va_start(ap, n);
  long a1 = va_arg(ap, long), a2 = va_arg(ap, long), a3 = va_arg(ap, long),
       a4 = va_arg(ap, long), a5 = va_arg(ap, long), a6 = va_arg(ap, long);
  va_end(ap);
  uint32_t mark = log_numbered(n, a1, a2, a3);
  return mark ? make_call(mark, n, a1, (const void*)a2, a3, a4, a5)
              : real_syscall(n, a1, a2, a3, a4, a5, a6);
}

// How a file call names its path: the arguments that hold the directory's
// descriptor and the path, or -1 for the working directory and for no path. A
// call that names two paths has two rows. The kind is 'O' or 'H' for an open,
// whose flags are its third argument or what that points to, and 'U' for a call
// after which a path may lead elsewhere than it does for the listener, or that
// names its file in a way the listener cannot follow.
static const struct file_call {
  int number;
  int8_t directory, path;
  char kind;
} file_calls[] = {
    {SYS_openat, 0, 1, 'O'},
    {SYS_openat2, 0, 1, 'H'},
    {SYS_statx, 0, 1, 's'},
    {SYS_newfstatat, 0, 1, 's'},
    {SYS_faccessat, 0, 1, 'a'},
    {SYS_faccessat2, 0, 1, 'a'},
    {SYS_readlinkat, 0, 1, 'l'},
    {SYS_getdents64, 0, -1, 'd'},
    {SYS_execve, -1, 0, 'x'},
    {SYS_execveat, 0, 1, 'x'},
    {SYS_chdir, -1, 0, 's'},
    {SYS_statfs, -1, 0, 's'},
    {SYS_inotify_add_watch, -1, 1, 's'},
    {SYS_name_to_handle_at, 0, 1, 's'},
    {SYS_open_tree, 0, 1, 's'},
    {SYS_chroot, -1, -1, 'U'},
    {SYS_pivot_root, -1, -1, 'U'},
    {SYS_mount, -1, -1, 'U'},
    {SYS_move_mount, -1, -1, 'U'},
    {SYS_setns, -1, -1, 'U'},
    {SYS_open_by_handle_at, -1, -1, 'U'},
    /* a file the task renames into place or touches is not an input that
       changed under it, so calls that change a path count as writes */
    {SYS_renameat, 0, 1, 'w'},
    {SYS_renameat, 2, 3, 'w'},
    {SYS_renameat2, 0, 1, 'w'},
    {SYS_renameat2, 2, 3, 'w'},
    {SYS_unlinkat, 0, 1, 'w'},
    {SYS_truncate, -1, 0, 'w'},
    {SYS_linkat, 0, 1, 'o'},
    {SYS_linkat, 2, 3, 'w'},
    {SYS_symlinkat, 1, 2, 'w'},
    {SYS_fchmodat, 0, 1, 'w'},
    {SYS_utimensat, 0, 1, 'w'},
#ifdef SYS_fchmodat2
    {SYS_fchmodat2, 0, 1, 'w'},
#endif
#ifdef SYS_open
    {SYS_open, -1, 0, 'P'},
    {SYS_creat, -1, 0, 'w'},
    {SYS_stat, -1, 0, 's'},
    {SYS_lstat, -1, 0, 's'},
    {SYS_access, -1, 0, 'a'},
    {SYS_readlink, -1, 0, 'l'},
    {SYS_getdents, 0, -1, 'd'},
    {SYS_rename, -1, 0, 'w'},
    {SYS_rename, -1, 1, 'w'},
    {SYS_unlink, -1, 0, 'w'},
    {SYS_link, -1, 0, 'o'},
    {SYS_link, -1, 1, 'w'},
    {SYS_symlink, -1, 1, 'w'},
    {SYS_chmod, -1, 0, 'w'},
    {SYS_utime, -1, 0, 'w'},
    {SYS_utimes, -1, 0, 'w'},
    {SYS_futimesat, 0, 1, 'w'},
#endif
};
#define FILE_CALLS (sizeof file_calls / sizeof file_calls[0])

// Reads the program's memory up to the end of the page, then on into the next
// one, which may not exist. Returns how much could be read.
static size_t read_remote(pid_t pid, uint64_t at, void* out, size_t size) {
  size_t first = 4096 - at % 4096;
  first = first < size ? first : size;
  struct iovec into = {out, size};
  struct iovec from[2] = {{(void*)(uintptr_t)at, first},
                          {(void*)(uintptr_t)(at + first), size - first}};
  ssize_t n = process_vm_readv(pid, &into, 1, from, first < size ? 2 : 1, 0);
  return n > 0 ? (size_t)n : 0;
}

// Reads where a link of the process leads, below /proc.
static int read_proc_link(pid_t pid, const char* name, char* out, size_t size) {
  char link[64];
  snprintf(link, sizeof link, "/proc/%d/%s", (int)pid, name);
  ssize_t n = readlink(link, out, size - 1);
  out[n > 0 ? n : 0] = 0;
  return n > 0;
}

// Reads where an open descriptor of the process leads, or its working directory
// for the row's -1 and for AT_FDCWD.
static int read_directory(const struct seccomp_notif* req, int8_t argument,
                          char* out, size_t size) {
  char name[32] = "cwd";
  int fd = argument < 0 ? AT_FDCWD : (int)req->data.args[argument];
  if (fd != AT_FDCWD)
    snprintf(name, sizeof name, "fd/%d", fd);
  return read_proc_link((pid_t)req->pid, name, out, size);
}

// Finds where the name of a process's own link ends: cwd, root or fd/<number>,
// or returns 0 when `name` begins with none of them.
static size_t measure_link(const char* name) {
  size_t digits =
      strncmp(name, "fd/", 3) == 0 ? strspn(name + 3, "0123456789") : 0;
  size_t length = strncmp(name, "cwd", 3) == 0    ? 3
                  : strncmp(name, "root", 4) == 0 ? 4
                  : digits > 0                    ? 3 + digits
                                                  : 0;
  return name[length] == '/' || name[length] == 0 ? length : 0;
}

// Rewrites a path through a process's own link, such as /proc/self/cwd/x or
// /dev/fd/3/x, to where that leads for `pid`. A link that is not there, such as
// a closed descriptor's, leaves the path as it is. Returns 0 when the link
// cannot be read.
static int follow_own_link(pid_t pid, char* full, size_t size) {
  const char* name = NULL;
  if (strncmp(full, "/dev/fd/", 8) == 0)
    name = full + 5;
  else if (strncmp(full, "/proc/self/", 11) == 0)
    name = full + 11;
  else if (strncmp(full, "/proc/thread-self/", 18) == 0)
    name = full + 18;
  else if (strncmp(full, "/proc/", 6) == 0) {
    const char* at = full + 6;
    unsigned other = 0; /* no strtol, which would need a newer glibc */
    for (; *at >= '0' && *at <= '9'; at++) other = other * 10 + (*at - '0');
    name = other > 0 && *at == '/' ? at + 1 : NULL;
    pid = name ? (pid_t)other : pid;
  }
  size_t length = name ? measure_link(name) : 0;
  if (length == 0)
    return 1;
  char link[32], base[PATH_MAX], rest[PATH_MAX * 2];
  snprintf(link, sizeof link, "%.*s", (int)length, name);
  snprintf(rest, sizeof rest, "%s", name + length);
  if (!read_proc_link(pid, link, base, sizeof base))
    return errno == ENOENT;
  if (base[0] != '/') /* a pipe or a socket */
    return 1;
  return snprintf(full, size, "%s%s", base, rest) < (int)size;
}

// Writes the absolute path that a row of the call names. Returns 1, or 0 for a
// call that names none since it asks about an open descriptor, and -1 when the
// path cannot be read.
static int find_path(const struct seccomp_notif* req,
                     const struct file_call* row, char* full, size_t size) {
  char path[PATH_MAX + 1], base[PATH_MAX];
  if (row->path < 0)
    return read_directory(req, row->directory, full, size) ? 1 : -1;
  uint64_t at = req->data.args[row->path];
  if (at == 0)
    return 0;
  size_t n = read_remote((pid_t)req->pid, at, path, sizeof path - 1);
  path[n] = 0;
  if (n == 0)
    return -1;
  if (path[0] == 0 && row->kind == 'x') /* starts an open descriptor */
    return read_directory(req, row->directory, full, size) ? 1 : -1;
  if (path[0] == 0)
    return 0;
  base[0] = 0;
  if (path[0] != '/' &&
      !read_directory(req, row->directory, base, sizeof base))
    return -1;
  snprintf(full, size, "%s%s%s", base, path[0] == '/' ? "" : "/", path);
  return follow_own_link((pid_t)req->pid, full, size) ? 1 : -1;
}

static char find_kind(const struct seccomp_notif* req,
                      const struct file_call* row) {
  if (row->kind == 'O')
    return open_kind(req->data.args[2]);
  if (row->kind == 'P')
    return open_kind(req->data.args[1]);
  if (row->kind == 'H') {
    struct open_how how = {0};
    read_remote((pid_t)req->pid, req->data.args[2], &how, sizeof how);
    return how.resolve & RESOLVE_IN_ROOT ? 'U' : open_kind(how.flags);
  }
  return row->kind;
}

// How many scripts the kernel follows from one to the next.
#define SCRIPT_DEPTH 5

// Whether something happened that the log does not hold.
static int missed;

// Logs what the listener saw.
static void record_seen(char kind, const char* full) {
  if (!emit(kind, full))
    missed = 1;
}

static pid_t program_pid;
// The name of the program that runs the task's script, such as pnpm, or null
// when what that program reads counts like any other read.
static const char* runner;
// Whether the task's first process has opened a manifest, and what has started
// in its place since.
static int opened_manifest;
static enum { NOTHING, ANOTHER, AFTER_RUNNER } replaced;

// Whether the call comes from a thread of the task's first process.
static int is_first_call(const struct seccomp_notif* req) {
  char thread[64];
  snprintf(thread, sizeof thread, "/proc/%d/task/%d", (int)program_pid,
           (int)req->pid);
  return access(thread, F_OK) == 0;
}

// Reads the path of the program that a process runs and returns its name, empty
// when it cannot be read.
static const char* read_program(pid_t pid, char* out, size_t size) {
  int found = read_proc_link(pid, "exe", out, size);
  const char* name = found ? strrchr(out, '/') : NULL;
  return name ? name + 1 : "";
}

// Whether the first process runs a program whose name begins with the runner's.
static int is_named_runner(void) {
  char program[PATH_MAX];
  const char* name = read_program(program_pid, program, sizeof program);
  return strncmp(name, runner, strlen(runner)) == 0;
}

// Returns 'b' for a directory that esbuild lists, and `kind` for any other
// call.
static char tell_bundler(const struct seccomp_notif* req, char kind) {
  char program[PATH_MAX];
  if (kind != 'd')
    return kind;
  const char* name = read_program((pid_t)req->pid, program, sizeof program);
  return strcmp(name, "esbuild") == 0 ? 'b' : kind;
}

// Returns 'p' for a manifest that the runner opens for itself, and `kind` for
// any other call. The runner is what the task started. That may be a launcher
// which opens a manifest to pick a version and then starts the real runner in
// its place, maybe through a shell, so of the programs that follow only one
// with the runner's name is the runner, until that starts another.
static char tell_runner(const struct seccomp_notif* req, char kind,
                        const char* full) {
  int reads = strchr("osal", kind) && is_manifest(full);
  if (!runner || !(reads || kind == 'x') || !is_first_call(req))
    return kind;
  if (kind == 'x' && opened_manifest && replaced != AFTER_RUNNER)
    replaced = is_named_runner() ? AFTER_RUNNER : ANOTHER;
  if (!reads)
    return kind;
  opened_manifest = 1;
  int is_runner =
      replaced == NOTHING || (replaced == ANOTHER && is_named_runner());
  return is_runner ? 'p' : kind;
}

// Logs the interpreter that the first line of a script names, which the kernel
// opens by itself, and the interpreter of that one.
static void log_interpreter(const char* script, int depth) {
  char head[512]; /* the kernel reads 256 bytes */
  int fd = open(script, O_RDONLY | O_CLOEXEC);
  if (fd < 0) {
    missed |= errno != ENOENT && errno != ENOTDIR; /* else nothing starts */
    return;
  }
  ssize_t n = pread(fd, head, sizeof head - 1, 0);
  close(fd);
  if (n < 3 || head[0] != '#' || head[1] != '!')
    return;
  head[n] = 0;
  char* name = head + 2 + strspn(head + 2, " \t");
  name[strcspn(name, " \t\n")] = 0;
  if (name[0] != '/' || depth == 0) {
    missed = 1;
    return;
  }
  record_seen('o', name);
  log_interpreter(name, depth - 1);
}

// Logs the path that one row of the paused call names.
static void log_row(const struct seccomp_notif* req,
                    const struct file_call* row) {
  char full[PATH_MAX * 2];
  char kind = find_kind(req, row);
  int found = find_path(req, row, full, sizeof full);
  if (found < 0 || kind == 'U') {
    missed = 1;
    return;
  }
  if (found == 0)
    return;
  record_seen(tell_bundler(req, tell_runner(req, kind, full)), full);
  if (kind == 'o' && !log_index(full, ""))
    missed = 1;
  if (kind == 'x')
    log_interpreter(full, SCRIPT_DEPTH);
}

// Logs every path that a paused call names. A call that no row describes comes
// from a program of another architecture.
static void log_call(const struct seccomp_notif* req) {
  int known = 0;
  for (size_t i = 0; i < FILE_CALLS && req->data.arch == FILTER_ARCH; i++)
    if (file_calls[i].number == req->data.nr) {
      log_row(req, &file_calls[i]);
      known = 1;
    }
  missed |= !known;
}

// The buffers for a paused call, as large as the kernel wants them.
struct exchange {
  struct seccomp_notif_sizes sizes;
  struct seccomp_notif* req;
  struct seccomp_notif_resp* resp;
};

static struct exchange open_exchange(void) {
  struct exchange with;
  syscall(SYS_seccomp, SECCOMP_GET_NOTIF_SIZES, 0, &with.sizes);
  with.req = calloc(1, with.sizes.seccomp_notif);
  with.resp = calloc(1, with.sizes.seccomp_notif_resp);
  return with;
}

// Returns the error that answers a probe, or 0 for any other call.
static int answer_probe(const struct seccomp_notif* req) {
  uint64_t sixth = req->data.args[5];
  uint32_t mark = (uint32_t)sixth ^ (uint32_t)req->data.args[1];
  char dir[PATH_MAX + 1];
  if (sixth >> 32 != MARK_OWNER || mark != MARK_PROBE)
    return 0;
  dir[read_remote((pid_t)req->pid, req->data.args[1], dir, PATH_MAX)] = 0;
  if (strcmp(dir, out_dir) != 0)
    return PROBE_OTHER;
  return is_first_call(req) ? PROBE_FIRST : PROBE_OWN;
}

// Takes the next call that the filter paused. Answers a probe, and lets any
// other call go on, logged if `logs` says so.
static void serve_one(int fd, const struct exchange* with, int logs) {
  memset(with->req, 0, with->sizes.seccomp_notif);
  if (ioctl(fd, SECCOMP_IOCTL_NOTIF_RECV, with->req) < 0)
    return;
  int probe = answer_probe(with->req);
  if (logs && !probe)
    log_call(with->req);
  memset(with->resp, 0, with->sizes.seccomp_notif_resp);
  with->resp->id = with->req->id;
  with->resp->error = -probe;
  with->resp->flags = probe ? 0 : SECCOMP_USER_NOTIF_FLAG_CONTINUE;
  ioctl(fd, SECCOMP_IOCTL_NOTIF_SEND, with->resp);
}

static int wake_pipe[2];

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
static int is_outlived(int fd, const struct exchange* with) {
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
      serve_one(fd, with, 1);
  }
}

// Leaves a process behind that lets the calls of what still runs go on, until
// none of it is left: without a listener the kernel would refuse them all.
static void leave_answering(int fd, const struct exchange* with) {
  if (fd < 0 || fork() != 0)
    return;
  setsid();
  dup2(fd, 0);
  syscall(SYS_close_range, 1u, ~0u, 0u);
  struct pollfd waiting = {0, POLLIN, 0};
  while (poll(&waiting, 1, -1) > 0 || errno == EINTR) {
    if (waiting.revents & POLLIN)
      serve_one(0, with, 0);
    else if (waiting.revents)
      break;
  }
  _exit(0);
}

// Serves the listener until the program has ended; never returns.
static void supervise(int fd) {
  struct exchange with = open_exchange();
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
      serve_one(fd, &with, 1);
    else if (waiting[0].revents & POLLHUP)
      waiting[0].fd = -1; /* everything ended, and its exit is on its way */
  }
  int outlived = is_outlived(fd, &with);
  if (fd >= 0 && !outlived && !missed)
    emit('c', "/");
  if (outlived)
    leave_answering(fd, &with);
  finish_like(status < 0 ? 0 : status);
}

#define STATEMENT(code, k) (struct sock_filter) BPF_STMT(code, k)
#define JUMP(test, k, yes, no) \
  (struct sock_filter) BPF_JUMP(BPF_JMP | (test), k, yes, no)
#define LOAD(field) \
  STATEMENT(BPF_LD | BPF_W | BPF_ABS, offsetof(struct seccomp_data, field))
#define ANSWER(action) STATEMENT(BPF_RET | BPF_K, action)

// Installs the filter and returns its listener, or -1. A program of another
// architecture, or of x86-64's 32-bit form, has every call paused.
static int install_filter(void) {
  enum { HEAD = 8, TAIL = 10 };
  struct sock_filter c[HEAD + FILE_CALLS + TAIL];
  size_t n = 0;
  c[n++] = LOAD(arch);
  c[n++] = JUMP(BPF_JEQ | BPF_K, FILTER_ARCH, 1, 0);
  c[n++] = ANSWER(SECCOMP_RET_USER_NOTIF);
  c[n++] = LOAD(nr);
  c[n++] = JUMP(BPF_JGE | BPF_K, 0x40000000u, 0, 1);
  c[n++] = ANSWER(SECCOMP_RET_USER_NOTIF);
  /* a ring would take file calls that no filter sees */
  c[n++] = JUMP(BPF_JEQ | BPF_K, SYS_io_uring_setup, 0, 1);
  c[n++] = ANSWER(SECCOMP_RET_ERRNO | ENOSYS);
  for (size_t i = 0; i < FILE_CALLS; i++)
    c[n++] = JUMP(BPF_JEQ | BPF_K, (uint32_t)file_calls[i].number,
                  (uint8_t)(FILE_CALLS - i), 0);
  c[n++] = ANSWER(SECCOMP_RET_ALLOW);
  c[n++] = STATEMENT(BPF_LD | BPF_W | BPF_ABS,
                     offsetof(struct seccomp_data, args[5]) + 4);
  c[n++] = JUMP(BPF_JEQ | BPF_K, MARK_OWNER, 0, 6);
  c[n++] = LOAD(args[1]);
  c[n++] = STATEMENT(BPF_MISC | BPF_TAX, 0);
  c[n++] = LOAD(args[5]);
  c[n++] = STATEMENT(BPF_ALU | BPF_XOR | BPF_X, 0);
  c[n++] = JUMP(BPF_JEQ | BPF_K, MARK_LOGGED, 0, 1);
  c[n++] = ANSWER(SECCOMP_RET_ALLOW);
  c[n++] = ANSWER(SECCOMP_RET_USER_NOTIF);
  struct sock_fprog program = {(unsigned short)n, c};
  if (prctl(PR_SET_NO_NEW_PRIVS, 1, 0, 0, 0))
    return -1;
  unsigned long flags = SECCOMP_FILTER_FLAG_NEW_LISTENER;
  /* a signal then waits for a paused call, where the kernel can do that */
  long fd = syscall(SYS_seccomp, SECCOMP_SET_MODE_FILTER,
                    flags | SECCOMP_FILTER_FLAG_WAIT_KILLABLE_RECV, &program);
  if (fd < 0 && errno == EINVAL)
    fd = syscall(SYS_seccomp, SECCOMP_SET_MODE_FILTER, flags, &program);
  return (int)fd;
}

// The message that hands a descriptor to the process at a socket's other end.
struct handover {
  char byte;
  struct iovec data;
  union {
    char bytes[CMSG_SPACE(sizeof(int))];
    struct cmsghdr align;
  } control;
  struct msghdr message;
};

static struct msghdr* open_handover(struct handover* with) {
  memset(with, 0, sizeof *with);
  with->data = (struct iovec){&with->byte, 1};
  with->message.msg_iov = &with->data;
  with->message.msg_iovlen = 1;
  with->message.msg_control = with->control.bytes;
  with->message.msg_controllen = sizeof with->control.bytes;
  return &with->message;
}

static int send_descriptor(int socket, int fd) {
  struct handover with;
  struct msghdr* message = open_handover(&with);
  struct cmsghdr* header = CMSG_FIRSTHDR(message);
  header->cmsg_level = SOL_SOCKET;
  header->cmsg_type = SCM_RIGHTS;
  header->cmsg_len = CMSG_LEN(sizeof fd);
  memcpy(CMSG_DATA(header), &fd, sizeof fd);
  return sendmsg(socket, message, MSG_NOSIGNAL) == 1;
}

// Receives the descriptor, or -1 when the other end closed without one.
static int receive_descriptor(int socket) {
  struct handover with;
  struct msghdr* message = open_handover(&with);
  ssize_t n;
  do
    n = recvmsg(socket, message, MSG_CMSG_CLOEXEC);
  while (n < 0 && errno == EINTR);
  struct cmsghdr* header = n == 1 ? CMSG_FIRSTHDR(message) : NULL;
  int fd = -1;
  if (header && header->cmsg_type == SCM_RIGHTS)
    memcpy(&fd, CMSG_DATA(header), sizeof fd);
  return fd;
}

// Goes on as the task's program, below the filter.
static void become_program(int socket) {
  int fd = install_filter();
  if (fd >= 0 && !send_descriptor(socket, fd))
    _exit(1); /* nobody would ever answer a paused call */
  if (fd >= 0)
    close(fd);
  close(socket);
}

// Finds the runner whose own manifest reads are told apart. One that compares
// the installed packages with the manifests before it runs a script uses all of
// a manifest, so its reads count like any other.
static const char* find_runner(void) {
  const char* verifies = getenv("pnpm_config_verify_deps_before_run");
  int uses_all = !verifies || strcmp(verifies, "false") != 0;
  return uses_all ? NULL : getenv("TURBOSHARD_TRACE_RUNNER");
}

// Stays behind as the listener of the program; never returns.
static void become_listener(int socket) {
  busy = 1;
  runner = find_runner();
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
  supervise(receive_descriptor(socket));
}

// Splits the task's first process in two. The listener has to be an ancestor of
// every process it reads, or Yama refuses to show it their memory.
static void watch_tree(void) {
  int pair[2];
  if (socketpair(AF_UNIX, SOCK_STREAM | SOCK_CLOEXEC, 0, pair) != 0 ||
      pipe2(wake_pipe, O_CLOEXEC | O_NONBLOCK) != 0)
    return;
  pid_t parent = getpid();
  program_pid = fork();
  if (program_pid < 0)
    return;
  if (program_pid > 0) {
    close(pair[1]);
    become_listener(pair[0]);
  }
  close(pair[0]);
  close(wake_pipe[0]);
  close(wake_pipe[1]);
  prctl(PR_SET_PDEATHSIG, SIGKILL);
  if (getppid() != parent)
    _exit(1);
  after_fork();
  is_first = 1;
  become_program(pair[1]);
}

// Asks who watches this process: PROBE_OWN or PROBE_FIRST for a listener with
// the same log directory, PROBE_OTHER for one with another, and anything else
// for none.
static int find_watcher(void) {
  long done = make_call(MARK_PROBE, SYS_faccessat, AT_FDCWD, out_dir, 0, 0, 0);
  return done < 0 ? errno : 0;
}

// Logs a library that the first process loaded before there was a filter.
static int log_object(struct dl_phdr_info* info, size_t size, void* unused) {
  (void)size;
  (void)unused;
  const char* name = info->dlpi_name;
  if (name && strchr(name, '/'))
    log_path('o', AT_FDCWD, name);
  return 0;
}

__attribute__((constructor)) static void init(void) {
  const char* dir = getenv("TURBOSHARD_TRACE_DIR");
  if (!dir || !*dir || strlen(dir) >= sizeof out_dir)
    return;
  snprintf(out_dir, sizeof out_dir, "%s", dir);
  owner_pid = getpid();
  if (!getcwd(start_dir, sizeof start_dir))
    start_dir[0] = 0;
  int saved = errno;
  Dl_info own;
  if (dladdr((void*)log_object, &own) && own.dli_fname)
    own_path = own.dli_fname;
  int watcher = find_watcher();
  /* the listener of another trace has to see every call for itself */
  active = watcher != PROBE_OTHER;
  is_first = watcher == PROBE_FIRST;
  if (active && watcher != PROBE_OWN && !is_first) {
    watch_tree();
    dl_iterate_phdr(log_object, NULL);
  }
  pthread_atfork(NULL, NULL, after_fork);
  errno = saved;
}
