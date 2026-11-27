//! The runner's file and log protocols, written and read.

use std::collections::BTreeMap;
use std::fmt::{self, Display, Write as _};
use std::fs::{File, OpenOptions};
use std::hash::{BuildHasher, Hasher, RandomState};
use std::io::{self, Write};
use std::ops::{Deref, DerefMut};
use std::path::{Path, PathBuf};
use std::str::FromStr;

use bolero_generator::TypeGenerator;
use serde::{Deserialize, Serialize};

use crate::environment::{RunnerFiles, Secret};
use crate::exit::{Classified, Exit};

text_type!(
    /// Text for a person: an annotation's message, or a masked line.
    Message
);

text_type!(
    /// A short heading: an annotation's title, or a log group's name.
    Title
);

text_type!(
    /// A path as an annotation names it, relative to the workspace.
    SourcePath
);

text_type!(
    /// The value of an action output.
    OutputValue
);

text_type!(
    /// Markdown for the step summary.
    Markdown
);

text_type!(
    /// The name of an entry in a file command's file.
    EntryName
);

text_type!(
    /// The value of an entry in a file command's file.
    EntryValue
);

/// A line number, from 1.
#[derive(
    Debug,
    Clone,
    Copy,
    PartialEq,
    Eq,
    PartialOrd,
    Ord,
    TypeGenerator,
    Serialize,
    Deserialize,
)]
pub struct Line(pub u32);

/// A column number, from 1.
#[derive(
    Debug,
    Clone,
    Copy,
    PartialEq,
    Eq,
    PartialOrd,
    Ord,
    TypeGenerator,
    Serialize,
    Deserialize,
)]
pub struct Column(pub u32);

/// How serious an annotation is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, TypeGenerator)]
pub enum Level {
    /// `::notice`.
    Notice,
    /// `::warning`.
    Warning,
    /// `::error`.
    Error,
}

/// A message the runner shows on the run page, and on a file's line when it has one.
#[derive(Debug, Clone, PartialEq, Eq, TypeGenerator)]
pub struct Annotation {
    /// A heading above the message.
    pub title: Option<Title>,
    /// The text.
    pub message: Message,
    /// The file it is about.
    pub file: Option<SourcePath>,
    /// The first line it is about.
    pub line: Option<Line>,
    /// The first column it is about.
    pub col: Option<Column>,
    /// The last line it is about.
    pub end_line: Option<Line>,
}

/// A command written to stdout for the runner to read.
#[derive(Debug, Clone, PartialEq, Eq, TypeGenerator)]
pub enum WorkflowCommand {
    /// `::error`, `::warning` or `::notice`.
    Annotation(Level, Annotation),
    /// `::group::`, which folds the lines up to the matching end.
    Group(Title),
    /// `::endgroup::`.
    EndGroup,
    /// `::add-mask::`, which hides a value in the log from here on.
    AddMask(Message),
}

/// A workflow command that borrows its text, so writing one copies nothing.
#[derive(Debug, Clone, Copy)]
enum Shown<'a> {
    /// `::error`, `::warning` or `::notice`.
    Annotation(Level, &'a Annotation),
    /// `::group::`.
    Group(&'a Title),
    /// `::endgroup::`.
    EndGroup,
    /// `::add-mask::`.
    AddMask(&'a str),
}

/// One of the outputs `action.yml` declares.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, TypeGenerator)]
pub enum ActionOutput {
    /// One matrix per job group, as a JSON object.
    Matrices,
    /// Shards per job group, as a JSON object.
    Counts,
    /// `true` when nothing needs to run.
    Empty,
    /// The planned task count.
    Tasks,
    /// The planned seconds.
    Seconds,
    /// With `defer-to`, the matrices to run if the other run fails.
    Left,
    /// The ids of the tasks that failed, space-separated.
    Failed,
    /// The path of the turboshard binary.
    Bin,
}

/// An output's name in `action.yml`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct OutputName(&'static str);

/// An output's description in `action.yml`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct OutputDescription(&'static str);

/// One name and value of a file command's file.
#[derive(Debug, Clone, PartialEq, Eq, TypeGenerator)]
pub struct Entry {
    /// The key.
    pub name: EntryName,
    /// The value, which may span lines.
    pub value: EntryValue,
}

/// The entries of a `GITHUB_OUTPUT`, `GITHUB_ENV` or `GITHUB_STATE` file, in order.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct EntryFile(Vec<Entry>);

/// How a file command's names compare, which decides what a repeated name overwrites.
#[derive(Debug, Clone, Copy, PartialEq, Eq, TypeGenerator)]
pub enum Keys {
    /// Byte for byte, as `GITHUB_ENV` does on Linux.
    Exact,
    /// Ignoring case, as `GITHUB_OUTPUT` and `GITHUB_STATE` do.
    IgnoreCase,
}

/// The directories of a `GITHUB_PATH` file, in order.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct PathFile(Vec<PathBuf>);

/// One of the runner's files that file commands go to.
#[derive(Debug, Clone, Copy, PartialEq, Eq, TypeGenerator)]
pub enum RunnerFile {
    /// `GITHUB_OUTPUT`.
    Output,
    /// `GITHUB_STEP_SUMMARY`.
    Summary,
    /// `GITHUB_PATH`.
    Path,
}

/// Something wrong writing to or reading the runner's protocols.
#[derive(Debug, thiserror::Error)]
pub enum ProtocolError {
    /// A write or open failed.
    #[error("couldn't write to the runner's files or log")]
    Io(#[from] io::Error),
    /// An output's value didn't serialize.
    #[error("couldn't serialize an output as JSON")]
    Json(#[from] serde_json::Error),
    /// A line that should be a workflow command isn't.
    #[error("`{line}` is not a workflow command")]
    NotACommand {
        /// The line.
        line: Message,
    },
    /// A command's property isn't one the runner reads.
    #[error(
        "`{property}` is not a property of a workflow command, or its value isn't right"
    )]
    BadProperty {
        /// The property as written.
        property: Message,
    },
    /// A line of a file command's file is neither `name=value` nor a heredoc start.
    #[error(
        "line {line}: `{text}` is neither `name=value` nor `name<<DELIMITER`"
    )]
    BadEntry {
        /// Its line number.
        line: Line,
        /// The line.
        text: Message,
    },
    /// A heredoc's closing delimiter never comes.
    #[error(
        "the value of `{name}` never ends: no later line holds its delimiter"
    )]
    Unterminated {
        /// The entry that was open.
        name: EntryName,
    },
    /// A directory for `GITHUB_PATH` that a one-line file can't hold.
    #[error("a directory for the path file must be text without line breaks")]
    BadPath,
    /// The runner didn't set the variable naming a file.
    #[error("{file} isn't set: this isn't a GitHub Actions step")]
    NoFile {
        /// The file that is missing.
        file: RunnerFile,
    },
}

impl Classified for ProtocolError {
    fn exit(&self) -> Exit {
        match self {
            Self::NoFile { .. } => Exit::Config,
            Self::Io(_)
            | Self::Json(_)
            | Self::NotACommand { .. }
            | Self::BadProperty { .. }
            | Self::BadEntry { .. }
            | Self::Unterminated { .. }
            | Self::BadPath => Exit::Other,
        }
    }
}

/// The runner's protocol over a log and its file commands.
#[derive(Debug)]
pub struct Protocol<L, F> {
    /// Stdout, where workflow commands go.
    log: L,
    /// `GITHUB_OUTPUT`.
    outputs: F,
    /// `GITHUB_STEP_SUMMARY`.
    summary: F,
    /// `GITHUB_PATH`.
    path: F,
}

/// The writers a protocol held, taken back.
#[derive(Debug)]
pub struct Parts<L, F> {
    /// The log.
    pub log: L,
    /// The outputs file.
    pub outputs: F,
    /// The step summary file.
    pub summary: F,
    /// The path file.
    pub path: F,
}

/// A log group, closed when it drops; the protocol is usable through it meanwhile.
#[derive(Debug)]
pub struct Group<'a, L: Write, F: Write> {
    /// The protocol the group was opened on.
    protocol: &'a mut Protocol<L, F>,
}

/// A group just opened, or why it couldn't be.
pub type Opened<'a, L, F> = Result<Group<'a, L, F>, ProtocolError>;

/// The protocol on stdout and the runner's real files.
pub type Live = Protocol<io::Stdout, File>;

/// A character that command text escapes, and its escape.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Code {
    /// `%` as `%25`.
    Percent,
    /// A carriage return as `%0D`.
    Cr,
    /// A line feed as `%0A`.
    Lf,
    /// `:` as `%3A`, in properties.
    Colon,
    /// `,` as `%2C`, in properties.
    Comma,
}

/// Where command text appears, which decides what it escapes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Escape {
    /// After the closing `::`.
    Data,
    /// A property's value.
    Property,
}

/// Text escaped for a command.
struct Escaped<'a> {
    /// The text.
    text: &'a str,
    /// Where it goes.
    place: Escape,
}

/// A property of an annotation, as the runner names it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Property {
    /// `title`.
    Title,
    /// `file`.
    File,
    /// `line`.
    Line,
    /// `col`.
    Col,
    /// `endLine`.
    EndLine,
}

/// The name after the leading `::`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum CommandName {
    /// An annotation of this level.
    Annotation(Level),
    /// `group`.
    Group,
    /// `endgroup`.
    EndGroup,
    /// `add-mask`.
    AddMask,
}

/// A number from the system's random state, to build a delimiter from.
#[derive(Debug, Clone, Copy, PartialEq, Eq, TypeGenerator)]
struct Seed(u64);

/// The line that ends a heredoc, which the value never holds.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Delimiter(String);

/// Reads a file command's file entry by entry, the way the runner does.
struct EntryReader<'a> {
    /// The lines with their numbers from 1.
    lines: std::iter::Enumerate<std::str::Split<'a, char>>,
}

impl ActionOutput {
    /// Every output, in `action.yml` order.
    pub const ALL: [Self; 8] = [
        Self::Matrices,
        Self::Counts,
        Self::Empty,
        Self::Tasks,
        Self::Seconds,
        Self::Left,
        Self::Failed,
        Self::Bin,
    ];

    /// The name `action.yml` declares and `steps.<id>.outputs` reads.
    #[must_use]
    pub const fn name(self) -> OutputName {
        OutputName(match self {
            Self::Matrices => "matrices",
            Self::Counts => "counts",
            Self::Empty => "empty",
            Self::Tasks => "tasks",
            Self::Seconds => "seconds",
            Self::Left => "left",
            Self::Failed => "failed",
            Self::Bin => "bin",
        })
    }

    /// The description `action.yml` gives, led by the commands that set it.
    #[must_use]
    pub const fn description(self) -> OutputDescription {
        OutputDescription(match self {
            Self::Matrices => {
                "plan: one matrix per job group, as a JSON object"
            }
            Self::Counts => "plan: shards per job group, as a JSON object",
            Self::Empty => "plan: true when nothing needs to run",
            Self::Tasks => "plan: planned task count",
            Self::Seconds => "plan: planned seconds",
            Self::Left => {
                "plan: with defer-to, the matrices to run if the other run fails"
            }
            Self::Failed => {
                "run and gate: ids of the tasks that failed, space-separated"
            }
            Self::Bin => "install: path of the turboshard binary",
        })
    }
}

impl Display for OutputName {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.0)
    }
}

impl AsRef<str> for OutputName {
    fn as_ref(&self) -> &str {
        self.0
    }
}

impl Display for OutputDescription {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.0)
    }
}

impl AsRef<str> for OutputDescription {
    fn as_ref(&self) -> &str {
        self.0
    }
}

impl Display for Line {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.fmt(f)
    }
}

impl Display for Column {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.fmt(f)
    }
}

impl Display for RunnerFile {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Output => "GITHUB_OUTPUT",
            Self::Summary => "GITHUB_STEP_SUMMARY",
            Self::Path => "GITHUB_PATH",
        })
    }
}

impl Display for Level {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Notice => "notice",
            Self::Warning => "warning",
            Self::Error => "error",
        })
    }
}

impl Code {
    /// The escape for a character, if it needs one in this place.
    fn of(character: char, place: Escape) -> Option<Self> {
        match (character, place) {
            ('%', _) => Some(Self::Percent),
            ('\r', _) => Some(Self::Cr),
            ('\n', _) => Some(Self::Lf),
            (':', Escape::Property) => Some(Self::Colon),
            (',', Escape::Property) => Some(Self::Comma),
            _ => None,
        }
    }

    /// The character an escape stands for.
    const fn character(self) -> char {
        match self {
            Self::Percent => '%',
            Self::Cr => '\r',
            Self::Lf => '\n',
            Self::Colon => ':',
            Self::Comma => ',',
        }
    }

    /// The escape as written.
    const fn text(self) -> &'static str {
        match self {
            Self::Percent => "%25",
            Self::Cr => "%0D",
            Self::Lf => "%0A",
            Self::Colon => "%3A",
            Self::Comma => "%2C",
        }
    }
}

impl FromStr for Code {
    type Err = ();

    fn from_str(digits: &str) -> Result<Self, ()> {
        match digits {
            "25" => Ok(Self::Percent),
            "0D" => Ok(Self::Cr),
            "0A" => Ok(Self::Lf),
            "3A" => Ok(Self::Colon),
            "2C" => Ok(Self::Comma),
            _ => Err(()),
        }
    }
}

impl<'a> Escaped<'a> {
    /// Text after the closing `::`.
    const fn data(text: &'a str) -> Self {
        Self {
            text,
            place: Escape::Data,
        }
    }

    /// A property's value.
    const fn property(text: &'a str) -> Self {
        Self {
            text,
            place: Escape::Property,
        }
    }

    /// The text with every escape decoded, in one pass so `%250A` stays `%0A`.
    fn unescape(text: &str) -> String {
        let mut decoded = String::with_capacity(text.len());
        let mut rest = text;
        while let Some((before, after)) = rest.split_once('%') {
            decoded.push_str(before);
            let code = after
                .get(..2)
                .and_then(|digits| digits.parse::<Code>().ok());
            decoded.push(code.map_or('%', Code::character));
            rest = after.get(code.map_or(0, |_| 2)..).unwrap_or_default();
        }
        decoded.push_str(rest);
        decoded
    }
}

impl Display for Escaped<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.text.chars().try_for_each(|character| {
            match Code::of(character, self.place) {
                Some(code) => f.write_str(code.text()),
                None => f.write_char(character),
            }
        })
    }
}

impl FromStr for Property {
    type Err = ();

    fn from_str(name: &str) -> Result<Self, ()> {
        match name {
            "title" => Ok(Self::Title),
            "file" => Ok(Self::File),
            "line" => Ok(Self::Line),
            "col" => Ok(Self::Col),
            "endLine" => Ok(Self::EndLine),
            _ => Err(()),
        }
    }
}

impl FromStr for CommandName {
    type Err = ();

    fn from_str(name: &str) -> Result<Self, ()> {
        match name {
            "notice" => Ok(Self::Annotation(Level::Notice)),
            "warning" => Ok(Self::Annotation(Level::Warning)),
            "error" => Ok(Self::Annotation(Level::Error)),
            "group" => Ok(Self::Group),
            "endgroup" => Ok(Self::EndGroup),
            "add-mask" => Ok(Self::AddMask),
            _ => Err(()),
        }
    }
}

impl Annotation {
    /// An annotation with a message and nothing else.
    #[must_use]
    pub const fn new(message: Message) -> Self {
        Self {
            title: None,
            message,
            file: None,
            line: None,
            col: None,
            end_line: None,
        }
    }

    /// The same annotation under a heading.
    #[must_use]
    pub fn titled(mut self, title: Title) -> Self {
        self.title = Some(title);
        self
    }

    /// Sets the property read from `name=value`, unescaping the value.
    fn with_property(mut self, pair: &str) -> Result<Self, ProtocolError> {
        let bad = || ProtocolError::BadProperty {
            property: Message::from(pair),
        };
        let (name, value) = pair.split_once('=').ok_or_else(bad)?;
        let value = Escaped::unescape(value);
        let number = |text: &str| text.parse::<u32>().map_err(|_| bad());
        match name.parse::<Property>().map_err(|()| bad())? {
            Property::Title => self.title = Some(Title::from(value)),
            Property::File => self.file = Some(SourcePath::from(value)),
            Property::Line => self.line = Some(Line(number(&value)?)),
            Property::Col => self.col = Some(Column(number(&value)?)),
            Property::EndLine => self.end_line = Some(Line(number(&value)?)),
        }
        Ok(self)
    }

    /// The properties as ` title=..,file=..`, or nothing when there are none.
    fn properties(&self) -> String {
        let pairs = [
            ("title", self.title.as_ref().map(ToString::to_string)),
            ("file", self.file.as_ref().map(ToString::to_string)),
            ("line", self.line.map(|line| line.to_string())),
            ("col", self.col.map(|col| col.to_string())),
            ("endLine", self.end_line.map(|line| line.to_string())),
        ];
        let present = pairs
            .iter()
            .filter_map(|(key, value)| Some((key, value.as_ref()?)));
        let written: Vec<String> = present
            .map(|(key, value)| format!("{key}={}", Escaped::property(value)))
            .collect();
        if written.is_empty() {
            String::new()
        } else {
            format!(" {}", written.join(","))
        }
    }
}

impl WorkflowCommand {
    /// The command as a borrowed view.
    fn shown(&self) -> Shown<'_> {
        match self {
            Self::Annotation(level, annotation) => {
                Shown::Annotation(*level, annotation)
            }
            Self::Group(title) => Shown::Group(title),
            Self::EndGroup => Shown::EndGroup,
            Self::AddMask(value) => Shown::AddMask(value.as_ref()),
        }
    }
}

impl Display for Shown<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Annotation(level, annotation) => {
                let message = Escaped::data(annotation.message.as_ref());
                write!(f, "::{level}{}::{message}", annotation.properties())
            }
            Self::Group(title) => {
                write!(f, "::group::{}", Escaped::data(title.as_ref()))
            }
            Self::EndGroup => f.write_str("::endgroup::"),
            Self::AddMask(value) => {
                write!(f, "::add-mask::{}", Escaped::data(value))
            }
        }
    }
}

impl Display for WorkflowCommand {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.shown().fmt(f)
    }
}

impl FromStr for WorkflowCommand {
    type Err = ProtocolError;

    fn from_str(line: &str) -> Result<Self, ProtocolError> {
        let not_a_command = || ProtocolError::NotACommand {
            line: Message::from(line),
        };
        let rest = line.strip_prefix("::").ok_or_else(not_a_command)?;
        let (head, data) = rest.split_once("::").ok_or_else(not_a_command)?;
        let (name, properties) = head.split_once(' ').unwrap_or((head, ""));
        let data = Escaped::unescape(data);
        match name.parse::<CommandName>().map_err(|()| not_a_command())? {
            CommandName::Annotation(level) => {
                let start = Annotation::new(Message::from(data));
                let read = |annotation: Annotation, pair| {
                    annotation.with_property(pair)
                };
                let mut properties =
                    properties.split(',').filter(|pair| !pair.is_empty());
                properties
                    .try_fold(start, read)
                    .map(|annotation| Self::Annotation(level, annotation))
            }
            CommandName::Group => Ok(Self::Group(Title::from(data))),
            CommandName::EndGroup => Ok(Self::EndGroup),
            CommandName::AddMask => Ok(Self::AddMask(Message::from(data))),
        }
    }
}

impl Seed {
    /// A fresh number from std's random state, different each call.
    fn random() -> Self {
        Self(RandomState::new().build_hasher().finish())
    }
}

impl Delimiter {
    /// The delimiter for `first`, grown with fresh digits until the value can't hold it.
    fn avoiding(value: &str, first: Seed) -> Self {
        let mut delimiter = format!("turboshard_{:016x}", first.0);
        while value.contains(delimiter.as_str()) {
            write!(delimiter, "{:x}", Seed::random().0).ok();
        }
        Self(delimiter)
    }
}

impl Display for Delimiter {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl Entry {
    /// The entry as a heredoc whose delimiter starts from `first`.
    fn render(&self, first: Seed) -> String {
        Self::heredoc(self.name.as_ref(), self.value.as_ref(), first)
    }

    /// A name and value as a heredoc, without copying them into an entry.
    fn heredoc(name: &str, value: &str, first: Seed) -> String {
        let delimiter = Delimiter::avoiding(value, first);
        format!("{name}<<{delimiter}\n{value}\n{delimiter}\n")
    }
}

impl Display for Entry {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.render(Seed::random()))
    }
}

impl<'a> EntryReader<'a> {
    /// A reader over a file's text, whose last line break ends the last line.
    fn new(text: &'a str) -> Self {
        Self {
            lines: text.split('\n').enumerate(),
        }
    }

    /// The line number, from 1, as a `Line`.
    fn number(index: usize) -> Line {
        Line(u32::try_from(index).unwrap_or(u32::MAX).saturating_add(1))
    }

    /// The entry of a `name=value` line.
    fn pair(index: usize, line: &str) -> Result<Entry, ProtocolError> {
        let bad = || ProtocolError::BadEntry {
            line: Self::number(index),
            text: Message::from(line),
        };
        let (name, value) = line.split_once('=').ok_or_else(bad)?;
        Ok(Entry {
            name: EntryName::from(name),
            value: EntryValue::from(value),
        })
    }

    /// The entry of a `name<<DELIMITER` line and the lines up to the delimiter.
    fn heredoc(
        &mut self,
        index: usize,
        line: &str,
    ) -> Result<Entry, ProtocolError> {
        let bad = || ProtocolError::BadEntry {
            line: Self::number(index),
            text: Message::from(line),
        };
        let (name, delimiter) = line.split_once("<<").ok_or_else(bad)?;
        if name.is_empty() || delimiter.is_empty() {
            return Err(bad());
        }
        let mut body = Vec::new();
        for (_, next) in self.lines.by_ref() {
            if next == delimiter {
                let value = EntryValue::from(body.join("\n"));
                return Ok(Entry {
                    name: EntryName::from(name),
                    value,
                });
            }
            body.push(next);
        }
        Err(ProtocolError::Unterminated {
            name: EntryName::from(name),
        })
    }
}

impl Iterator for EntryReader<'_> {
    type Item = Result<Entry, ProtocolError>;

    fn next(&mut self) -> Option<Self::Item> {
        let (index, line) =
            self.lines.by_ref().find(|(_, line)| !line.is_empty())?;
        let heredoc_first = match (line.find('='), line.find("<<")) {
            (_, None) => false,
            (None, Some(_)) => true,
            (Some(equals), Some(heredoc)) => heredoc < equals,
        };
        Some(if heredoc_first {
            self.heredoc(index, line)
        } else {
            Self::pair(index, line)
        })
    }
}

impl FromStr for EntryFile {
    type Err = ProtocolError;

    /// Reads `name=value` lines and `name<<DELIMITER` heredocs, as the runner does.
    ///
    /// # Examples
    ///
    /// ```
    /// use turboshard::actions::protocol::{EntryFile, Keys};
    ///
    /// let file: EntryFile = "a=1\nb<<EOF\ntwo\nlines\nEOF\n".parse().unwrap();
    /// let latest = file.latest(Keys::Exact);
    /// let value = |name: &str| latest.get(name).map(ToString::to_string);
    /// assert_eq!(value("a").as_deref(), Some("1"));
    /// assert_eq!(value("b").as_deref(), Some("two\nlines"));
    /// ```
    fn from_str(text: &str) -> Result<Self, ProtocolError> {
        EntryReader::new(text).collect::<Result<_, _>>().map(Self)
    }
}

impl EntryFile {
    /// Every entry, in the order written.
    #[must_use]
    pub fn entries(&self) -> &[Entry] {
        &self.0
    }

    /// Each name's value, the last write winning; the first spelling of a name stays its key.
    #[must_use]
    pub fn latest(&self, keys: Keys) -> BTreeMap<EntryName, EntryValue> {
        let mut spellings: BTreeMap<EntryName, EntryName> = BTreeMap::new();
        let mut latest = BTreeMap::new();
        for entry in &self.0 {
            let first = spellings
                .entry(keys.fold(&entry.name))
                .or_insert_with(|| entry.name.clone());
            latest.insert(first.clone(), entry.value.clone());
        }
        latest
    }
}

impl Keys {
    /// The name as the runner's dictionary compares it.
    fn fold(self, name: &EntryName) -> EntryName {
        match self {
            Self::Exact => name.clone(),
            Self::IgnoreCase => EntryName::from(
                name.as_ref().chars().map(Self::upper).collect::<String>(),
            ),
        }
    }

    /// A character upper-cased one-for-one, as .NET's ordinal ignore-case does.
    fn upper(character: char) -> char {
        let mut upper = character.to_uppercase();
        match (upper.next(), upper.next()) {
            (Some(single), None) => single,
            _ => character,
        }
    }
}

impl From<&str> for PathFile {
    /// Reads directories as .NET's `ReadAllLines` splits them, a repeated one moving to the end.
    fn from(text: &str) -> Self {
        let text = text.strip_prefix('\u{feff}').unwrap_or(text);
        let mut directories: Vec<PathBuf> = Vec::new();
        for line in text.split(['\r', '\n']).filter(|line| !line.is_empty()) {
            directories.retain(|known| known.as_os_str() != line);
            directories.push(PathBuf::from(line));
        }
        Self(directories)
    }
}

impl PathFile {
    /// Every directory, in the order written.
    #[must_use]
    pub fn directories(&self) -> &[PathBuf] {
        &self.0
    }
}

impl<L: Write, F: Write> Protocol<L, F> {
    /// A protocol over a log and the three files, whatever they are.
    pub const fn new(log: L, outputs: F, summary: F, path: F) -> Self {
        Self {
            log,
            outputs,
            summary,
            path,
        }
    }

    /// The writers, to read back what was written.
    pub fn into_parts(self) -> Parts<L, F> {
        Parts {
            log: self.log,
            outputs: self.outputs,
            summary: self.summary,
            path: self.path,
        }
    }

    /// Writes one workflow command as a line of the log.
    pub fn emit(
        &mut self,
        command: &WorkflowCommand,
    ) -> Result<(), ProtocolError> {
        self.show(&command.shown())
    }

    /// Writes a borrowed command as a line of the log.
    fn show(&mut self, command: &Shown<'_>) -> Result<(), ProtocolError> {
        Ok(writeln!(self.log, "{command}")?)
    }

    /// Sets an output, in heredoc form so no value can end its entry early.
    ///
    /// # Examples
    ///
    /// ```
    /// use turboshard::actions::protocol::{ActionOutput, EntryFile, OutputValue, Protocol};
    ///
    /// let mut protocol = Protocol::new(vec![], vec![], vec![], vec![]);
    /// let value = OutputValue::from("one\ntwo");
    /// protocol.set_output(ActionOutput::Tasks, &value).unwrap();
    /// let written = String::from_utf8(protocol.into_parts().outputs).unwrap();
    /// let file: EntryFile = written.parse().unwrap();
    /// assert_eq!(file.entries().len(), 1);
    /// assert_eq!(file.entries()[0].value, value.as_ref().into());
    /// ```
    pub fn set_output(
        &mut self,
        output: ActionOutput,
        value: &OutputValue,
    ) -> Result<(), ProtocolError> {
        let entry =
            Entry::heredoc(output.name().0, value.as_ref(), Seed::random());
        Ok(self.outputs.write_all(entry.as_bytes())?)
    }

    /// Sets an output to a value's single-line JSON, which `fromJSON` reads back.
    pub fn set_json<T: Serialize>(
        &mut self,
        output: ActionOutput,
        value: &T,
    ) -> Result<(), ProtocolError> {
        self.set_output(
            output,
            &OutputValue::from(serde_json::to_string(value)?),
        )
    }

    /// Appends Markdown to the step summary, ending it with a line break.
    pub fn append_summary(
        &mut self,
        markdown: &Markdown,
    ) -> Result<(), ProtocolError> {
        let text = markdown.as_ref();
        let ending = if text.ends_with('\n') { "" } else { "\n" };
        Ok(self
            .summary
            .write_all(format!("{text}{ending}").as_bytes())?)
    }

    /// Puts a directory on the `PATH` of the steps that follow.
    pub fn add_path(&mut self, directory: &Path) -> Result<(), ProtocolError> {
        let text = directory
            .to_str()
            .filter(|text| !text.is_empty() && !text.contains(['\n', '\r']));
        let text = text.ok_or(ProtocolError::BadPath)?;
        Ok(writeln!(self.path, "{text}")?)
    }

    /// Shows an annotation of the given level.
    pub fn annotate(
        &mut self,
        level: Level,
        annotation: &Annotation,
    ) -> Result<(), ProtocolError> {
        self.show(&Shown::Annotation(level, annotation))
    }

    /// Hides each line of a secret in the log from here on.
    pub fn mask(&mut self, secret: &Secret) -> Result<(), ProtocolError> {
        let mut lines = secret.as_ref().lines().filter(|line| !line.is_empty());
        lines.try_for_each(|line| self.show(&Shown::AddMask(line)))
    }

    /// Opens a log group, which ends when the returned guard drops.
    pub fn group(&mut self, title: &Title) -> Opened<'_, L, F> {
        self.show(&Shown::Group(title))?;
        Ok(Group { protocol: self })
    }
}

impl Protocol<io::Stdout, File> {
    /// The protocol on stdout and the files the runner named.
    pub fn live(files: &RunnerFiles) -> Result<Self, ProtocolError> {
        let open = |file: RunnerFile,
                    path: Option<&PathBuf>|
         -> Result<File, ProtocolError> {
            let path = path.ok_or(ProtocolError::NoFile { file })?;
            Ok(OpenOptions::new().append(true).create(true).open(path)?)
        };
        let outputs = open(RunnerFile::Output, files.output.as_ref())?;
        let summary = open(RunnerFile::Summary, files.summary.as_ref())?;
        let path = open(RunnerFile::Path, files.path.as_ref())?;
        Ok(Self::new(io::stdout(), outputs, summary, path))
    }
}

impl<L: Write, F: Write> Deref for Group<'_, L, F> {
    type Target = Protocol<L, F>;

    fn deref(&self) -> &Self::Target {
        self.protocol
    }
}

impl<L: Write, F: Write> DerefMut for Group<'_, L, F> {
    fn deref_mut(&mut self) -> &mut Self::Target {
        self.protocol
    }
}

impl<L: Write, F: Write> Drop for Group<'_, L, F> {
    fn drop(&mut self) {
        self.protocol.show(&Shown::EndGroup).ok();
    }
}

#[cfg(test)]
mod tests;
