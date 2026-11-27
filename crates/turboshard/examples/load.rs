//! Loads config files as turboshard does, and prints each one's config as JSON.

use turboshard::config::Loaded;

fn main() -> eyre::Result<()> {
    for path in std::env::args().skip(1) {
        let loaded = Loaded::read(&path.as_str().into())?;
        println!("{}", serde_json::to_string_pretty(&loaded.config)?);
    }
    Ok(())
}
