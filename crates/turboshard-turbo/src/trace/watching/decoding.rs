//! Reads a paused call's path from its caller's memory and sorts the call.

use std::fs::File;
use std::os::unix::fs::FileExt as _;
use std::path::Path;

use turborepo_process::{Notification, Syscall};

use crate::trace::access::{AccessKind, FileStamp, Probe};
use crate::trace::finish::list_names;

/// The value of `AT_FDCWD`, which makes a relative path start at the working
/// directory.
const AT_FDCWD: i32 = -100;
/// The open flags that make an open a write: the access mode, `O_CREAT`,
/// `O_TRUNC` and `O_APPEND`.
const WRITE_FLAGS: u64 = 0o3 | 0o100 | 0o1000 | 0o2000;
/// The longest path the kernel takes.
const PATH_LIMIT: usize = 4096;
/// How many bytes to read from the caller's memory at a time.
const CHUNK_LIMIT: usize = 512;
/// The size of a page, which a read must not cross into an unmapped one.
const PAGE_SIZE: u64 = 4096;

/// A paused call, decoded.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct DecodedCall {
    /// The absolute path the call touches, not yet normalised.
    pub(super) path: String,
    /// How the call touches it.
    pub(super) kind: AccessKind,
}

/// Why a paused call has no decoded form.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum DecodeFailure {
    /// The call is not one that touches a path of the file system.
    Unwatched,
    /// The call's path could not be read.
    Unreadable,
}

/// Where a call keeps its path, its directory descriptor and its open flags.
struct CallShape {
    /// The position of the path argument, when the call has one.
    path_arg: Option<usize>,
    /// The position of the directory descriptor argument, when it has one.
    dirfd_arg: Option<usize>,
    /// The kind of touch, with where to read the flags of an open.
    touch: Touch,
}

/// What a call does with its path.
enum Touch {
    /// It observes the path.
    Observe,
    /// It opens the path, with the flags at this argument.
    OpenFlags(usize),
    /// It opens the path, with a pointer to `open_how` at this argument.
    OpenHow(usize),
    /// It lists the directory its descriptor stands for.
    List,
    /// It starts the program at the path.
    Execute,
}

impl CallShape {
    /// Gives the shape of `call`.
    const fn of(call: Syscall) -> Self {
        let (path_arg, dirfd_arg, touch) = match call {
            Syscall::Open => (Some(0), None, Touch::OpenFlags(1)),
            Syscall::Openat => (Some(1), Some(0), Touch::OpenFlags(2)),
            Syscall::Openat2 => (Some(1), Some(0), Touch::OpenHow(2)),
            Syscall::Stat | Syscall::Lstat | Syscall::Access | Syscall::Readlink => {
                (Some(0), None, Touch::Observe)
            }
            Syscall::Newfstatat
            | Syscall::Statx
            | Syscall::Faccessat
            | Syscall::Faccessat2
            | Syscall::Readlinkat => (Some(1), Some(0), Touch::Observe),
            Syscall::Execve => (Some(0), None, Touch::Execute),
            Syscall::Execveat => (Some(1), Some(0), Touch::Execute),
            Syscall::Getdents | Syscall::Getdents64 => (None, Some(0), Touch::List),
            Syscall::IoUringSetup => (None, None, Touch::Observe),
        };
        Self {
            path_arg,
            dirfd_arg,
            touch,
        }
    }
}

/// Decodes a paused call, reading its caller's memory.
pub(super) fn decode_call(call: &Notification) -> Result<DecodedCall, DecodeFailure> {
    let syscall = Syscall::from_number(call.number).ok_or(DecodeFailure::Unwatched)?;
    let shape = CallShape::of(syscall);
    let memory = File::open(format!("/proc/{}/mem", call.thread))
        .map_err(|_| DecodeFailure::Unreadable)?;
    let given = shape
        .path_arg
        .map(|at| read_argument_path(&memory, call, at))
        .transpose()?
        .flatten();
    let path = join_call_path(call, &shape, given)?;
    Ok(DecodedCall {
        path,
        kind: classify_touch(&memory, call, &shape.touch),
    })
}

/// Reads the path that the argument at `at` points to; `None` when the call
/// passed no path, as `statx` does when it asks about its descriptor.
fn read_argument_path(
    memory: &File,
    call: &Notification,
    at: usize,
) -> Result<Option<String>, DecodeFailure> {
    let address = call.args.get(at).ok_or(DecodeFailure::Unreadable)?;
    (*address != 0)
        .then(|| read_c_string(memory, *address))
        .map(|read| read.ok_or(DecodeFailure::Unreadable))
        .transpose()
}

/// Joins the call's path to the directory it starts from, which is the working
/// directory, or the directory descriptor's directory, unless it is absolute.
fn join_call_path(
    call: &Notification,
    shape: &CallShape,
    given: Option<String>,
) -> Result<String, DecodeFailure> {
    let absolute = given.as_deref().is_some_and(|path| path.starts_with('/'));
    if absolute {
        return given.ok_or(DecodeFailure::Unreadable);
    }
    let base = read_start_directory(call, shape)?;
    Ok(given.map_or_else(|| base.clone(), |path| format!("{base}/{path}")))
}

/// Reads the directory that a relative path starts from.
fn read_start_directory(call: &Notification, shape: &CallShape) -> Result<String, DecodeFailure> {
    let descriptor = shape
        .dirfd_arg
        .and_then(|at| call.args.get(at))
        .map(|raw| low_bits_as_descriptor(*raw))
        .filter(|descriptor| *descriptor != AT_FDCWD);
    let link = descriptor.map_or_else(
        || format!("/proc/{}/cwd", call.thread),
        |descriptor| format!("/proc/{}/fd/{descriptor}", call.thread),
    );
    std::fs::read_link(link)
        .ok()
        .and_then(|target| target.to_str().map(str::to_owned))
        .filter(|target| target.starts_with('/'))
        .ok_or(DecodeFailure::Unwatched)
}

/// Reads a directory descriptor argument, which a call passes as a signed
/// 32-bit value in a 64-bit register.
fn low_bits_as_descriptor(raw: u64) -> i32 {
    let bytes = raw.to_ne_bytes();
    let low = <[u8; 4]>::try_from(bytes.get(..4).unwrap_or_default()).unwrap_or_default();
    i32::from_ne_bytes(low)
}

/// Sorts the call by what it does to its path.
fn classify_touch(memory: &File, call: &Notification, touch: &Touch) -> AccessKind {
    match touch {
        Touch::Observe => AccessKind::Observe,
        Touch::List => AccessKind::List,
        Touch::Execute => AccessKind::Execute,
        Touch::OpenFlags(at) => classify_flags(call.args.get(*at).copied()),
        Touch::OpenHow(at) => classify_flags(
            call.args
                .get(*at)
                .and_then(|address| read_open_how_flags(memory, *address)),
        ),
    }
}

/// Reads the `flags` field that starts an `open_how`.
fn read_open_how_flags(memory: &File, address: u64) -> Option<u64> {
    let mut bytes = [0u8; 8];
    memory.read_exact_at(&mut bytes, address).ok()?;
    Some(u64::from_ne_bytes(bytes))
}

/// An open with any of the writing flags writes; one with unknown flags is
/// taken as a write, which is the safe reading.
fn classify_flags(flags: Option<u64>) -> AccessKind {
    match flags {
        Some(flags) if flags & WRITE_FLAGS == 0 => AccessKind::Observe,
        _ => AccessKind::Write,
    }
}

/// Reads a NUL-terminated string from the caller's memory, a page-bounded
/// chunk at a time.
fn read_c_string(memory: &File, start: u64) -> Option<String> {
    let mut text = Vec::new();
    let mut address = start;
    while text.len() < PATH_LIMIT {
        let room = usize::try_from(PAGE_SIZE.saturating_sub(address % PAGE_SIZE)).unwrap_or(1);
        let mut chunk = vec![0u8; room.min(CHUNK_LIMIT)];
        let read = memory.read_at(&mut chunk, address).ok().filter(|read| *read > 0)?;
        let bytes = chunk.get(..read)?;
        if let Some(end) = bytes.iter().position(|byte| *byte == 0) {
            text.extend_from_slice(bytes.get(..end)?);
            return Some(String::from_utf8_lossy(&text).into_owned());
        }
        text.extend_from_slice(bytes);
        address = address.saturating_add(u64::try_from(read).ok()?);
    }
    None
}

/// Probes what lies at `path` while the call is paused; with `listing`, lists a
/// directory it finds.
pub(super) fn probe_path(path: &str, listing: bool) -> Probe {
    match std::fs::symlink_metadata(path) {
        Ok(meta) if meta.is_dir() => {
            Probe::Directory(listing.then(|| list_names(Path::new(path))).flatten())
        }
        Ok(meta) if meta.is_file() || meta.file_type().is_symlink() => {
            Probe::File(FileStamp::stamp_metadata(&meta))
        }
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Probe::Absent,
        Ok(_) | Err(_) => Probe::Unknown,
    }
}
