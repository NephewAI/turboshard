//! Writing a repository's manifests and committing it.

use std::{
    fs,
    path::Path,
    process::{Command, Stdio},
};

use bolero_generator::TypeGenerator;
use serde_json::json;

use crate::key::InputKey;

/// Whether the task lists `$TURBO_DEFAULT$` among its inputs.
#[derive(Debug, Clone, Copy, PartialEq, Eq, TypeGenerator)]
pub enum InputDefaults {
    /// Only the key's globs.
    Omitted,
    /// `$TURBO_DEFAULT$` first, then the key's globs.
    Included,
}

/// The git commands that commit everything under a repository.
const COMMANDS: [&[&str]; 3] = [
    &["init", "-q", "-b", "main"],
    &["add", "-A"],
    &[
        "-c",
        "user.name=parity",
        "-c",
        "user.email=parity@example.com",
        "-c",
        "commit.gpgsign=false",
        "-c",
        "gc.auto=0",
        "-c",
        "maintenance.auto=false",
        "commit",
        "-q",
        "-m",
        "fixture",
        "--allow-empty",
    ],
];

/// Writes the workspace's manifests, with `key` as `build`'s inputs.
pub(crate) fn write_manifests(
    repo: &Path,
    key: InputKey,
    defaults: InputDefaults,
) -> std::io::Result<()> {
    let default = (defaults == InputDefaults::Included)
        .then(|| "$TURBO_DEFAULT$".to_owned());
    let inputs: Vec<String> =
        default.into_iter().chain(key.as_globs()).collect();
    let root = json!({
        "name": "root",
        "private": true,
        "workspaces": ["packages/*"],
        "packageManager": "npm@10.0.0",
    });
    let turbo = json!({
        "tasks": {
            "build": {"inputs": inputs},
            "check": {"dependsOn": ["build"]},
        },
    });
    fs::write(repo.join("package.json"), root.to_string())?;
    fs::write(repo.join("turbo.json"), turbo.to_string())?;
    ["a", "b"].into_iter().try_for_each(|package| {
        let directory = repo.join("packages").join(package);
        let source = directory.join("src");
        fs::create_dir_all(&source)?;
        fs::write(source.join(format!("{package}.ts")), "export {}")?;
        let scripts =
            json!({"build": format!("echo {package}"), "check": "echo ok"});
        let manifest = json!({"name": package, "scripts": scripts});
        fs::remove_file(directory.join("package.json")).ok();
        fs::write(directory.join("package.json"), manifest.to_string())
    })
}

/// Initialises a git repository in `repo` and commits everything.
pub(crate) fn commit_all(repo: &Path) -> std::io::Result<()> {
    COMMANDS.into_iter().try_for_each(|args| {
        let status = Command::new("git")
            .args(args)
            .current_dir(repo)
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status()?;
        status.success().then_some(()).ok_or_else(|| {
            std::io::Error::other(format!("git {args:?} failed"))
        })
    })
}

/// Links `path` to `target`.
#[cfg(unix)]
pub(crate) fn make_symlink(target: &Path, path: &Path) -> std::io::Result<()> {
    std::os::unix::fs::symlink(target, path)
}

/// Links `path` to `target`, which this platform cannot do.
#[cfg(not(unix))]
pub(crate) fn make_symlink(
    _target: &Path,
    _path: &Path,
) -> std::io::Result<()> {
    Ok(())
}

/// Gives the root manifest a `packageManager` when it has none.
pub(crate) fn pin_package_manager(repo: &Path) -> std::io::Result<()> {
    let path = repo.join("package.json");
    fs::read_to_string(&path).map_or(Ok(()), |text| {
        let mut manifest = serde_json::from_str::<serde_json::Value>(&text)
            .map_err(std::io::Error::other)?;
        if let Some(object) = manifest.as_object_mut() {
            object
                .entry("packageManager")
                .or_insert("npm@10.5.0".into());
        }
        fs::write(&path, manifest.to_string())
    })
}
