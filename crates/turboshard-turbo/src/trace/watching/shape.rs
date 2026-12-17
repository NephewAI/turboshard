//! Where each watched call keeps its path, and what it does with it.

use turborepo_process::{Notification, Syscall};

use super::memory::CallerMemory;
use crate::trace::probe::AccessKind;

/// The open flags that make an open a write: the access mode, `O_CREAT`,
/// `O_TRUNC` and `O_APPEND`.
const WRITE_FLAGS: u64 = 0o3 | 0o100 | 0o1000 | 0o2000;

/// Where a call keeps its path, its directory descriptor and its open flags.
#[derive(Debug, Clone, Copy)]
pub(super) struct CallShape {
    /// The position of the path argument, when the call has one.
    pub(super) path_arg: Option<usize>,
    /// The position of the directory descriptor argument, when it has one.
    pub(super) dirfd_arg: Option<usize>,
    /// What the call does with its path.
    touch: Touch,
}

/// What a call does with its path.
#[derive(Debug, Clone, Copy)]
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
    pub(super) const fn of(call: Syscall) -> Self {
        let (path_arg, dirfd_arg, touch) = match call {
            Syscall::Open => (Some(0), None, Touch::OpenFlags(1)),
            Syscall::Openat => (Some(1), Some(0), Touch::OpenFlags(2)),
            Syscall::Openat2 => (Some(1), Some(0), Touch::OpenHow(2)),
            Syscall::Stat
            | Syscall::Lstat
            | Syscall::Access
            | Syscall::Readlink => (Some(0), None, Touch::Observe),
            Syscall::Newfstatat
            | Syscall::Statx
            | Syscall::Faccessat
            | Syscall::Faccessat2
            | Syscall::Readlinkat => (Some(1), Some(0), Touch::Observe),
            Syscall::Execve => (Some(0), None, Touch::Execute),
            Syscall::Execveat => (Some(1), Some(0), Touch::Execute),
            Syscall::Getdents | Syscall::Getdents64 => {
                (None, Some(0), Touch::List)
            }
            Syscall::IoUringSetup => (None, None, Touch::Observe),
        };
        Self {
            path_arg,
            dirfd_arg,
            touch,
        }
    }

    /// Sorts the call by what it does to its path.
    pub(super) fn classify_touch(
        self,
        memory: &CallerMemory,
        call: &Notification,
    ) -> AccessKind {
        match self.touch {
            Touch::Observe => AccessKind::Observe,
            Touch::List => AccessKind::List,
            Touch::Execute => AccessKind::Execute,
            Touch::OpenFlags(at) => {
                Self::classify_flags(call.args.get(at).copied())
            }
            Touch::OpenHow(at) => Self::classify_flags(
                call.args
                    .get(at)
                    .and_then(|address| memory.read_word(*address)),
            ),
        }
    }

    /// An open with any of the writing flags writes; one with unknown flags
    /// is taken as a write, which is the safe reading.
    fn classify_flags(flags: Option<u64>) -> AccessKind {
        match flags {
            Some(flags) if flags & WRITE_FLAGS == 0 => AccessKind::Observe,
            _ => AccessKind::Write,
        }
    }
}

#[cfg(test)]
mod shape_tests;
