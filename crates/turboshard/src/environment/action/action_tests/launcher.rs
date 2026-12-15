//! Scenarios for the launcher, which unpacks the brotli binary and execs it.

use std::fs;
use std::io::Write;
use std::path::Path;
use std::process::{Child, Command, Output, Stdio};

use rstest::rstest;
use tempfile::TempDir;

use super::helpers::ACTION_DIR;

fn run_node(args: &[&str], stdin: &[u8]) -> Output {
    let mut child = Command::new("node")
        .args(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    child.stdin.take().unwrap().write_all(stdin).unwrap();
    child.wait_with_output().unwrap()
}

fn compress_brotli(bytes: &[u8]) -> Vec<u8> {
    let script = "const { brotliCompressSync } = require('zlib');\
        const packed = brotliCompressSync(require('fs').readFileSync(0));\
        process.stdout.write(packed)";
    run_node(&["-e", script], bytes).stdout
}

fn read_platform_dir() -> String {
    let script = "process.stdout.write(process.platform + '-' + process.arch)";
    String::from_utf8(run_node(&["-e", script], b"").stdout).unwrap()
}

fn pack_script(archive: &Path) {
    let script = b"#!/bin/sh\necho launched $TURBOSHARD_ACTION_DIR\n";
    fs::write(archive, compress_brotli(script)).unwrap();
}

fn pack_garbage(archive: &Path) {
    fs::write(archive, b"not brotli at all").unwrap();
}

fn pack_nothing(_archive: &Path) {}

fn lay_out_action(root: &Path, pack: fn(&Path)) {
    let bin = root.join("bin").join(read_platform_dir());
    fs::create_dir_all(&bin).unwrap();
    fs::copy(
        Path::new(ACTION_DIR).join("index.ts"),
        root.join("index.ts"),
    )
    .unwrap();
    pack(&bin.join("turboshard.br"));
}

fn launch_action(root: &Path, runner_temp: &Path) -> Child {
    Command::new("node")
        .arg(root.join("index.ts"))
        .env("RUNNER_TEMP", runner_temp)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap()
}

#[rstest]
#[case::unpacks_and_execs(pack_script, 1, Some(0), "launched")]
#[case::parallel_jobs_share_one_runner_temp(
    pack_script,
    8,
    Some(0),
    "launched"
)]
#[case::corrupt_archive(pack_garbage, 1, Some(1), "couldn't decompress")]
#[case::missing_archive(pack_nothing, 1, Some(1), "no turboshard binary for")]
fn launcher_runs_the_unpacked_binary(
    #[case] pack: fn(&Path),
    #[case] launches: usize,
    #[case] code: Option<i32>,
    #[case] text: &str,
) {
    let action = TempDir::new().unwrap();
    let runner_temp = TempDir::new().unwrap();
    lay_out_action(action.path(), pack);
    let children: Vec<_> = (0..launches)
        .map(|_| launch_action(action.path(), runner_temp.path()))
        .collect();
    for child in children {
        let output = child.wait_with_output().unwrap();
        assert_eq!(output.status.code(), code);
        assert!(String::from_utf8_lossy(&output.stdout).contains(text));
    }
    let left: Vec<String> = fs::read_dir(runner_temp.path())
        .unwrap()
        .map(|entry| entry.unwrap().file_name().into_string().unwrap())
        .collect();
    assert_eq!(left.len(), usize::from(code == Some(0)));
    assert!(
        left.iter()
            .all(|name| name.starts_with("turboshard-") && name.len() == 27)
    );
}
