//! The preload shim built from its source, for the tests of this crate and of
//! the crates that run its recorder.

use std::io;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

/// The shim's C source.
const SOURCE: &str = include_str!("../../shim/trace_shim.c");

/// Where the built shim lives, once built.
static BUILT: OnceLock<PathBuf> = OnceLock::new();

/// # Test Shim
///
/// Builds the preload shim once for the test process, with the C compiler on
/// `PATH`.
#[derive(Debug, Clone, Copy)]
pub struct TestShim;

impl TestShim {
    /// # Build Test Shim
    ///
    /// Compiles the shim into a temporary directory the first time it is
    /// called, and returns the library. It fails when the directory or the
    /// compiler does.
    pub fn build_test_shim() -> io::Result<&'static Path> {
        BUILT
            .get()
            .map_or_else(
                || {
                    Self::compile_preload(SOURCE)
                        .map(|built| BUILT.get_or_init(|| built))
                },
                Ok,
            )
            .map(PathBuf::as_path)
    }

    /// Writes the C code into a new directory and compiles it there to a
    /// library that a program can preload.
    pub(crate) fn compile_preload(code: &str) -> io::Result<PathBuf> {
        let dir = tempfile::tempdir()?.keep();
        let source = dir.join("trace_shim.c");
        let library = dir.join("trace_shim.so");
        std::fs::write(&source, code)?;
        std::process::Command::new("cc")
            .args(["-shared", "-fPIC", "-O2", "-U_FORTIFY_SOURCE"])
            .arg("-o")
            .arg(&library)
            .arg(&source)
            .status()
            .and_then(|status| {
                status
                    .success()
                    .then_some(library)
                    .ok_or_else(|| io::Error::other("the shim does not build"))
            })
    }
}
