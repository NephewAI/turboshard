//! The config file's name and text, and where its keys and values sit.

use std::collections::BTreeMap;
use std::sync::Arc;

use miette::{NamedSource, SourceSpan};
use saphyr_parser::Parser;

use super::error::ConfigError;

mod key_path;
mod span_builder;

pub use key_path::KeyPath;
use span_builder::{CharSpan, KeySpan, SpanBuilder};

/// The config file: its name and text, and where each key and value sits.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ConfigSource {
    /// The name and text, as diagnostics hold them.
    named: NamedSource<Arc<str>>,
    /// Spans by path.
    spans: BTreeMap<KeyPath, KeySpan>,
}

impl ConfigSource {
    /// Indexes the keys and values of a YAML text; the name is for reports.
    ///
    /// # Examples
    ///
    /// ```
    /// use turboshard_config::{ConfigSource, KeyPath};
    ///
    /// let source = ConfigSource::index_yaml("c.yml", "a: 1\nb: 2\n").unwrap();
    /// let at = source.value_span_at(&KeyPath::from_root().with_key("b"));
    /// assert_eq!((at.offset(), at.len()), (8, 1));
    /// ```
    pub fn index_yaml(name: &str, text: &str) -> Result<Self, ConfigError> {
        let named = NamedSource::new(name, Arc::<str>::from(text))
            .with_language("YAML");
        let mut source = Self {
            named,
            spans: BTreeMap::new(),
        };
        let mut builder = SpanBuilder::default();
        Parser::new_from_str(text)
            .load(&mut builder, false)
            .map_err(|error| {
                let at = error.marker().index();
                let at = CharSpan(at..at).to_byte_span(text);
                source.build_syntax_error(error.info().to_owned(), at, None)
            })?;
        source.spans = builder.spans;
        Ok(source)
    }

    /// The file's text.
    #[must_use]
    pub fn file_text(&self) -> &str {
        self.named.inner()
    }

    /// The name and text, for a diagnostic to hold.
    #[must_use]
    pub fn to_named_source(&self) -> NamedSource<Arc<str>> {
        self.named.clone()
    }

    /// Where a key is written: the path's, or its nearest ancestor's.
    #[must_use]
    pub fn key_span_at(&self, path: &KeyPath) -> SourceSpan {
        self.nearest_span(path, |span| &span.key)
    }

    /// Where a value is written: the path's, or its nearest ancestor's.
    #[must_use]
    pub fn value_span_at(&self, path: &KeyPath) -> SourceSpan {
        self.nearest_span(path, |span| &span.value)
    }

    /// A syntax error at a place in this file.
    pub(crate) fn build_syntax_error(
        &self,
        message: String,
        at: SourceSpan,
        fix: Option<String>,
    ) -> ConfigError {
        ConfigError::Syntax {
            message,
            src: self.to_named_source(),
            at,
            fix,
        }
    }

    /// One end of the nearest span the file has for the path or above it.
    fn nearest_span(
        &self,
        path: &KeyPath,
        end: impl Fn(&KeySpan) -> &CharSpan,
    ) -> SourceSpan {
        let found = (0..=path.0.len()).rev().find_map(|len| {
            self.spans
                .get(&KeyPath(path.0.iter().take(len).cloned().collect()))
        });
        found.map_or_else(
            || CharSpan(0..0).to_byte_span(self.file_text()),
            |span| end(span).to_byte_span(self.file_text()),
        )
    }
}

#[cfg(test)]
mod tests;
