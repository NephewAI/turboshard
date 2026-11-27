//! `hashFiles`: a digest of the workspace files that match globs.

use std::collections::BTreeSet;
use std::fmt::Write as _;
use std::path::{Path, PathBuf};

use globset::{GlobBuilder, GlobSet, GlobSetBuilder};
use sha2::{Digest, Sha256};
use walkdir::WalkDir;

/// What `hashFiles` computes.
pub(super) struct Hashed;

impl Hashed {
    /// The sha256 of the files' sha256 digests in path order, empty when none match.
    pub(super) fn files(
        workspace: &Path,
        patterns: &[String],
    ) -> Result<String, String> {
        let selection = Selection::of(patterns)?;
        Self::digest(&selection.walk(workspace)?)
    }
}

/// The files the patterns pick: matches of the first kind, less matches of the second.
struct Selection {
    /// Patterns without a `!`.
    include: Globs,
    /// Patterns after a `!`.
    exclude: Globs,
}

impl Selection {
    /// Sorts the patterns, one per line, into those that add files and those that remove them.
    fn of(patterns: &[String]) -> Result<Self, String> {
        let mut include = Vec::new();
        let mut exclude = Vec::new();
        let lines = patterns.iter().flat_map(|p| p.lines()).map(str::trim);
        for line in lines.filter(|line| !line.is_empty()) {
            match line.strip_prefix('!') {
                Some(rest) => exclude.push(rest),
                None => include.push(line),
            }
        }
        Ok(Self {
            include: Globs::build(&include)?,
            exclude: Globs::build(&exclude)?,
        })
    }

    /// The picked files under the workspace, in path order.
    fn walk(&self, workspace: &Path) -> Result<BTreeSet<PathBuf>, String> {
        let mut files = BTreeSet::new();
        let starts = self.include.starts(workspace);
        for start in starts.into_iter().filter(|start| start.is_dir()) {
            for entry in WalkDir::new(&start).sort_by_file_name() {
                let entry = entry.map_err(|error| error.to_string())?;
                let path = entry.path();
                let relative = path.strip_prefix(workspace).unwrap_or(path);
                let picked = !entry.file_type().is_dir()
                    && self.include.set.is_match(relative)
                    && !self.exclude.set.is_match(relative);
                if picked {
                    files.insert(path.to_path_buf());
                }
            }
        }
        Ok(files)
    }
}

impl Hashed {
    /// The digest over each file's own digest.
    fn digest(files: &BTreeSet<PathBuf>) -> Result<String, String> {
        if files.is_empty() {
            return Ok(String::new());
        }
        let mut total = Sha256::new();
        for file in files {
            let bytes = std::fs::read(file)
                .map_err(|error| format!("{}: {error}", file.display()))?;
            total.update(Sha256::digest(bytes));
        }
        let mut hex = String::new();
        for byte in total.finalize() {
            write!(hex, "{byte:02x}").ok();
        }
        Ok(hex)
    }
}

/// Compiled globs and where to start walking for them.
struct Globs {
    /// The patterns, as written relative to the workspace.
    patterns: Vec<String>,
    /// The compiled set.
    set: GlobSet,
}

impl Globs {
    /// Compiles patterns, stripping a leading `./`.
    fn build(patterns: &[&str]) -> Result<Self, String> {
        let mut set = GlobSetBuilder::new();
        let mut kept = Vec::new();
        for pattern in patterns {
            let pattern = pattern
                .strip_prefix("./")
                .or(pattern.strip_prefix('/'))
                .unwrap_or(pattern);
            let glob = GlobBuilder::new(pattern)
                .literal_separator(true)
                .build()
                .map_err(|error| error.to_string())?;
            set.add(glob);
            kept.push(pattern.to_owned());
        }
        let set = set.build().map_err(|error| error.to_string())?;
        Ok(Self {
            patterns: kept,
            set,
        })
    }

    /// The directories the patterns' literal prefixes name, so a walk skips the rest.
    fn starts(&self, workspace: &Path) -> BTreeSet<PathBuf> {
        self.patterns
            .iter()
            .map(|pattern| {
                let literal = pattern
                    .split('/')
                    .take_while(|part| !part.contains(['*', '?', '[', '{']))
                    .collect::<Vec<_>>();
                let keep = literal
                    .len()
                    .min(pattern.split('/').count().saturating_sub(1));
                workspace
                    .join(literal.into_iter().take(keep).collect::<PathBuf>())
            })
            .collect()
    }
}
