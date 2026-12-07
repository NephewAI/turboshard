//! The file contents that a version case writes: `package.json` and the
//! lockfile.

use super::VersionCase;
use super::version_kinds::{LockfileKind, NamedVersion, SectionKind, SpecKind};

impl VersionCase {
    /// Returns the root `package.json` text.
    pub(super) fn package_json(self) -> String {
        let (key, _) = self.section.section_key();
        let turbo = match self.spec {
            SpecKind::Exact(which) => which.version_text(),
            SpecKind::Range(_) => "^1.0.0",
        };
        let list = format!(r#","{key}":{{"turbo":"{turbo}"}}"#);
        let listed = if self.section == SectionKind::Neither {
            ""
        } else {
            &list
        };
        let head = r#""name":"r","private":true"#;
        format!(r#"{{{head},"packageManager":"pnpm@9.0.0"{listed}}}"#)
    }

    /// Returns the pnpm lockfile text, when there is a lockfile.
    pub(super) fn lockfile_text(self) -> Option<String> {
        let (key, _) = self.section.section_key();
        match self.spec {
            SpecKind::Range(LockfileKind::Resolves(which)) => {
                Some(Self::render_resolving_entry(key, which))
            }
            SpecKind::Range(LockfileKind::Absent) => None,
            SpecKind::Range(LockfileKind::Lacks) | SpecKind::Exact(_) => {
                Some("lockfileVersion: '9.0'\nimporters:\n  .: {}\n".to_owned())
            }
        }
    }

    /// Renders a lockfile that resolves the range to `which`.
    fn render_resolving_entry(key: &str, which: NamedVersion) -> String {
        let v = which.version_text();
        format!(
            "lockfileVersion: '9.0'\nimporters:\n  .:\n    {key}:\n      \
             turbo:\n        specifier: ^1.0.0\n        version: {v}\n\n\
             packages:\n\n  turbo@{v}:\n    resolution: \
             {{integrity: sha512-aaa}}\n\nsnapshots:\n\n  turbo@{v}: {{}}\n"
        )
    }
}
