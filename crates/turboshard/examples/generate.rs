//! Writes the config's JSON Schema and its `PklProject` into a directory.

use std::path::PathBuf;

use askama::Template;
use turboshard::ProcessEnvironment;
use turboshard_config::RawConfig;

/// The version of the Pkl package, which is the crate's version.
const VERSION: &str = env!("CARGO_PKG_VERSION");

/// The package's `PklProject` file.
#[derive(Template)]
#[template(path = "pkl_project.pkl.askama", escape = "none")]
struct PklProjectFile {
    /// The version of the Pkl package.
    release: &'static str,
}

/// The directory that the files are written into.
struct OutputDir(PathBuf);

impl OutputDir {
    /// Creates the directory that the first argument names and returns it.
    fn open_from_arguments() -> eyre::Result<Self> {
        let out = ProcessEnvironment::read_arguments()
            .into_iter()
            .next()
            .ok_or_else(|| eyre::eyre!("usage: generate <out-dir>"))?;
        std::fs::create_dir_all(&out)?;
        Ok(Self(out))
    }

    /// Writes one file into the directory.
    fn write_file(&self, name: &str, text: String) -> eyre::Result<()> {
        Ok(std::fs::write(self.0.join(name), text)?)
    }
}

fn main() -> eyre::Result<()> {
    let out = OutputDir::open_from_arguments()?;
    let json =
        serde_json::to_string_pretty(&RawConfig::generate_json_schema())?;
    out.write_file("turboshard.schema.json", format!("{json}\n"))?;
    out.write_file("PklProject", PklProjectFile { release: VERSION }.render()?)
}
