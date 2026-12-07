//! The [`TemplateVar`] type: the variables that a template can name.

use std::fmt;
use std::str::FromStr;

use bolero_generator::TypeGenerator;

use crate::names::{CapName, TemplateVariable};
use crate::shards::context::TemplateContext;

/// Declares the built-in variables, each with its name and the place its value
/// comes from.
macro_rules! builtins {
    (
        $ctx:ident;
        $($(#[$doc:meta])* $variant:ident = $name:literal, $value:expr;)*
    ) => {
        /// # Template Variable
        ///
        /// A variable that a template can name: a built-in, a key of the `vars`
        /// input, or a `needs.` or `has.` capability check.
        #[derive(Debug, Clone, PartialEq, Eq, Hash, TypeGenerator)]
        pub enum TemplateVar {
            $($(#[$doc])* $variant,)*
            /// A key of the `vars` input.
            User(TemplateVariable),
            /// Whether the shard needs a capability, which renders as `true` or
            /// `false`.
            Needs(CapName),
            /// Whether the shard's pool has a capability, which renders as
            /// `true` or `false`.
            Has(CapName),
        }

        impl TemplateVar {
            /// Returns the value for one shard, or `None` when the `vars` input
            /// lacks the key.
            pub(super) fn shard_value(
                &self,
                $ctx: &TemplateContext<'_>,
            ) -> Option<String> {
                Some(match self {
                    $(Self::$variant => $value,)*
                    Self::User(name) => $ctx.vars.get(name)?.0.clone(),
                    Self::Needs(name) => {
                        $ctx.needs.contains(name).to_string()
                    }
                    Self::Has(name) => $ctx.has.contains(name).to_string(),
                })
            }
        }

        impl fmt::Display for TemplateVar {
            /// Writes the name that a template uses for the variable.
            fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                match self {
                    $(Self::$variant => f.write_str($name),)*
                    Self::User(TemplateVariable(name)) => f.write_str(name),
                    Self::Needs(CapName(name)) => write!(f, "needs.{name}"),
                    Self::Has(CapName(name)) => write!(f, "has.{name}"),
                }
            }
        }

        impl FromStr for TemplateVar {
            type Err = std::convert::Infallible;

            fn from_str(name: &str) -> Result<Self, Self::Err> {
                Ok(match name {
                    $($name => Self::$variant,)*
                    other => parse_capability_var(other).unwrap_or_else(|| {
                        Self::User(TemplateVariable::from(other))
                    }),
                })
            }
        }
    };
}

/// Returns whether a `{...}` name is plain, or is `needs.` or `has.` followed
/// by a plain name.
pub(super) fn is_variable_name(name: &str) -> bool {
    let plain = |text: &str| {
        !text.is_empty()
            && text
                .chars()
                .all(|c| c.is_alphanumeric() || c == '_' || c == '-')
    };
    let cap = name
        .strip_prefix("needs.")
        .or_else(|| name.strip_prefix("has."));
    cap.map_or_else(|| plain(name), plain)
}

/// Returns the `needs.<cap>` or `has.<cap>` variable that the name spells, or
/// `None` when it spells neither.
fn parse_capability_var(name: &str) -> Option<TemplateVar> {
    let needs = name
        .strip_prefix("needs.")
        .map(|cap| TemplateVar::Needs(CapName::from(cap)));
    needs.or_else(|| {
        name.strip_prefix("has.")
            .map(|cap| TemplateVar::Has(CapName::from(cap)))
    })
}

builtins! {
    ctx;
    /// The id of the workflow run.
    RunId = "run_id", ctx.run.run_id.0.to_string();
    /// The attempt number of the workflow run.
    RunAttempt = "run_attempt", ctx.run.run_attempt.0.to_string();
    /// The commit that the run builds.
    Sha = "sha", ctx.run.sha.0.clone();
    /// The event that triggered the run.
    Event = "event", ctx.run.event.0.clone();
    /// The job group of the shard.
    Group = "group", ctx.group.0.clone();
    /// The pool that the shard runs on.
    Pool = "pool", ctx.pool.0.clone();
    /// The position of the shard in its group, counting from 1.
    Index = "index", ctx.index.0.to_string();
    /// The vcpus of the pool's runners.
    Cpus = "cpus", u16::from(ctx.profile.cpus).to_string();
    /// The memory of the pool's runners, in gigabytes.
    Ram = "ram", ctx.profile.runner_ram().0.to_string();
    /// The number of tasks that a runner runs at once.
    Concurrency = "concurrency",
        u8::from(ctx.profile.concurrency).to_string();
    /// The number of test-runner workers that each task gets.
    Workers = "workers", ctx.profile.task_workers().0.to_string();
}
