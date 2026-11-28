//! Positions the rules name: tasks, capabilities, pools and packages.

use bolero_generator::TypeGenerator;

/// A task, by position in the request.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, TypeGenerator,
)]
pub(crate) struct TaskIx(#[generator(0..6usize)] pub(crate) usize);

/// A capability, by position in the sorted names.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, TypeGenerator,
)]
pub(crate) struct CapIx(#[generator(0..4usize)] pub(crate) usize);

/// A pool, by position in the profile.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, TypeGenerator,
)]
pub(crate) struct PoolIx(#[generator(0..3usize)] pub(crate) usize);

/// A package, by first appearance.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, TypeGenerator,
)]
pub(crate) struct PackageIx(#[generator(0..3usize)] pub(crate) usize);

/// Milliseconds of a task's weight.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, TypeGenerator,
)]
pub(crate) struct WeighedMillis(#[generator(0..90_000u64)] pub(crate) u64);
