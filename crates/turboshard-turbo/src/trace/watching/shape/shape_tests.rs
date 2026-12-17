//! Tests of where each watched call keeps its path and what it does with it.

use bolero::check;

use super::*;

/// The open flags that write, as the kernel numbers them.
const WRITING: u64 = 0o3103;

/// A call of this process's own thread with `args`.
fn build_call(call: Syscall, args: [u64; 6]) -> Notification {
    Notification {
        id: 0,
        thread: std::process::id(),
        number: i32::try_from(call.number().expect("the call exists")).unwrap(),
        args,
    }
}

/// The memory of this process.
fn open_own_memory() -> CallerMemory {
    CallerMemory::open_memory(std::process::id()).expect("our own memory")
}

#[test]
fn every_call_keeps_its_directory_descriptor_before_its_path() {
    for call in Syscall::ALL {
        let shape = CallShape::of(call);
        let found = (shape.dirfd_arg, shape.path_arg);
        let wanted = match call {
            Syscall::Getdents | Syscall::Getdents64 => (Some(0), None),
            Syscall::IoUringSetup => (None, None),
            Syscall::Open
            | Syscall::Stat
            | Syscall::Lstat
            | Syscall::Access
            | Syscall::Readlink
            | Syscall::Execve => (None, Some(0)),
            _ => (Some(0), Some(1)),
        };
        assert_eq!(found, wanted, "{call:?}");
    }
}

#[test]
fn every_call_that_is_not_an_open_has_the_touch_its_name_says() {
    let memory = open_own_memory();
    let others = Syscall::ALL.into_iter().filter(|call| {
        !matches!(call, Syscall::Open | Syscall::Openat | Syscall::Openat2)
    });
    for call in others {
        let kind = CallShape::of(call)
            .classify_touch(&memory, &build_call(call, [0; 6]));
        let wanted = match call {
            Syscall::Execve | Syscall::Execveat => AccessKind::Execute,
            Syscall::Getdents | Syscall::Getdents64 => AccessKind::List,
            _ => AccessKind::Observe,
        };
        assert_eq!(kind, wanted, "{call:?}");
    }
}

#[test]
fn an_open_writes_exactly_when_it_carries_a_writing_flag() {
    let memory = open_own_memory();
    check!().with_type::<u64>().for_each(|flags| {
        let call = build_call(Syscall::Openat, [0, 0, *flags, 0, 0, 0]);
        let kind =
            CallShape::of(Syscall::Openat).classify_touch(&memory, &call);
        assert_eq!(kind == AccessKind::Write, flags & WRITING != 0);
    });
}

#[test]
fn an_open_whose_flags_cannot_be_read_counts_as_a_write() {
    let memory = open_own_memory();
    let call = build_call(Syscall::Openat2, [0; 6]);
    let kind = CallShape::of(Syscall::Openat2).classify_touch(&memory, &call);
    assert_eq!(kind, AccessKind::Write);
}
