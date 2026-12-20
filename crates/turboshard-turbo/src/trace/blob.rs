//! The blob id that git gives a file's content.

use std::fs::File;
use std::io::{self, BufRead as _, BufReader, Read};
use std::os::unix::ffi::OsStrExt as _;
use std::path::Path;

use bolero_generator::{TypeGenerator, ValueGenerator, produce};
use gix_hash::{Kind, ObjectId};
use serde::{Deserialize, Deserializer, Serialize, Serializer, de};

/// # Git Blob Identifier
///
/// The id that git gives the content of a file, or the target of a symbolic
/// link: the SHA-1 of `blob <length>`, a NUL, then the bytes.
#[derive(Debug, Clone, PartialEq, Eq, TypeGenerator)]
pub struct BlobId(
    #[generator(produce::<[u8; 20]>().map_gen(ObjectId::from))] ObjectId,
);

impl BlobId {
    /// Hashes the file, or the target of the link, at `path`.
    pub(crate) fn hash_path(path: &Path) -> io::Result<Self> {
        let meta = std::fs::symlink_metadata(path)?;
        if meta.file_type().is_symlink() {
            let target = std::fs::read_link(path)?;
            let bytes = target.as_os_str().as_bytes();
            Self::hash_reader(u64::try_from(bytes.len()).unwrap_or(0), bytes)
        } else {
            Self::hash_reader(meta.len(), File::open(path)?)
        }
    }

    /// Reads a blob id from its 40 hexadecimal digits.
    pub(crate) fn from_hex(text: &str) -> Option<Self> {
        ObjectId::from_hex(text.as_bytes()).ok().map(Self)
    }

    /// Hashes `bytes` as a git blob.
    pub(crate) fn hash_bytes(bytes: &[u8]) -> Self {
        Self::hash_reader(u64::try_from(bytes.len()).unwrap_or(0), bytes)
            .unwrap_or_else(|_| Self(ObjectId::null(Kind::Sha1)))
    }

    /// Hashes `length` bytes read from `reader` as a git blob.
    fn hash_reader(length: u64, reader: impl Read) -> io::Result<Self> {
        let mut hasher = gix_hash::hasher(Kind::Sha1);
        hasher.update(format!("blob {length}\0").as_bytes());
        let mut reader = BufReader::new(reader);
        loop {
            let chunk = reader.fill_buf()?;
            if chunk.is_empty() {
                break;
            }
            hasher.update(chunk);
            let used = chunk.len();
            reader.consume(used);
        }
        hasher
            .try_finalize()
            .map(Self)
            .map_err(|error| io::Error::other(error.to_string()))
    }
}

impl std::fmt::Display for BlobId {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        self.0.fmt(f)
    }
}

impl Serialize for BlobId {
    fn serialize<S: Serializer>(
        &self,
        serializer: S,
    ) -> Result<S::Ok, S::Error> {
        serializer.collect_str(&self.0)
    }
}

impl<'de> Deserialize<'de> for BlobId {
    fn deserialize<D: Deserializer<'de>>(
        deserializer: D,
    ) -> Result<Self, D::Error> {
        let text = String::deserialize(deserializer)?;
        ObjectId::from_hex(text.as_bytes())
            .map(Self)
            .map_err(de::Error::custom)
    }
}
