//! The config file's name and text, with an index of where each key and value
//! is written.

use std::collections::BTreeMap;
use std::sync::Arc;

use miette::{NamedSource, SourceSpan};
use saphyr_parser::Parser;

use crate::error::ConfigError;

mod key;
mod spans;

pub use key::KeyPath;
use spans::{CharSpan, KeySpan, SpanBuilder};

/// # Config Source Text
///
/// The config file's name and text, together with the position of each key and
/// value, so that errors can point at the exact place.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ConfigSource {
    /// The file name and text in the form that miette diagnostics hold.
    named: NamedSource<Arc<str>>,
    /// The key and value spans of every node in the file, indexed by its key
    /// path.
    spans: BTreeMap<KeyPath, KeySpan>,
}

impl ConfigSource {
    /// # Index YAML Source
    ///
    /// Parses YAML text and records where each key and value is written. The
    /// name only labels error reports.
    ///
    /// # Examples
    ///
    /// ```
    /// use turboshard_config::{ConfigSource, KeyPath};
    ///
    /// let source = ConfigSource::index_yaml("c.yml", "a: 1\nb: 2\n").unwrap();
    /// let at = source.value_span_at(&KeyPath::default().with_key("b"));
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

    /// # Source File Text
    ///
    /// Returns the full text of the config file.
    #[must_use]
    pub fn file_text(&self) -> &str {
        self.named.inner()
    }

    /// # Named Source
    ///
    /// Returns the file name and text in the form that a diagnostic holds.
    #[must_use]
    pub fn to_named_source(&self) -> NamedSource<Arc<str>> {
        self.named.clone()
    }

    /// # Key Span Lookup
    ///
    /// Returns where the key at the path is written, or where its nearest
    /// ancestor is when the path has no span.
    #[must_use]
    pub fn key_span_at(&self, path: &KeyPath) -> SourceSpan {
        self.nearest_span(path, |span| &span.key)
    }

    /// # Value Span Lookup
    ///
    /// Returns where the value at the path is written, or where its nearest
    /// ancestor's value is when the path has no span.
    #[must_use]
    pub fn value_span_at(&self, path: &KeyPath) -> SourceSpan {
        self.nearest_span(path, |span| &span.value)
    }

    /// Builds a syntax error at the given place in this file, with an optional
    /// suggested fix.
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

    /// Returns the key or value span of the path, or of its nearest ancestor,
    /// converted to bytes.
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
mod source_tests;
