//! A post action's `post-if`, and the action that has one.

use std::io;

use super::test_repo::TestRepo;
use crate::ConditionStatus;

/// A post action's `post-if`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(in super::super) enum PostIf {
    /// `success()`.
    Success,
    /// `failure()`.
    Failure,
    /// `always()`.
    Always,
    /// `cancelled()`.
    Cancelled,
    /// None written, so `always()`.
    Default,
}

impl PostIf {
    /// Every kind.
    pub(in super::super) const ALL: [Self; 5] = [
        Self::Success,
        Self::Failure,
        Self::Always,
        Self::Cancelled,
        Self::Default,
    ];

    /// A directory-safe name.
    pub(in super::super) fn safe_dir_name(self) -> &'static str {
        match self {
            Self::Success => "success",
            Self::Failure => "failure",
            Self::Always => "always",
            Self::Cancelled => "cancelled",
            Self::Default => "default",
        }
    }

    /// The `post-if` line, if any.
    fn render_post_if_line(self) -> &'static str {
        match self {
            Self::Success => "  post-if: success()\n",
            Self::Failure => "  post-if: failure()\n",
            Self::Always => "  post-if: always()\n",
            Self::Cancelled => "  post-if: cancelled()\n",
            Self::Default => "",
        }
    }

    /// The `if` a steps `post:` entry writes for this kind, if any.
    pub(in super::super) fn write_condition_text(self) -> Option<&'static str> {
        match self {
            Self::Success => Some("success()"),
            Self::Failure => Some("failure()"),
            Self::Always => Some("always()"),
            Self::Cancelled => Some("cancelled()"),
            Self::Default => None,
        }
    }

    /// Whether the post step runs when the shard ends with `status`.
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

    /// Writes a JavaScript action whose post prints `POST <tag>`.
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
