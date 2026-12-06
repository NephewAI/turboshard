//! Stamps the turbo version this build links, read from the patched tree.

use std::path::Path;
use std::{env, fs};

/// The tree the path dependencies point at; its first line is the version.
const VERSION_FILE: &str =
    "../../.enter-the-dev-shell/turborepo-patched/version.txt";

/// Where each supported turbo pin has a directory named by its version.
const PINS_DIR: &str = "../../pins";

fn main() -> Result<(), String> {
    println!("cargo:rerun-if-changed={VERSION_FILE}");
    println!("cargo:rerun-if-changed={PINS_DIR}");
    let version = from_checkout().or_else(find_newest_pin);
    let version =
        version.ok_or("no turbo version in the patched turborepo or pins/")?;
    println!("cargo:rustc-env=TURBOSHARD_TURBO_VERSION={version}");
    let [major, minor, patch] =
        parse_version_triple(&version).ok_or("the turbo version is not x.y.z")?;
    let out = env::var("OUT_DIR").map_err(|error| error.to_string())?;
    let linked = format!("semver::Version::new({major}, {minor}, {patch})");
    fs::write(Path::new(&out).join("linked_version.rs"), linked)
        .map_err(|error| error.to_string())?;
    Ok(())
}

/// The first line of the patched turborepo's version.txt.
fn from_checkout() -> Option<String> {
    let text = fs::read_to_string(Path::new(VERSION_FILE)).ok()?;
    text.lines().next().map(|line| line.trim().to_owned())
}

/// The highest version among the directory names under pins/.
fn find_newest_pin() -> Option<String> {
    let entries = fs::read_dir(Path::new(PINS_DIR)).ok()?;
    let names =
        entries.filter_map(|entry| entry.ok()?.file_name().into_string().ok());
    let pins =
        names.filter_map(|name| Some((parse_version_triple(&name)?, name)));
    pins.max().map(|(_, name)| name)
}

/// A version's major, minor and patch numbers, so 2.9.0 sorts below 2.11.0.
fn parse_version_triple(version: &str) -> Option<[u64; 3]> {
    let mut parts = version.split('.').map(|part| part.parse().ok());
    Some([parts.next()??, parts.next()??, parts.next()??])
}
