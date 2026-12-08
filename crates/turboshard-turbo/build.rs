//! Build script that stamps the linked turbo version into the compile-time
//! environment variable `TURBOSHARD_TURBO_VERSION`.

use std::fs;

/// Path of the patched turborepo version file, whose first line is the linked
/// turbo version.
const VERSION_FILE: &str =
    "../../.enter-the-dev-shell/turborepo-patched/version.txt";

fn main() -> Result<(), String> {
    println!("cargo:rerun-if-changed={VERSION_FILE}");
    fs::read_to_string(VERSION_FILE)
        .map_err(|error| format!("cannot read {VERSION_FILE}: {error}"))?
        .lines()
        .next()
        .ok_or_else(|| format!("{VERSION_FILE} is empty"))
        .map(|version| {
            println!(
                "cargo:rustc-env=TURBOSHARD_TURBO_VERSION={}",
                version.trim()
            );
        })
}
