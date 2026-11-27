//! Exit codes and failures: a command fails with a classified error.

mod classified;
mod emission;
mod failure;
mod logs;
mod panicked;

use std::panic::PanicHookInfo;
use std::process::ExitCode;

use bolero_generator::TypeGenerator;

pub use self::classified::{Classified, Location};
use self::emission::Emission;
pub use self::failure::{Context, Failure};
pub use self::logs::Logs;
use self::panicked::Panicked;

/// The documented exit codes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, TypeGenerator)]
pub enum Exit {
    /// 0: the command succeeded, including an empty plan.
    Success,
    /// 1: a task failed in run, or the gate failed.
    TaskFailed,
    /// 2: a config, tag, template or input error.
    Config,
    /// 3: a task has no eligible pool, or a group can't fit under max.
    NoPool,
    /// 4: turbo failed or disagreed.
    Turbo,
    /// 70: a bug, or a service failing past its retries.
    Other,
}

impl Exit {
    /// The code as the number the process exits with.
    const fn number(self) -> u8 {
        match self {
            Self::Success => 0,
            Self::TaskFailed => 1,
            Self::Config => 2,
            Self::NoPool => 3,
            Self::Turbo => 4,
            Self::Other => 70,
        }
    }

    /// The process exit code.
    #[must_use]
    pub fn code(self) -> ExitCode {
        ExitCode::from(self.number())
    }

    /// Prints the failure, raises its annotation, and returns its code.
    #[must_use]
    pub fn report(failure: &Failure, logs: Logs) -> ExitCode {
        Emission::new(failure, logs).emit();
        failure.exit().code()
    }

    /// Sets a panic hook that reports the panic and exits 70.
    pub fn install_panic_hook() {
        std::panic::set_hook(Box::new(|info: &PanicHookInfo<'_>| {
            let failure = Failure::from(Panicked::new(info.to_string()));
            Emission::new(&failure, Logs::now()).emit();
            std::process::exit(i32::from(Self::Other.number()));
        }));
    }
}

#[cfg(test)]
mod tests;
