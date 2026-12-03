//! Writes the config's JSON Schema and its `PklProject` into a directory.

use std::fmt::{self, Display};
use std::path::PathBuf;

use askama::Template;
use turboshard::ProcessEnvironment;
use turboshard_config::RawConfig;

/// The package's version, from the crate's.
const VERSION: &str = env!("CARGO_PKG_VERSION");

/// The package's `PklProject`.
#[derive(Template)]
#[template(path = "pkl_project.pkl.askama", escape = "none")]
struct PklProjectFile {
    /// The package version.
    release: PackageRelease,
}

/// A package version, as the crate's own.
#[derive(Debug, Clone, Copy)]
struct PackageRelease(&'static str);

impl Display for PackageRelease {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.0)
    }
}

/// The directory the files are written into.
struct OutputDir(PathBuf);

impl OutputDir {
    /// The directory the first argument names, created.
    fn open_from_arguments() -> eyre::Result<Self> {
        let out = ProcessEnvironment::read_arguments()
            .into_iter()
            .next()
            .ok_or_else(|| eyre::eyre!("usage: generate <out-dir>"))?;
        std::fs::create_dir_all(&out)?;
        Ok(Self(out))
    }

    /// Writes a file of the directory.
    fn write_file(&self, name: &str, text: String) -> eyre::Result<()> {
        Ok(std::fs::write(self.0.join(name), text)?)
    }
}

fn main() -> eyre::Result<()> {
    let out = OutputDir::open_from_arguments()?;
    let json =
        serde_json::to_string_pretty(&RawConfig::generate_json_schema())?;
    out.write_file("turboshard.schema.json", format!("{json}\n"))?;
    out.write_file(
        "PklProject",
        PklProjectFile {
            release: PackageRelease(VERSION),
        }
        .render()?,
    )
}
