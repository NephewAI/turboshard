//! Loads config files as turboshard does, and prints each one's config as JSON.

use std::io::Write;
use std::path::Path;

use turboshard::ProcessEnvironment;
use turboshard_config::LoadedConfig;

fn main() -> eyre::Result<()> {
    let mut out = std::io::stdout().lock();
    for path in ProcessEnvironment::read_arguments() {
        let path = path.to_string_lossy().into_owned();
        let loaded = LoadedConfig::read_in(Path::new(""), &path)?;
        writeln!(out, "{}", serde_json::to_string_pretty(&loaded.config)?)?;
    }
    Ok(())
}
