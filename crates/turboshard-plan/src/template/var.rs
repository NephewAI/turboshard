//! The variables a template can name.

use std::str::FromStr;

use bolero_generator::TypeGenerator;

use crate::context::TemplateContext;
use crate::names::TemplateVariable;

/// Declares the built-in variables: each one's name and where its value is.
macro_rules! builtins {
    (
        $ctx:ident;
        $($(#[$doc:meta])* $variant:ident = $name:literal, $value:expr;)*
    ) => {
        /// A variable a template can name.
        #[derive(Debug, Clone, PartialEq, Eq, Hash, TypeGenerator)]
        pub enum TemplateVar {
            $($(#[$doc])* $variant,)*
            /// A key of the plan's `vars` input.
            User(TemplateVariable),
        }

        impl TemplateVar {
            /// The name a template writes.
            pub(super) fn variable_name(&self) -> &str {
                match self {
                    $(Self::$variant => $name,)*
                    Self::User(TemplateVariable(name)) => name,
                }
            }

            /// The value for one shard, or none when `vars` lacks it.
            pub(super) fn shard_value(
                &self,
                $ctx: &TemplateContext<'_>,
            ) -> Option<String> {
                Some(match self {
                    $(Self::$variant => $value,)*
                    Self::User(name) => $ctx.vars.get(name)?.0.clone(),
                })
            }
        }

        impl FromStr for TemplateVar {
            type Err = std::convert::Infallible;

            fn from_str(name: &str) -> Result<Self, Self::Err> {
                Ok(match name {
                    $($name => Self::$variant,)*
                    other => Self::User(TemplateVariable::from(other)),
                })
            }
        }
    };
}

builtins! {
    ctx;
    /// The workflow run's id.
    RunId = "run_id", ctx.run.run_id.0.to_string();
    /// The workflow run's attempt.
    RunAttempt = "run_attempt", ctx.run.run_attempt.0.to_string();
    /// The commit.
    Sha = "sha", ctx.run.sha.0.clone();
    /// The triggering event.
    Event = "event", ctx.run.event.0.clone();
    /// The shard's job group.
    Group = "group", ctx.group.0.clone();
    /// The shard's pool.
    Pool = "pool", ctx.pool.0.clone();
    /// The shard's position in its group, from 1.
    Index = "index", ctx.index.0.to_string();
    /// The pool's vcpus.
    Cpus = "cpus", ctx.profile.cpus.as_number().to_string();
    /// The pool's memory in gigabytes.
    Ram = "ram", ctx.profile.runner_ram().0.to_string();
    /// The pool's concurrency.
    Concurrency = "concurrency",
        ctx.profile.concurrency.as_number().to_string();
    /// Test-runner workers per task.
    Workers = "workers", ctx.profile.task_workers().0.to_string();
}
