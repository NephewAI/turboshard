//! The turbo.json files of a site, and where their tag is.

use super::kinds::{Decoy, Ending, Extension, Home, Lead, Placed};
use super::support::Site;
use crate::actions::protocol::SourcePlace;
use crate::actions::protocol::{Column, Line, SourcePath};

/// A file to write.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Written {
    /// The path from the checkout.
    pub(super) path: String,
    /// The text.
    pub(super) text: String,
}

/// The files a site writes.
pub(super) struct Layout<'a>(pub(super) &'a Site);

impl Layout<'_> {
    /// The files to write, and where the tag is.
    pub(super) fn files(&self) -> (Vec<Written>, SourcePlace) {
        let site = self.0;
        let (tagged, line, column) = self.tagged();
        let name = match site.extension {
            Extension::Json => "turbo.json",
            Extension::Jsonc => "turbo.jsonc",
        };
        let own = format!("{}/{name}", Site::DIR);
        let (files, file) = match site.home {
            Home::Own => (vec![(own.clone(), tagged)], own),
            Home::Root => {
                let both = vec![(own, self.untagged()), (name.into(), tagged)];
                (both, name.to_owned())
            }
        };
        let eol = match site.ending {
            Ending::Lf => "\n",
            Ending::Crlf => "\r\n",
        };
        let written = files.into_iter().map(|(path, lines)| Written {
            path,
            text: lines.join(eol),
        });
        let file = SourcePath::from(file);
        let at = SourcePlace {
            file,
            line: Line(line),
            column: Column(column),
        };
        (written.collect(), at)
    }

    /// Lines at the top level that hold the literal without tagging.
    fn top_decoy(&self) -> Vec<String> {
        let pad = " ".repeat(self.0.indent);
        let literal = self.0.literal();
        match self.0.decoy {
            Decoy::Line => vec![format!("{pad}// {literal}")],
            Decoy::Block => {
                vec![format!("{pad}/*"), format!("{pad}{literal}"), "*/".into()]
            }
            Decoy::Description => {
                vec![format!("{pad}\"description\": {literal},")]
            }
            Decoy::None | Decoy::OtherTask => Vec::new(),
        }
    }

    /// Lines among the tasks that hold the literal in another task's tags.
    fn task_decoy(&self) -> Vec<String> {
        let pad = " ".repeat(self.0.indent);
        let literal = self.0.literal();
        match (self.0.decoy, self.0.placed) {
            (Decoy::OtherTask, Placed::Task) => {
                vec![format!("{pad}{pad}\"test\": {{\"tags\": [{literal}]}},")]
            }
            _ => Vec::new(),
        }
    }

    /// The package's lines, which extend the root and tag nothing.
    fn untagged(&self) -> Vec<String> {
        let pad = " ".repeat(self.0.indent);
        let mut lines = vec!["{".to_owned(), "  \"extends\": [\"//\"],".into()];
        lines.extend(self.top_decoy());
        lines.push(format!("{pad}\"tasks\": {{"));
        lines.extend(self.task_decoy());
        lines.push(format!("{pad}{pad}\"build\": {{\"outputs\": []}}"));
        lines.extend(["  }".into(), "}".into()]);
        lines
    }

    /// The lines that write the tag, and the tag's line and column.
    fn tagged(&self) -> (Vec<String>, u32, u32) {
        let pad = " ".repeat(self.0.indent);
        let mut lines = vec!["{".to_owned()];
        lines.extend(self.top_decoy());
        lines.push(format!("{pad}\"tasks\": {{"));
        lines.extend(self.task_decoy());
        let task = match self.0.placed {
            Placed::Task => "build",
            Placed::Elsewhere => "test",
        };
        lines.push(format!("{pad}{pad}\"{task}\": {{"));
        let literal = self.0.literal();
        let tags = format!("{pad}{pad}{pad}\"tags\": [");
        let key = match self.0.lead {
            Lead::Line => {
                lines.push(format!("{tags} // {literal}"));
                format!("{pad}{pad}{pad}\"$TURBO_EXTENDS$\", ")
            }
            lead => {
                let inline = lead.inline(&literal);
                format!("{tags}{inline}\"$TURBO_EXTENDS$\", ")
            }
        };
        let count = |n: usize| u32::try_from(n).unwrap_or(u32::MAX);
        let column = count(key.chars().count()).saturating_add(1);
        let line = count(lines.len()).saturating_add(1);
        lines.push(format!("{key}{}]", self.0.literal()));
        lines.extend([format!("{pad}{pad}}}"), format!("{pad}}}"), "}".into()]);
        (lines, line, column)
    }
}
