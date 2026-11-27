//! Whether a process still runs.

use std::fs;

/// Whether a process still runs; a zombie counts as gone.
pub struct Alive(pub u32);

impl Alive {
    /// Whether the process exists and is not a zombie.
    pub fn is(&self) -> bool {
        let stat = fs::read_to_string(format!("/proc/{}/stat", self.0));
        stat.is_ok_and(|stat| !stat.contains(") Z"))
    }
}
