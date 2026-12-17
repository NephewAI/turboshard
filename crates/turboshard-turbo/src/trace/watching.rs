//! Watches a command's process tree through seccomp user notification, and
//! turns each paused call into an entry of the task's access log (Linux).

mod decoding;
mod memory;
mod shape;

use std::io;
use std::path::Path;
use std::sync::{Arc, Mutex, PoisonError};

use turborepo_process::{
    Command, Listener, Notification, Syscall, Wake, WatchHandoff,
};

use self::decoding::{DecodeFailure, DecodedCall, decode_call};
use super::access::AccessLog;
use super::paths::PathClassifier;
use super::probe::{AccessKind, Probe};
use super::recorder::SharedLog;

/// The calls that pause their caller until the recorder looks at them.
const WATCHED_CALLS: [Syscall; 16] = [
    Syscall::Open,
    Syscall::Openat,
    Syscall::Openat2,
    Syscall::Stat,
    Syscall::Lstat,
    Syscall::Newfstatat,
    Syscall::Statx,
    Syscall::Access,
    Syscall::Faccessat,
    Syscall::Faccessat2,
    Syscall::Readlink,
    Syscall::Readlinkat,
    Syscall::Execve,
    Syscall::Execveat,
    Syscall::Getdents,
    Syscall::Getdents64,
];

/// The calls that fail with `ENOSYS`, because their operations would bypass
/// the watch.
const REFUSED_CALLS: [Syscall; 1] = [Syscall::IoUringSetup];

/// Makes this process the parent of the watched processes that lose theirs,
/// so that their memory stays readable under Yama.
pub(super) fn adopt_orphans() -> io::Result<()> {
    turborepo_process::become_subreaper()
}

/// Runs a trivial command under a watch, so that a kernel or sandbox that
/// refuses the filter shows before any task spawns under it.
pub(super) fn check_support() -> io::Result<()> {
    let mut command = Command::new("/bin/sh");
    command.args(["-c", ":"]);
    start_watching(
        &mut command,
        SharedLog::default(),
        Arc::new(PathClassifier::new("/")),
    )?;
    std::process::Command::from(command)
        .status()?
        .success()
        .then_some(())
        .ok_or_else(|| io::Error::other("the probe command failed"))
}

/// Makes `command` install the filter in its child, and starts the thread that
/// answers its paused calls into `log`.
pub(super) fn start_watching(
    command: &mut Command,
    log: SharedLog,
    classifier: Arc<PathClassifier>,
) -> io::Result<()> {
    let handoff = command.watch_syscalls(&WATCHED_CALLS, &REFUSED_CALLS)?;
    std::thread::Builder::new()
        .name("turboshard-trace".to_owned())
        .spawn(move || serve_listener(handoff, &log, &classifier))
        .map(drop)
}

/// Answers the paused calls of one task's tree until every process of it ended.
fn serve_listener(
    handoff: WatchHandoff,
    log: &Mutex<AccessLog>,
    classifier: &PathClassifier,
) {
    handoff.receive_listener().into_iter().for_each(|listener| {
        std::iter::repeat_with(|| take_next_call(&listener))
            .map_while(Result::ok)
            .flatten()
            .for_each(|call| {
                let decoded = decode_call(&call);
                listener
                    .is_pending(call.id)
                    .then(|| record_decoded(log, classifier, decoded));
                listener.resume(call.id).ok();
            });
    });
}

/// The listener has nothing more to say: every watched process ended, or the
/// listener failed.
#[derive(Debug)]
struct ListenerDone;

/// Waits for the next paused call: `Ok(Some)` for a call, `Ok(None)` when its
/// caller died first, and `Err` once the listener is done.
fn take_next_call(
    listener: &Listener,
) -> Result<Option<Notification>, ListenerDone> {
    match listener.wait() {
        Ok(Wake::Request) => listener.receive().map_err(|_| ListenerDone),
        Ok(Wake::Closed) | Err(_) => Err(ListenerDone),
    }
}

/// Records what a decoded call touched, probing the file system while its
/// caller is paused.
fn record_decoded(
    log: &Mutex<AccessLog>,
    classifier: &PathClassifier,
    decoded: Result<DecodedCall, DecodeFailure>,
) {
    let mut log = log.lock().unwrap_or_else(PoisonError::into_inner);
    match decoded {
        Ok(call) => {
            let class = classifier.classify_path(&call.path);
            let wanted = log.wants_probe(&class, call.kind);
            let listing = log.wants_listing(&class, call.kind);
            let probe = if wanted && call.kind != AccessKind::Write {
                Probe::probe_path(Path::new(&call.path), listing)
            } else {
                Probe::Unknown
            };
            log.record_access(class, call.kind, probe);
        }
        Err(DecodeFailure::Unreadable) => log.note_unreadable(),
        Err(DecodeFailure::Unwatched) => {}
    }
}
