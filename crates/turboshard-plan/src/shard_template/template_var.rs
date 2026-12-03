//! The variables a template can name.

use std::fmt;
use std::str::FromStr;

use bolero_generator::TypeGenerator;

use crate::names::{CapName, TemplateVariable};
use crate::template_context::TemplateContext;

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
            /// Whether the shard needs a capability: `true` or `false`.
            Needs(CapName),
            /// Whether the shard's pool has a capability: `true` or `false`.
            Has(CapName),
        }

        impl TemplateVar {
            /// The value for one shard, or none when `vars` lacks it.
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
            /// The name a template writes.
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

/// Whether a `{...}` name is plain, or `needs.` or `has.` and a plain name.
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

/// The `needs.<cap>` or `has.<cap>` variable a name spells, if it does.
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
    Cpus = "cpus", u16::from(ctx.profile.cpus).to_string();
    /// The pool's memory in gigabytes.
    Ram = "ram", ctx.profile.runner_ram().0.to_string();
    /// The pool's concurrency.
    Concurrency = "concurrency",
        u8::from(ctx.profile.concurrency).to_string();
    /// Test-runner workers per task.
    Workers = "workers", ctx.profile.task_workers().0.to_string();
}
