//! The stock walk and the shared walk, side by side.

use std::collections::HashSet;

use globwalk::{
    PACKAGE_CONFIG_INPUTS, PackageInput, Settings, TreeSnapshot, ValidatedGlob,
    WalkType, globwalk_snapshot, globwalk_with_settings, snapshot_answer,
};
use turbopath::{AbsoluteSystemPath, AbsoluteSystemPathBuf};

use crate::{error::ParityError, key::InputKey};

/// Where the shared walk's answer came from.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Agreement {
    /// The snapshot answered, and it matched the disk.
    Memory,
    /// The snapshot was not sure and walked the disk, as it should.
    Disk,
}

/// One repository's snapshot against its disk.
#[derive(Debug)]
pub struct Comparison<'a> {
    root: AbsoluteSystemPathBuf,
    snapshot: &'a TreeSnapshot,
    case: String,
}

impl<'a> Comparison<'a> {
    /// Compares walks of `root` taken from `snapshot`, in `case`'s name.
    pub fn new(
        root: AbsoluteSystemPathBuf,
        snapshot: &'a TreeSnapshot,
        case: String,
    ) -> Self {
        Self {
            root,
            snapshot,
            case,
        }
    }

    /// Walks `key`'s globs as the inputs of a task in `package` (a repo
    /// relative path, empty for the root) both ways and compares them.
    pub fn key(
        &self,
        package: &str,
        key: &InputKey,
    ) -> Result<Agreement, ParityError> {
        let mut includes = Vec::new();
        let mut excludes = Vec::new();
        let raw = key.globs();
        let globs = raw
            .iter()
            .map(String::as_str)
            .chain(PACKAGE_CONFIG_INPUTS.iter().copied());
        for glob in globs {
            let input = PackageInput::resolve(package, glob)
                .map_err(|error| ParityError::Glob(error.to_string()))?;
            if input.is_exclusion() {
                excludes.push(input.into_glob());
            } else {
                includes.push(input.into_glob());
            }
        }
        self.walks(package, key, &includes, &excludes)
    }

    fn walks(
        &self,
        package: &str,
        key: &InputKey,
        includes: &[ValidatedGlob],
        excludes: &[ValidatedGlob],
    ) -> Result<Agreement, ParityError> {
        let settings = Settings::default().follow_links_within_base();
        let disk = globwalk_with_settings(
            &self.root,
            includes,
            excludes,
            WalkType::Files,
            settings,
        );
        let answer = snapshot_answer(
            self.snapshot,
            &self.root,
            includes,
            excludes,
            WalkType::Files,
            settings,
        );
        let full = globwalk_snapshot(
            self.snapshot,
            &self.root,
            includes,
            excludes,
            WalkType::Files,
            settings,
        );
        let (disk, answer, full) = match (disk, answer, full) {
            (Ok(disk), Ok(answer), Ok(full)) => (disk, answer, full),
            (Err(a), Err(b), Err(c))
                if a.to_string() == b.to_string()
                    && a.to_string() == c.to_string() =>
            {
                return Ok(Agreement::Disk);
            }
            (Err(error), _, _) | (_, Err(error), _) | (_, _, Err(error)) => {
                return Err(error.into());
            }
        };
        let label = format!("{} / {package:?}", self.case);
        self.same(&label, key, &disk, &full)?;
        Ok(match answer {
            Some(memory) => {
                self.same(&label, key, &disk, &memory)?;
                Agreement::Memory
            }
            None => Agreement::Disk,
        })
    }

    fn same(
        &self,
        label: &str,
        key: &InputKey,
        disk: &HashSet<AbsoluteSystemPathBuf>,
        memory: &HashSet<AbsoluteSystemPathBuf>,
    ) -> Result<(), ParityError> {
        if disk == memory {
            return Ok(());
        }
        let shown =
            |only: &HashSet<AbsoluteSystemPathBuf>,
             other: &HashSet<AbsoluteSystemPathBuf>| {
                let mut paths = only
                    .difference(other)
                    .map(|path| relative(&self.root, path))
                    .collect::<Vec<_>>();
                paths.sort();
                paths
            };
        Err(ParityError::FilesDiffer {
            case: label.to_owned(),
            key: key.to_string(),
            only_disk: shown(disk, memory),
            only_memory: shown(memory, disk),
        })
    }
}

fn relative(root: &AbsoluteSystemPath, path: &AbsoluteSystemPath) -> String {
    path.as_str()
        .strip_prefix(root.as_str())
        .unwrap_or(path.as_str())
        .to_owned()
}
