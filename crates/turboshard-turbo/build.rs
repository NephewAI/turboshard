//! Build script that stamps the linked turbo version into compile-time
//! environment variables. It reads the version from the patched turborepo tree
//! or from the newest directory under `pins/`.

use std::fs;
use std::path::Path;

/// Path of the patched turborepo version file, whose first line is the linked
/// turbo version.
const VERSION_FILE: &str =
    "../../.enter-the-dev-shell/turborepo-patched/version.txt";

/// Path of the directory that holds one subdirectory per supported turbo pin,
/// named by its version.
const PINS_DIR: &str = "../../pins";

fn main() -> Result<(), String> {
    println!("cargo:rerun-if-changed={VERSION_FILE}");
    println!("cargo:rerun-if-changed={PINS_DIR}");
    let version = from_checkout().or_else(find_newest_pin);
    let version =
        version.ok_or("no turbo version in the patched turborepo or pins/")?;
    println!("cargo:rustc-env=TURBOSHARD_TURBO_VERSION={version}");
    let [major, minor, patch] = parse_version_triple(&version)
        .ok_or("the turbo version is not x.y.z")?;
    println!("cargo:rustc-env=TURBOSHARD_TURBO_MAJOR={major}");
    println!("cargo:rustc-env=TURBOSHARD_TURBO_MINOR={minor}");
    println!("cargo:rustc-env=TURBOSHARD_TURBO_PATCH={patch}");
    Ok(())
}

/// Reads the version from the first line of the patched turborepo's version
/// file, or returns `None` when the file is missing.
fn from_checkout() -> Option<String> {
    let text = fs::read_to_string(Path::new(VERSION_FILE)).ok()?;
    text.lines().next().map(|line| line.trim().to_owned())
}

/// Finds the highest version among the directory names under `pins/`, or
/// returns `None` when there are none.
fn find_newest_pin() -> Option<String> {
    let entries = fs::read_dir(Path::new(PINS_DIR)).ok()?;
    let names =
        entries.filter_map(|entry| entry.ok()?.file_name().into_string().ok());
    let pins =
        names.filter_map(|name| Some((parse_version_triple(&name)?, name)));
    pins.max().map(|(_, name)| name)
}

/// Parses a version into its major, minor and patch numbers so that 2.9.0 sorts
/// below 2.11.0, or returns `None` when it is not `x.y.z`.
fn parse_version_triple(version: &str) -> Option<[u64; 3]> {
    let mut parts = version.split('.').map(|part| part.parse().ok());
    Some([parts.next()??, parts.next()??, parts.next()??])
}
