//! Writes the config's JSON Schema and its Pkl package into a directory.

#[path = "generate/doc.rs"]
mod doc;
#[path = "generate/exclusive.rs"]
mod exclusive;
#[path = "generate/model.rs"]
mod model;
#[path = "generate/module.rs"]
mod module;
#[path = "generate/names.rs"]
mod names;
#[path = "generate/pkl.rs"]
mod pkl;
#[path = "generate/scalars.rs"]
mod scalars;
#[path = "generate/schema.rs"]
mod schema;
#[path = "generate/shape.rs"]
mod shape;
#[path = "generate/types.rs"]
mod types;

use std::path::PathBuf;

use schemars::schema_for;
use turboshard::ProcessEnvironment;
use turboshard_config::RawConfig;

use self::pkl::PklRenderer;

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
    let schema = serde_json::to_value(schema_for!(RawConfig))?;
    let json = serde_json::to_string_pretty(&schema)?;
    out.write_file("turboshard.schema.json", format!("{json}\n"))?;
    let pkl = PklRenderer::from_definitions(PklRenderer::defs_of(&schema)?)
        .render_module(&schema);
    out.write_file("TurboShard.pkl", pkl)?;
    out.write_file("PklProject", render_project_file())
}
