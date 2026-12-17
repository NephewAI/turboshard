//! Reads a paused call's path from its caller's memory and sorts the call.

use turborepo_process::{Notification, Syscall};

use super::memory::CallerMemory;
use super::shape::CallShape;
use crate::trace::probe::AccessKind;

/// The value of `AT_FDCWD`, which makes a relative path start at the working
/// directory.
const AT_FDCWD: i32 = -100;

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

/// Decodes a paused call, reading its caller's memory.
pub(super) fn decode_call(
    call: &Notification,
) -> Result<DecodedCall, DecodeFailure> {
    let syscall =
        Syscall::from_number(call.number).ok_or(DecodeFailure::Unwatched)?;
    let shape = CallShape::of(syscall);
    let memory = CallerMemory::open_memory(call.thread)
        .map_err(|_| DecodeFailure::Unreadable)?;
    let given = shape
        .path_arg
        .map(|at| read_argument_path(&memory, call, at))
        .transpose()?
        .flatten();
    let path = join_call_path(call, &shape, given)?;
    Ok(DecodedCall {
        path,
        kind: shape.classify_touch(&memory, call),
    })
}

/// Reads the path that the argument at `at` points to; `None` when the call
/// passed no path, as `statx` does when it asks about its descriptor.
fn read_argument_path(
    memory: &CallerMemory,
    call: &Notification,
    at: usize,
) -> Result<Option<String>, DecodeFailure> {
    let address = call.args.get(at).ok_or(DecodeFailure::Unreadable)?;
    (*address != 0)
        .then(|| memory.read_c_string(*address))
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
fn read_start_directory(
    call: &Notification,
    shape: &CallShape,
) -> Result<String, DecodeFailure> {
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
    let low = <[u8; 4]>::try_from(bytes.get(..4).unwrap_or_default())
        .unwrap_or_default();
    i32::from_ne_bytes(low)
}
