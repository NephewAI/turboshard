//! The files a case writes.

use super::VersionCase;
use super::kinds::{LockfileKind, SectionKind, SpecKind, WhichFile};

impl VersionCase {
    /// The root package.json.
    pub(super) fn package_json(self) -> String {
        let (key, _) = self.section.key();
        let turbo = match self.spec {
            SpecKind::Exact(which) => which.text(),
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

    /// The pnpm lockfile, when there is one.
    pub(super) fn lockfile(self) -> Option<String> {
        let (key, _) = self.section.key();
        match self.spec {
            SpecKind::Range(LockfileKind::Resolves(which)) => {
                Some(Self::resolving(key, which))
            }
            SpecKind::Range(LockfileKind::Absent) => None,
            SpecKind::Range(LockfileKind::Lacks) | SpecKind::Exact(_) => {
                Some("lockfileVersion: '9.0'\nimporters:\n  .: {}\n".to_owned())
            }
        }
    }

    /// A lockfile that resolves the range to `which`.
    fn resolving(key: &str, which: WhichFile) -> String {
        let v = which.text();
        format!(
            "lockfileVersion: '9.0'\nimporters:\n  .:\n    {key}:\n      \
             turbo:\n        specifier: ^1.0.0\n        version: {v}\n\n\
             packages:\n\n  turbo@{v}:\n    resolution: \
             {{integrity: sha512-aaa}}\n\nsnapshots:\n\n  turbo@{v}: {{}}\n"
        )
    }
}
