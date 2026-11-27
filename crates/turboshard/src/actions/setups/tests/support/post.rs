//! A post action's `post-if`, and the action that has one.

use std::io;

use super::repo::Repo;
use crate::actions::setups::ShardStatus;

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
    pub(in super::super) fn name(self) -> &'static str {
        match self {
            Self::Success => "success",
            Self::Failure => "failure",
            Self::Always => "always",
            Self::Cancelled => "cancelled",
            Self::Default => "default",
        }
    }

    /// The `post-if` line, if any.
    fn line(self) -> &'static str {
        match self {
            Self::Success => "  post-if: success()\n",
            Self::Failure => "  post-if: failure()\n",
            Self::Always => "  post-if: always()\n",
            Self::Cancelled => "  post-if: cancelled()\n",
            Self::Default => "",
        }
    }

    /// Whether the post step runs when the shard ends with `status`.
    pub(in super::super) fn holds(self, status: ShardStatus) -> bool {
        match self {
            Self::Success => status == ShardStatus::Success,
            Self::Failure => status == ShardStatus::Failure,
            Self::Cancelled => status == ShardStatus::Cancelled,
            Self::Always | Self::Default => true,
        }
    }

    /// Writes a JavaScript action whose post prints `POST <tag>`.
    pub(in super::super) fn install(self, repo: &Repo) -> io::Result<()> {
        let dir = format!(".github/actions/post-{}", self.name());
        let yaml = format!(
            concat!(
                "name: post\ninputs:\n  tag: {{}}\nruns:\n  using: node24\n",
                "  main: index.js\n  post: index.js\n{}"
            ),
            self.line()
        );
        repo.write(&format!("{dir}/action.yml"), &yaml)?;
        let js = concat!(
            "if (process.env.STATE_r) {\n",
            "  console.log('POST ' + process.env.INPUT_TAG);\n",
            "} else {\n",
            "  require('node:fs').appendFileSync(process.env.GITHUB_STATE, ",
            "'r=1\\n');\n",
            "}\n"
        );
        repo.write(&format!("{dir}/index.js"), js)
    }
}
