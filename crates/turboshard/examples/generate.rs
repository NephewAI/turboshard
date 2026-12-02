//! Writes the config's JSON Schema and its `PklProject` into a directory.

use std::path::PathBuf;

use turboshard::ProcessEnvironment;
use turboshard_config::RawConfig;

/// The package's version, from the crate's.
const VERSION: &str = env!("CARGO_PKG_VERSION");

/// The package's `PklProject`.
fn render_project_file() -> String {
    format!(
        concat!(
            "amends \"pkl:Project\"\n\n",
            "package {{\n",
            "  name = \"turboshard\"\n",
            "  baseUri = \"package://github.com/NephewAI/turboshard\"\n",
            "  version = \"{}\"\n",
            "  packageZipUrl = \"https://github.com/NephewAI/turboshard/",
            "releases/download/v\\(version)/turboshard-pkl-\\(version).zip\"\n",
            "  description = \"Write turboshard's config in Pkl, checked as ",
            "you write it\"\n",
            "  license = \"MIT\"\n",
            "}}\n",
        ),
        VERSION
    )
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
    let json = serde_json::to_string_pretty(&RawConfig::to_json_schema())?;
    out.write_file("turboshard.schema.json", format!("{json}\n"))?;
    out.write_file("PklProject", render_project_file())
}
