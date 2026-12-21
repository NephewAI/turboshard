//! The preload shim, built from its source once for each test process.

use std::path::{Path, PathBuf};
use std::sync::OnceLock;

/// The shim's C source.
const SOURCE: &str = include_str!("../../../shim/trace_shim.c");

/// Where the built shim lives, once built.
static BUILT: OnceLock<PathBuf> = OnceLock::new();

/// Builds the shim with the C compiler on `PATH`, and returns the library.
pub(crate) fn build_shim() -> &'static Path {
    BUILT.get_or_init(|| {
        let dir = tempfile::tempdir().expect("a build directory").keep();
        let source = dir.join("trace_shim.c");
        let library = dir.join("trace_shim.so");
        std::fs::write(&source, SOURCE).expect("the shim source is written");
        let built = std::process::Command::new("cc")
            .args(["-shared", "-fPIC", "-O2", "-U_FORTIFY_SOURCE"])
            .arg("-o")
            .arg(&library)
            .arg(&source)
            .status()
            .expect("cc starts");
        assert!(built.success(), "the shim builds");
        library
    })
}
