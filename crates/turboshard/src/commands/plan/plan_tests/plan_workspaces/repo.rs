//! Test code that writes a generated workspace to disk.

use std::path::Path;

use super::Failure;
use super::workspace::{CONFIG, PlanWorkspace};
use crate::commands::commands_tests::command_cases::git::init_and_commit;
use crate::commands::commands_tests::command_cases::mock::MockCase;
use crate::commands::commands_tests::command_cases::pnpm::PnpmRoot;

/// The `turbo.json` that every workspace shares.
const TURBO_JSON: &str = concat!(
    r#"{"tasks":{"#,
    r#""build":{"dependsOn":["^build"],"#,
    r#""inputs":["src/**","package.json"],"outputs":["out/**"]},"#,
    r#""test":{"dependsOn":["build"],"#,
    r#""inputs":["src/**","package.json"],"outputs":["out/**"]}"#,
    r#"}}"#,
);

impl PlanWorkspace {
    /// Writes the workspace under `root` as case `id` and commits it.
    pub(super) fn write_into(
        &self,
        root: &Path,
        id: usize,
    ) -> Result<(), Failure> {
        let mock = MockCase(id);
        let names: Vec<String> = (0..self.packages.len())
            .map(|n| mock.package_name(n))
            .collect();
        let shared = PnpmRoot {
            turbo_json: TURBO_JSON,
            config: CONFIG,
            packages: names.len(),
        };
        shared.write_shared_files(root)?;
        let mut packages = self.packages.iter().enumerate();
        packages.try_for_each(|(n, package)| {
            package.write_package_files(root, n, &names)
        })?;
        init_and_commit(root)
    }
}
