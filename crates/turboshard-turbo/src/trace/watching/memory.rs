//! Reads the memory of a paused caller through `/proc/<tid>/mem`.

use std::fs::File;
use std::io;
use std::os::unix::fs::FileExt as _;

/// The longest path the kernel takes.
const PATH_LIMIT: usize = 4096;
/// How many bytes to read at a time.
const CHUNK_LIMIT: usize = 512;
/// The size of a page, which a read must not cross into an unmapped one.
const PAGE_SIZE: u64 = 4096;

/// The memory of one thread's process.
#[derive(Debug)]
pub(super) struct CallerMemory(File);

impl CallerMemory {
    /// Opens the memory of the process that thread `thread` belongs to.
    pub(super) fn open_memory(thread: u32) -> io::Result<Self> {
        File::open(format!("/proc/{thread}/mem")).map(Self)
    }

    /// Reads the 64-bit word at `address`.
    pub(super) fn read_word(&self, address: u64) -> Option<u64> {
        let mut bytes = [0u8; 8];
        self.0.read_exact_at(&mut bytes, address).ok()?;
        Some(u64::from_ne_bytes(bytes))
    }

    /// Reads a NUL-terminated string at `start`, a page-bounded chunk at a
    /// time.
    pub(super) fn read_c_string(&self, start: u64) -> Option<String> {
        let mut text = Vec::new();
        let mut address = start;
        while text.len() < PATH_LIMIT {
            let chunk = self.read_chunk(address)?;
            let end = chunk.iter().position(|byte| *byte == 0);
            text.extend_from_slice(chunk.get(..end.unwrap_or(chunk.len()))?);
            if end.is_some() {
                return Some(String::from_utf8_lossy(&text).into_owned());
            }
            address = address.saturating_add(u64::try_from(chunk.len()).ok()?);
        }
        None
    }

    /// Reads up to a chunk of bytes at `address`, without crossing a page.
    fn read_chunk(&self, address: u64) -> Option<Vec<u8>> {
        let room = PAGE_SIZE.saturating_sub(address.checked_rem(PAGE_SIZE)?);
        let mut chunk = vec![0u8; usize::try_from(room).ok()?.min(CHUNK_LIMIT)];
        let read = self
            .0
            .read_at(&mut chunk, address)
            .ok()
            .filter(|read| *read > 0)?;
        chunk.truncate(read);
        Some(chunk)
    }
}
