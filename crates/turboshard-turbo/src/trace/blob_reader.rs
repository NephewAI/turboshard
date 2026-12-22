//! Reads the text of tracked files from one `git cat-file --batch` process,
//! each path once.

use std::collections::BTreeMap;
use std::io::{BufRead as _, BufReader, Read as _, Write as _};
use std::path::PathBuf;
use std::process::{Child, ChildStdout, Command, Stdio};

use super::blob::BlobId;
use super::paths::RepoPath;

/// What git says about one blob id.
enum BlobAnswer {
    /// Git holds the blob, with this content.
    Held(Vec<u8>),
    /// Git holds no such blob.
    Missing,
}

/// A running `git cat-file --batch`, which answers one blob id per line.
#[derive(Debug)]
struct BatchProcess {
    /// The process, whose standard input takes the blob ids.
    child: Child,
    /// The answers.
    answers: BufReader<ChildStdout>,
}

impl BatchProcess {
    /// Starts the process in the repository at `root`.
    fn start_batch(root: &PathBuf) -> Option<Self> {
        let mut child = Command::new("git")
            .arg("-C")
            .arg(root)
            .args(["cat-file", "--batch"])
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()
            .ok()?;
        let answers = BufReader::new(child.stdout.take()?);
        Some(Self { child, answers })
    }

    /// Asks for `blob`, and reads the header and the content that answer;
    /// `None` means the process failed.
    fn request_blob(&mut self, blob: &BlobId) -> Option<BlobAnswer> {
        let asked = self.child.stdin.as_mut()?;
        writeln!(asked, "{blob}")
            .and_then(|()| asked.flush())
            .ok()?;
        let mut header = String::new();
        self.answers
            .read_line(&mut header)
            .ok()
            .filter(|read| *read > 0)?;
        // A held blob answers `id blob length`, a missing one `id missing`.
        let Some(length) = header.split_whitespace().nth(2) else {
            return Some(BlobAnswer::Missing);
        };
        let length: u64 = length.parse().ok()?;
        let mut content = Vec::new();
        // The content ends with a newline of its own.
        let answered = length.saturating_add(1);
        let mut limited = (&mut self.answers).take(answered);
        limited.read_to_end(&mut content).ok()?;
        content.pop();
        Some(BlobAnswer::Held(content))
    }
}

impl Drop for BatchProcess {
    /// Closes the input, which ends the process, and collects it.
    fn drop(&mut self) {
        self.child.wait().ok();
    }
}

/// # Blob Reader
///
/// The texts of the files read so far and the process that reads more.
#[derive(Debug)]
pub(super) struct BlobReader {
    /// The repository root.
    root: PathBuf,
    /// The process, started by the first read and dropped when it fails.
    process: Option<BatchProcess>,
    /// Each path read, with its text, or `None` when it has no text.
    texts: BTreeMap<RepoPath, Option<String>>,
}

impl BlobReader {
    /// Reads from the repository at `root`.
    pub(super) const fn new(root: PathBuf) -> Self {
        Self {
            root,
            process: None,
            texts: BTreeMap::new(),
        }
    }

    /// Reads the text of the file at `path`, whose blob is `blob`; `None` for
    /// a blob git does not hold or that is not UTF-8.
    pub(super) fn read_blob(
        &mut self,
        path: &RepoPath,
        blob: &BlobId,
    ) -> Option<String> {
        if let Some(text) = self.texts.get(path) {
            return text.clone();
        }
        let mut process = self
            .process
            .take()
            .or_else(|| BatchProcess::start_batch(&self.root))?;
        let answer = process.request_blob(blob)?;
        self.process = Some(process);
        let text = match answer {
            BlobAnswer::Held(content) => String::from_utf8(content).ok(),
            BlobAnswer::Missing => None,
        };
        self.texts.insert(path.clone(), text.clone());
        text
    }
}
