//! The files a case writes.

use super::Case;
use super::kinds::{Lock, Section, Spec, Which};

impl Case {
    /// The root package.json.
    pub(super) fn package_json(self) -> String {
        let (key, _) = self.section.key();
        let turbo = match self.spec {
            Spec::Exact(which) => which.text(),
            Spec::Range(_) => "^1.0.0",
        };
        let list = format!(r#","{key}":{{"turbo":"{turbo}"}}"#);
        let listed = if self.section == Section::Neither {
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
            Spec::Range(Lock::Resolves(which)) => {
                Some(Self::resolving(key, which))
            }
            Spec::Range(Lock::Absent) => None,
            Spec::Range(Lock::Lacks) | Spec::Exact(_) => {
                Some("lockfileVersion: '9.0'\nimporters:\n  .: {}\n".to_owned())
            }
        }
    }

    /// A lockfile that resolves the range to `which`.
    fn resolving(key: &str, which: Which) -> String {
        let v = which.text();
        format!(
            "lockfileVersion: '9.0'\nimporters:\n  .:\n    {key}:\n      \
             turbo:\n        specifier: ^1.0.0\n        version: {v}\n\n\
             packages:\n\n  turbo@{v}:\n    resolution: \
             {{integrity: sha512-aaa}}\n\nsnapshots:\n\n  turbo@{v}: {{}}\n"
        )
    }
}
