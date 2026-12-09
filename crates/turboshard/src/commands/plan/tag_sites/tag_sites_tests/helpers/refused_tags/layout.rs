//! Test code that writes a site's `turbo.json` files and records the tag's
//! place in them.

use std::fs;
use std::path::Path;

use super::{PlacedTag, TagDecoy, TagExtension, TagHome};
use super::{TagPlace, TagSite};
use turboshard_setups::protocol::{SourceColumn, SourceLine};

impl TagSite {
    /// Writes the site's files under `root` and says where the tag is.
    pub(crate) fn write_site(&self, root: &Path) -> std::io::Result<TagPlace> {
        let name = match self.extension {
            TagExtension::Json => "turbo.json",
            TagExtension::Jsonc => "turbo.jsonc",
        };
        let own = format!("{}/{name}", Self::DIR);
        let (tagged, line, column) = self.collect_tagged_lines();
        let (files, file) = match self.home {
            TagHome::Own => (vec![(own.clone(), tagged)], own),
            TagHome::Root => (
                vec![
                    (own, self.collect_untagged_lines()),
                    (name.into(), tagged),
                ],
                name.to_owned(),
            ),
        };
        files.into_iter().try_for_each(|(path, lines)| {
            let path = root.join(path);
            fs::create_dir_all(path.parent().unwrap_or(root))?;
            fs::write(path, lines.join("\n"))
        })?;
        Ok(TagPlace {
            file,
            line: SourceLine(line),
            column: SourceColumn(column),
        })
    }

    /// Gives the top-level lines that hold the literal without tagging.
    fn top_decoy(&self) -> Vec<String> {
        let literal = self.literal_text();
        match self.decoy {
            TagDecoy::Line => vec![format!("  // {literal}")],
            TagDecoy::Block => {
                vec!["  /*".into(), format!("  {literal}"), "*/".into()]
            }
            TagDecoy::None | TagDecoy::Description | TagDecoy::OtherTask => {
                Vec::new()
            }
        }
    }

    /// Gives the `description` entry of a task, which holds the literal for
    /// the description decoy.
    fn task_description(&self) -> Option<String> {
        matches!(self.decoy, TagDecoy::Description)
            .then(|| format!("      \"description\": {},", self.literal_text()))
    }

    /// Gives the lines among the tasks that hold the literal in the tags of
    /// another task.
    fn task_decoy(&self) -> Vec<String> {
        match (self.decoy, self.placed) {
            (TagDecoy::OtherTask, PlacedTag::Task) => vec![format!(
                "    \"test\": {{\"tags\": [{}]}},",
                self.literal_text()
            )],
            _ => Vec::new(),
        }
    }

    /// Gives the package's lines, which extend the root and tag nothing.
    fn collect_untagged_lines(&self) -> Vec<String> {
        let top = ["{".to_owned(), "  \"extends\": [\"//\"],".into()];
        let tasks = ["  \"tasks\": {".to_owned()];
        let description = self
            .task_description()
            .map_or_else(String::new, |line| line.trim().to_owned());
        let build =
            [format!("    \"build\": {{{description} \"outputs\": []}}")];
        let end = ["  }".to_owned(), "}".into()];
        top.into_iter()
            .chain(self.top_decoy())
            .chain(tasks)
            .chain(self.task_decoy())
            .chain(build)
            .chain(end)
            .collect()
    }

    /// Gives the lines that write the tag, with the line and column of the tag.
    fn collect_tagged_lines(&self) -> (Vec<String>, u32, u32) {
        let task = match self.placed {
            PlacedTag::Task => "build",
            PlacedTag::Elsewhere => "test",
        };
        let before = ["{".to_owned()]
            .into_iter()
            .chain(self.top_decoy())
            .chain(["  \"tasks\": {".to_owned()])
            .chain(self.task_decoy())
            .chain([format!("    \"{task}\": {{")])
            .chain(self.task_description())
            .collect::<Vec<_>>();
        let key = "      \"tags\": [\"$TURBO_EXTENDS$\", ";
        let count = |n: usize| u32::try_from(n).unwrap_or(u32::MAX);
        let line = count(before.len()).saturating_add(1);
        let column = count(key.len()).saturating_add(1);
        let lines = before
            .into_iter()
            .chain([
                format!("{key}{}]", self.literal_text()),
                "    }".into(),
                "  }".into(),
                "}".into(),
            ])
            .collect();
        (lines, line, column)
    }
}
