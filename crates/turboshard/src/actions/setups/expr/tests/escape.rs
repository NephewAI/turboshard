//! `hashFiles` never reads what lies outside the workspace.

use crate::tests::support::{Budget, Cases};
use std::path::{Path, PathBuf};

use bolero::{TypeGenerator, check};

use super::fixture::DocsFile;

/// A piece of a pattern, most of them aimed out of the workspace.
#[derive(Debug, Clone, Copy, TypeGenerator)]
enum Piece {
    /// `..`.
    Up,
    /// `/`.
    Slash,
    /// `*`.
    Star,
    /// `**`.
    Deep,
    /// The secret's name.
    Secret,
    /// The link to it.
    Link,
    /// The absolute path of the directory above the workspace.
    Above,
}

impl Piece {
    /// The text of the piece.
    fn text(self, above: &Path) -> String {
        match self {
            Self::Up => "..".into(),
            Self::Slash => "/".into(),
            Self::Star => "*".into(),
            Self::Deep => "**".into(),
            Self::Secret => "secret.txt".into(),
            Self::Link => "link.txt".into(),
            Self::Above => above.display().to_string(),
        }
    }
}

impl Piece {
    /// `hashFiles` of `pattern` in a workspace beside a `secret` file.
    fn hashed(pattern: &[Self], secret: u8) -> std::io::Result<String> {
        let above = tempfile::tempdir()?;
        let workspace = above.path().join("work");
        std::fs::create_dir(&workspace)?;
        std::fs::write(above.path().join("secret.txt"), [secret])?;
        std::fs::write(workspace.join("own.txt"), b"own")?;
        std::os::unix::fs::symlink(
            "../secret.txt",
            workspace.join("link.txt"),
        )?;
        let text: String =
            pattern.iter().map(|p| p.text(above.path())).collect();
        let context = DocsFile::empty().context(PathBuf::from(&workspace));
        let value = context.evaluate(&format!("hashFiles('{text}')"));
        Ok(value.map(|v| v.render()).unwrap_or_default())
    }
}

/// How many cases the property below runs.
static ESCAPES: Budget = Budget::of(Cases::PLENTY);

#[test]
fn no_file_outside_the_workspace_contributes_whatever_the_pattern() {
    check!().with_type::<(Vec<Piece>, u8, u8)>().for_each(
        |(pattern, one, other)| {
            if !ESCAPES.spend() {
                return Ok(());
            }
            assert_eq!(
                Piece::hashed(pattern, *one)?,
                Piece::hashed(pattern, *other)?
            );
            Ok::<_, std::io::Error>(())
        },
    );
}
