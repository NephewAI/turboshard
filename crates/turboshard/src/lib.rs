//! turboshard: plans and runs Turborepo shards on GitHub Actions.

/// Declares a string newtype: serde-transparent, from a `String` or `&str`.
macro_rules! text_type {
    ($(#[$meta:meta])* $name:ident) => {
        $(#[$meta])*
        #[derive(
            Debug,
            Clone,
            PartialEq,
            Eq,
            PartialOrd,
            Ord,
            serde::Serialize,
            serde::Deserialize,
            ::bolero_generator::TypeGenerator,
        )]
        #[serde(transparent)]
        pub struct $name(
            #[generator(
                <String as ::bolero_generator::TypeGeneratorWithParams>
                    ::gen_with()
                    .chars(::bolero_generator::one_of((
                        ::bolero_generator::one_value_of([
                            '%', '\r', '\n', ':', ',', '=', '<', ' ', '.',
                            '"', '\\', '/', '0', '2', '5', 'A', 'C', 'D', '3',
                        ]),
                        ::bolero_generator::produce::<char>(),
                    )))
            )]
            String,
        );

        impl From<String> for $name {
            fn from(text: String) -> Self {
                Self(text)
            }
        }

        impl From<&str> for $name {
            fn from(text: &str) -> Self {
                Self(text.to_owned())
            }
        }

        impl AsRef<str> for $name {
            fn as_ref(&self) -> &str {
                &self.0
            }
        }

        impl std::borrow::Borrow<str> for $name {
            fn borrow(&self) -> &str {
                &self.0
            }
        }

        impl std::fmt::Display for $name {
            fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                f.write_str(&self.0)
            }
        }
    };
}

pub mod actions;
pub mod commands;
pub mod config;
mod entry;
pub mod environment;
pub mod exit;
pub mod logging;
pub mod readiness;
#[cfg(test)]
mod tests;
pub mod turbo;

pub use entry::Entry;
pub use environment::Environment;
pub use exit::Exit;
pub use logging::Logging;

/// The global allocator, as in turbo; main.rs may hold no statics.
#[global_allocator]
static ALLOC: mimalloc::MiMalloc = mimalloc::MiMalloc;
