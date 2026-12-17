//! The stand-in command that a batch member runs in place of its own, and the
//! directory it shares with the broker.

use std::fs::{self, OpenOptions};
use std::io::{self, Write};
use std::os::unix::fs::OpenOptionsExt;
use std::path::{Path, PathBuf};

use nix::fcntl::OFlag;
use nix::sys::stat::Mode;
use nix::unistd::mkfifo;
use turborepo_process::Command;
use turboshard_plan::BatchTail;

use super::split::MemberOutcome;

/// The shell script of a stand-in. Its arguments are the member's directory,
/// the tail command or an empty text, the executable directories to put in
/// front of the tail's `PATH` or an empty text, then the member's own command.
///
/// It waits until the broker has written the member's `verdict`, then prints
/// the member's `out`, runs the tail when the member passed, and exits with the
/// member's status. A failed tail leaves its exit in `tail-exit`. A verdict of
/// `solo` runs the member's own command instead.
const SCRIPT: &str = r#"dir=$1; tail=$2; bins=$3; shift 3
exec 3<>"$dir/wake" || exec "$@"
[ -e "$dir/verdict" ] || read -r _ <&3
verdict=$(cat "$dir/verdict")
[ "$verdict" = solo ] && exec "$@"
cat "$dir/out"
[ "$verdict" = 0 ] || exit "$verdict"
[ -z "$tail" ] && exit 0
[ -z "$bins" ] || PATH="$bins:$PATH"
sh -c "$tail"; status=$?
[ "$status" = 0 ] || echo "$status" > "$dir/tail-exit"
exit "$status"
"#;

/// The directory that one member's stand-in and the broker share.
#[derive(Debug, Clone)]
pub(crate) struct SeatDir(PathBuf);

impl SeatDir {
    /// Makes the directory at `path` with the pipe that wakes the stand-in.
    pub(crate) fn create_at(path: PathBuf) -> io::Result<Self> {
        fs::create_dir_all(&path)?;
        mkfifo(&path.join("wake"), Mode::S_IRWXU).map_err(io::Error::from)?;
        Ok(Self(path))
    }

    /// Runs `command` under the stand-in, which gives it the tail `tail` with
    /// the executable directories `bins` in front of the tail's `PATH`.
    pub(crate) fn wrap_command(
        &self,
        tail: Option<&BatchTail>,
        bins: &str,
        command: &mut Command,
    ) {
        let tail = tail.map_or("", |tail| tail.as_ref());
        let leading = [
            "-c",
            SCRIPT,
            "turboshard-batch",
            &self.0.to_string_lossy(),
            tail,
            bins,
        ];
        command.wrap_with("sh", leading);
    }

    /// Reads the exit of the member's tail when it failed.
    pub(crate) fn read_tail_exit(&self) -> Option<String> {
        let text = fs::read_to_string(self.0.join("tail-exit")).ok()?;
        Some(text.trim().to_owned())
    }

    /// Gives the stand-in its member's outcome, or tells it to run alone when
    /// there is none, then wakes it.
    pub(crate) fn answer_with(
        &self,
        outcome: Option<&MemberOutcome>,
    ) -> io::Result<()> {
        let (log, verdict) = outcome.map_or(("", "solo"), |outcome| {
            (outcome.log.as_str(), if outcome.failed { "1" } else { "0" })
        });
        fs::write(self.0.join("out"), log)?;
        fs::write(self.0.join("verdict.part"), verdict)?;
        fs::rename(self.0.join("verdict.part"), self.0.join("verdict"))?;
        wake_reader(&self.0.join("wake"));
        Ok(())
    }
}

/// Writes a byte to the pipe at `wake` unless nobody has it open, in which case
/// the reader finds the verdict file when it starts.
fn wake_reader(wake: &Path) {
    let opened = OpenOptions::new()
        .write(true)
        .custom_flags(OFlag::O_NONBLOCK.bits())
        .open(wake);
    opened
        .and_then(|mut pipe| pipe.write_all(b"x\n"))
        .unwrap_or_default();
}
