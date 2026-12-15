//! The sparse-checkout patterns for the input globs that leave a task's
//! package.

use std::convert::Infallible;
use std::str::FromStr;

use turborepo_types::TaskInputs;
use turboshard_plan::SparsePattern;

/// The characters that make a glob segment more than a literal name.
const GLOB_MARKS: [char; 5] = ['*', '?', '[', '{', '!'];

/// One segment of a glob's path.
enum Step {
    /// `..`, which leaves a directory.
    Up,
    /// `.` or nothing, which stays where the path is.
    Stay,
    /// A name or a glob segment that goes one level down.
    Down,
}

impl FromStr for Step {
    type Err = Infallible;

    fn from_str(part: &str) -> Result<Self, Self::Err> {
        Ok(if part == ".." {
            Self::Up
        } else if part == "." || part.is_empty() {
            Self::Stay
        } else {
            Self::Down
        })
    }
}

/// A glob's path as the steps it takes, each with its text.
struct GlobPath<'a>(Vec<(Step, &'a str)>);

impl<'a> GlobPath<'a> {
    /// Splits the glob at its slashes.
    fn split_steps(glob: &'a str) -> Self {
        let parts = glob.split('/');
        Self(
            parts
                .filter_map(|part| Some((part.parse().ok()?, part)))
                .collect(),
        )
    }

    /// Tells whether the path leaves a directory.
    fn goes_up(&self) -> bool {
        self.0.iter().any(|(step, _)| matches!(step, Step::Up))
    }

    /// Follows the path from the directory `start`, or returns `None` when it
    /// climbs above the repository.
    fn walk_from(self, start: Vec<&'a str>) -> Option<Vec<&'a str>> {
        self.0
            .into_iter()
            .try_fold(start, |mut parts, (step, part)| match step {
                Step::Up => parts.pop().map(|_| parts),
                Step::Stay => Some(parts),
                Step::Down => {
                    parts.push(part);
                    Some(parts)
                }
            })
    }
}

/// The `inputs` of one task together with the directory of its package.
pub(super) struct PackageInputs<'a> {
    /// The package's directory, relative to the repository root.
    pub(super) dir: &'a str,
    /// The task's inputs, with `$TURBO_ROOT$` written as `..` segments.
    pub(super) inputs: &'a TaskInputs,
}

impl PackageInputs<'_> {
    /// Lists the patterns for the files that the inputs name outside the
    /// package, without repeats.
    pub(super) fn list_outside_patterns(&self) -> Vec<SparsePattern> {
        let globs = self
            .inputs
            .all_globs()
            .chain(self.inputs.jit_globs.iter().map(String::as_str));
        let mut patterns: Vec<String> = globs
            .filter(|glob| !glob.starts_with('!'))
            .filter_map(|glob| self.build_outside_pattern(glob))
            .collect();
        patterns.sort();
        patterns.dedup();
        patterns
            .into_iter()
            .filter_map(|pattern| SparsePattern::try_from(pattern).ok())
            .collect()
    }

    /// Builds the pattern for one glob, or `None` when the glob stays inside
    /// the package. A glob's literal leading directories become a directory
    /// pattern; a glob with none is kept whole, or reaches the whole repository
    /// when it has braces, which patterns cannot write.
    fn build_outside_pattern(&self, glob: &str) -> Option<String> {
        let rooted = glob.strip_prefix("$TURBO_ROOT$/");
        let own = self.dir.split('/').filter(|part| !part.is_empty());
        let start: Vec<&str> = if rooted.is_some() {
            Vec::new()
        } else {
            own.collect()
        };
        let path = GlobPath::split_steps(rooted.unwrap_or(glob));
        let leaves = rooted.is_some() || path.goes_up();
        path.walk_from(start)
            .filter(|_| leaves)
            .map(|parts| Self::write_pattern(&parts))
    }

    /// Writes the repository-relative path segments as one pattern.
    fn write_pattern(parts: &[&str]) -> String {
        let literal = parts
            .iter()
            .take_while(|part| !part.contains(GLOB_MARKS))
            .count();
        match (literal, parts.len()) {
            (_, 0) => "/*".to_owned(),
            (0, _) if parts.iter().any(|part| part.contains('{')) => {
                "/*".to_owned()
            }
            (0, _) => format!("/{}", parts.join("/")),
            (kept, all) if kept == all => format!("/{}", parts.join("/")),
            (kept, _) => {
                let head = parts.iter().take(kept).copied();
                format!("/{}/", head.collect::<Vec<_>>().join("/"))
            }
        }
    }
}

#[cfg(test)]
mod outside_inputs_tests;
