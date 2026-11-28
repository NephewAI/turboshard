//! A repository's packages and the tasks to run in it.

use std::{
    ffi::OsString,
    fs,
    path::{Path, PathBuf},
};

use turboshard::turbo::graph::RequestedTask;

/// The most packages a case walks.
const MOST_PACKAGES: usize = 8;

/// How many directories deep a package may sit.
const DEEPEST: usize = 4;

/// Where a repository's packages are and what to run in them.
#[derive(Debug)]
pub(crate) struct RepoLayout {
    /// The repo relative paths of the packages, the root's first and empty.
    pub(crate) packages: Vec<String>,
    /// The tasks to request.
    pub(crate) tasks: Vec<RequestedTask>,
    /// The repository.
    repo: PathBuf,
}

impl RepoLayout {
    /// Finds the packages and tasks of the repository at `repo`.
    pub(crate) fn find_in_repo(repo: &Path) -> std::io::Result<Self> {
        let mut layout = Self {
            packages: vec![String::new()],
            tasks: Self::read_tasks(repo),
            repo: repo.to_owned(),
        };
        layout.find_packages(Path::new(""))?;
        Ok(layout)
    }

    /// Finds the packages below `relative`, sorted, depth first.
    fn find_packages(&mut self, relative: &Path) -> std::io::Result<()> {
        if self.packages.len() >= MOST_PACKAGES {
            Ok(())
        } else {
            let names = self.list_subdirectories(relative)?;
            names.into_iter().try_for_each(|name| {
                let child = relative.join(name);
                if self.repo.join(&child).join("package.json").is_file() {
                    self.packages.push(child.to_string_lossy().into_owned());
                }
                if child.components().count() < DEEPEST {
                    self.find_packages(&child)
                } else {
                    Ok(())
                }
            })
        }
    }

    /// The sorted directory names in `relative`, but `.git`, `node_modules`.
    fn list_subdirectories(
        &self,
        relative: &Path,
    ) -> std::io::Result<Vec<OsString>> {
        let mut names = fs::read_dir(self.repo.join(relative))?
            .filter_map(Result::ok)
            .filter(|entry| entry.file_type().is_ok_and(|kind| kind.is_dir()))
            .map(|entry| entry.file_name())
            .filter(|name| name != "node_modules" && name != ".git")
            .collect::<Vec<_>>();
        names.sort();
        Ok(names)
    }

    /// Up to four of the tasks `turbo.json` names, else `build`.
    fn read_tasks(repo: &Path) -> Vec<RequestedTask> {
        let names = fs::read_to_string(repo.join("turbo.json"))
            .ok()
            .and_then(|text| {
                serde_json::from_str::<serde_json::Value>(&text).ok()
            })
            .and_then(|json| {
                let tasks = json.get("tasks")?.as_object()?;
                let names = tasks.keys().filter(|name| !name.contains('#'));
                Some(names.take(4).cloned().collect::<Vec<_>>())
            })
            .filter(|names| !names.is_empty());
        names
            .unwrap_or_else(|| vec!["build".to_owned()])
            .into_iter()
            .map(RequestedTask::from)
            .collect()
    }
}
