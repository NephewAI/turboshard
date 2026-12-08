//! This module holds the `post-if` of a post action and the action that has
//! one.

use std::io;

use super::test_repo::TestRepo;
use crate::ConditionStatus;

/// The `post-if` of a post action.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(in super::super) enum PostIf {
    /// The `success()` condition.
    Success,
    /// The `failure()` condition.
    Failure,
    /// The `always()` condition.
    Always,
    /// The `cancelled()` condition.
    Cancelled,
    /// No condition is written, so the default `always()` applies.
    Default,
}

impl PostIf {
    /// Lists every kind.
    pub(in super::super) const ALL: [Self; 5] = [
        Self::Success,
        Self::Failure,
        Self::Always,
        Self::Cancelled,
        Self::Default,
    ];

    /// Returns a name that is safe to use as a directory.
    pub(in super::super) fn safe_dir_name(self) -> &'static str {
        match self {
            Self::Success => "success",
            Self::Failure => "failure",
            Self::Always => "always",
            Self::Cancelled => "cancelled",
            Self::Default => "default",
        }
    }

    /// Returns the `post-if` line, if there is one.
    fn render_post_if_line(self) -> &'static str {
        match self {
            Self::Success => "  post-if: success()\n",
            Self::Failure => "  post-if: failure()\n",
            Self::Always => "  post-if: always()\n",
            Self::Cancelled => "  post-if: cancelled()\n",
            Self::Default => "",
        }
    }

    /// Returns the `if` that an entry of a steps `post:` writes for this kind,
    /// if there is one.
    pub(in super::super) fn write_condition_text(self) -> Option<&'static str> {
        match self {
            Self::Success => Some("success()"),
            Self::Failure => Some("failure()"),
            Self::Always => Some("always()"),
            Self::Cancelled => Some("cancelled()"),
            Self::Default => None,
        }
    }

    /// Returns whether the post step runs when the shard ends with `status`.
    pub(in super::super) fn runs_when_shard_ends(
        self,
        status: ConditionStatus,
    ) -> bool {
        match self {
            Self::Success => status == ConditionStatus::Success,
            Self::Failure => status == ConditionStatus::Failure,
            Self::Cancelled => status == ConditionStatus::Cancelled,
            Self::Always | Self::Default => true,
        }
    }

    /// Writes a JavaScript action whose post step prints `POST <tag>`.
    pub(in super::super) fn write_post_action(
        self,
        repo: &TestRepo,
    ) -> io::Result<()> {
        let dir = format!(".github/actions/post-{}", self.safe_dir_name());
        let yaml = format!(
            concat!(
                "name: post\ninputs:\n  tag: {{}}\nruns:\n  using: node24\n",
                "  main: index.js\n  post: index.js\n{}"
            ),
            self.render_post_if_line()
        );
        repo.write_file(&format!("{dir}/action.yml"), &yaml)?;
        let js = concat!(
            "if (process.env.STATE_r) {\n",
            "  console.log('POST ' + process.env.INPUT_TAG);\n",
            "} else {\n",
            "  require('node:fs').appendFileSync(process.env.GITHUB_STATE, ",
            "'r=1\\n');\n",
            "}\n"
        );
        repo.write_file(&format!("{dir}/index.js"), js)
    }
}
