//! Small tools the cases lean on.

use std::io::{Read, Write};
use std::process::{Command, Stdio};

use super::case::Case;
use super::server::Tamper;

/// Pipes `input` through a command and returns its output.
pub fn pipe(program: &str, args: &[&str], input: &[u8]) -> Vec<u8> {
    let child = Command::new(program)
        .args(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn();
    let Ok(mut child) = child else { return vec![] };
    if let Some(mut stdin) = child.stdin.take() {
        stdin.write_all(input).ok();
    }
    let mut out = vec![];
    if let Some(mut stdout) = child.stdout.take() {
        stdout.read_to_end(&mut out).ok();
    }
    child.wait().ok();
    out
}

/// The SHA-256 of some bytes, as hex.
pub fn sha256(bytes: &[u8]) -> Option<String> {
    let sum = pipe("sha256sum", &[], bytes);
    let sum = String::from_utf8_lossy(&sum);
    sum.split_whitespace().next().map(str::to_owned)
}

/// The fake binary for a build: it records what it saw, then exits with `code`.
pub fn binary(key: &str, code: u8) -> Vec<u8> {
    let script = "#!/bin/sh\nprintf '%s' \
        \"${TURBOSHARD_NO_MATCHING_BUILD-unset}\" > \"$FAKE_OUT\"\n";
    format!("{script}exit {code}\n# {key}\n").into_bytes()
}

/// The build's key for a turbo version and target.
pub fn key(turbo: &str, target: &str) -> String {
    format!("1.0.0+turbo.{turbo}-{target}")
}

/// The item at an index, or an error saying the generator ran past the list.
pub fn pick<T: Copy>(items: &[T], index: usize) -> std::io::Result<T> {
    items
        .get(index)
        .copied()
        .ok_or_else(|| std::io::Error::other("index past the list"))
}

/// A case with a package.json pin, or an error when no server could start.
pub fn case(
    code: u8,
    tamper: Tamper,
    pin: Option<&str>,
) -> std::io::Result<Case> {
    let case =
        Case::new(code, tamper).ok_or(std::io::Error::other("no server"))?;
    case.pin(pin)?;
    Ok(case)
}
