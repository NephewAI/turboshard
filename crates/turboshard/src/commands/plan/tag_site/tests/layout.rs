//! The turbo.json files of a site, and where their tag is.

use super::kinds::{
    PlacedTag, TagDecoy, TagEnding, TagExtension, TagHome, TagLead,
};
use super::support::TagSite;
use turboshard_setups::protocol::SourcePlace;
use turboshard_setups::protocol::{SourceColumn, SourceLine};

/// A file to write.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct WrittenFiles {
    /// The path from the checkout.
    pub(super) path: String,
    /// The text.
    pub(super) text: String,
}

/// The files a site writes.
pub(super) struct TagLayout<'a>(pub(super) &'a TagSite);

impl TagLayout<'_> {
    /// The files to write, and where the tag is.
    pub(super) fn write_layout(&self) -> (Vec<WrittenFiles>, SourcePlace) {
        let (tagged, line, column) = self.collect_tagged_lines();
        let name = match self.0.extension {
            TagExtension::Json => "turbo.json",
            TagExtension::Jsonc => "turbo.jsonc",
        };
        let own = format!("{}/{name}", TagSite::DIR);
        let (files, file) = match self.0.home {
            TagHome::Own => (vec![(own.clone(), tagged)], own),
            TagHome::Root => {
                let both = vec![
                    (own, self.collect_untagged_lines()),
                    (name.into(), tagged),
                ];
                (both, name.to_owned())
            }
        };
        let eol = match self.0.ending {
            TagEnding::Lf => "\n",
            TagEnding::Crlf => "\r\n",
        };
        let written = files.into_iter().map(|(path, lines)| WrittenFiles {
            path,
            text: lines.join(eol),
        });
        let at = SourcePlace {
            file,
            line: SourceLine(line),
            column: SourceColumn(column),
        };
        (written.collect(), at)
    }

    /// Lines at the top level that hold the literal without tagging.
    fn top_decoy(&self) -> Vec<String> {
        let pad = " ".repeat(self.0.indent);
        let literal = self.0.literal_text();
        match self.0.decoy {
            TagDecoy::Line => vec![format!("{pad}// {literal}")],
            TagDecoy::Block => {
                vec![format!("{pad}/*"), format!("{pad}{literal}"), "*/".into()]
            }
            TagDecoy::Description => {
                vec![format!("{pad}\"description\": {literal},")]
            }
            TagDecoy::None | TagDecoy::OtherTask => Vec::new(),
        }
    }

    /// Lines among the tasks that hold the literal in another task's tags.
    fn task_decoy(&self) -> Vec<String> {
        let pad = " ".repeat(self.0.indent);
        let literal = self.0.literal_text();
        match (self.0.decoy, self.0.placed) {
            (TagDecoy::OtherTask, PlacedTag::Task) => {
                vec![format!("{pad}{pad}\"test\": {{\"tags\": [{literal}]}},")]
            }
            _ => Vec::new(),
        }
    }

    /// The package's lines, which extend the root and tag nothing.
    fn collect_untagged_lines(&self) -> Vec<String> {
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
    fn collect_tagged_lines(&self) -> (Vec<String>, u32, u32) {
        let pad = " ".repeat(self.0.indent);
        let mut lines = vec!["{".to_owned()];
        lines.extend(self.top_decoy());
        lines.push(format!("{pad}\"tasks\": {{"));
        lines.extend(self.task_decoy());
        let task = match self.0.placed {
            PlacedTag::Task => "build",
            PlacedTag::Elsewhere => "test",
        };
        lines.push(format!("{pad}{pad}\"{task}\": {{"));
        let literal = self.0.literal_text();
        let tags = format!("{pad}{pad}{pad}\"tags\": [");
        let key = match self.0.lead {
            TagLead::Line => {
                lines.push(format!("{tags} // {literal}"));
                format!("{pad}{pad}{pad}\"$TURBO_EXTENDS$\", ")
            }
            lead => {
                let inline = lead.render_inline(&literal);
                format!("{tags}{inline}\"$TURBO_EXTENDS$\", ")
            }
        };
        let count = |n: usize| u32::try_from(n).unwrap_or(u32::MAX);
        let column = count(key.chars().count()).saturating_add(1);
        let line = count(lines.len()).saturating_add(1);
        lines.push(format!("{key}{}]", self.0.literal_text()));
        lines.extend([format!("{pad}{pad}}}"), format!("{pad}}}"), "}".into()]);
        (lines, line, column)
    }
}
