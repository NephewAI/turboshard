//! The Checkstyle XML report format, which many linters can write, such as
//! `ESLint`, `ktlint`, `SwiftLint` and `Stylelint`.

use quick_xml::events::{BytesStart, Event};
use quick_xml::{Reader, XmlVersion};

use super::report::{ReportEntry, ReportError, ReportReader, ReportSeverity};

/// The Checkstyle format: a `checkstyle` root of `file` elements, each of
/// `error` elements.
pub(crate) struct CheckstyleReport;

/// The elements of a Checkstyle report that matter.
enum CheckstyleElement {
    /// The root element.
    Root,
    /// A file, which holds the errors found in it.
    File,
    /// One finding.
    Error,
}

impl TryFrom<&str> for CheckstyleElement {
    type Error = ();

    fn try_from(name: &str) -> Result<Self, ()> {
        match name {
            "checkstyle" => Ok(Self::Root),
            "file" => Ok(Self::File),
            "error" => Ok(Self::Error),
            _ => Err(()),
        }
    }
}

/// Reads the unescaped value of attribute `name` of `element`.
fn read_attribute(
    element: &BytesStart<'_>,
    name: &str,
) -> Result<Option<String>, ReportError> {
    let malformed = |error: &dyn std::fmt::Display| {
        ReportError::Malformed(error.to_string())
    };
    element
        .try_get_attribute(name)
        .map_err(|error| malformed(&error))?
        .map(|attribute| {
            attribute
                .normalized_value(XmlVersion::Implicit1_0)
                .map(std::borrow::Cow::into_owned)
                .map_err(|error| malformed(&error))
        })
        .transpose()
}

/// Reads a number attribute, which is 0 when absent or not a number.
fn read_number(
    element: &BytesStart<'_>,
    name: &str,
) -> Result<u32, ReportError> {
    let text = read_attribute(element, name)?;
    Ok(text.and_then(|text| text.parse().ok()).unwrap_or(0))
}

/// Reads one `error` element of the file `path`; a missing or unknown severity
/// counts as an error.
fn read_entry(
    element: &BytesStart<'_>,
    path: &str,
) -> Result<ReportEntry, ReportError> {
    let severity = read_attribute(element, "severity")?;
    Ok(ReportEntry {
        path: path.to_owned(),
        line: read_number(element, "line")?,
        column: read_number(element, "column")?,
        severity: severity
            .and_then(|text| ReportSeverity::try_from(text.as_str()).ok())
            .unwrap_or(ReportSeverity::Error),
        message: read_attribute(element, "message")?.unwrap_or_default(),
        rule: read_attribute(element, "source")?,
    })
}

/// What a read of a report has found so far.
#[derive(Default)]
struct CheckstyleReading {
    /// The entries read.
    entries: Vec<ReportEntry>,
    /// The name of the file whose errors are being read.
    file: String,
    /// Whether the root element was seen.
    rooted: bool,
}

impl CheckstyleReading {
    /// Takes in an element that opens or stands alone.
    fn take_element(
        &mut self,
        element: &BytesStart<'_>,
    ) -> Result<(), ReportError> {
        match CheckstyleElement::try_from(element.local_name().as_ref()) {
            Ok(CheckstyleElement::Root) => self.rooted = true,
            Ok(CheckstyleElement::File) => {
                self.file =
                    read_attribute(element, "name")?.unwrap_or_default();
            }
            Ok(CheckstyleElement::Error) => {
                self.entries.push(read_entry(element, &self.file)?);
            }
            Err(()) => {}
        }
        Ok(())
    }
}

impl ReportReader for CheckstyleReport {
    fn name_format(&self) -> &'static str {
        "checkstyle"
    }

    fn read_entries(
        &self,
        text: &str,
    ) -> Result<Vec<ReportEntry>, ReportError> {
        let mut reader = Reader::from_str(text);
        let mut reading = CheckstyleReading::default();
        loop {
            let event = reader
                .read_event()
                .map_err(|error| ReportError::Malformed(error.to_string()))?;
            match event {
                Event::Eof => break,
                Event::Start(element) | Event::Empty(element) => {
                    reading.take_element(&element)?;
                }
                _ => {}
            }
        }
        reading
            .rooted
            .then_some(reading.entries)
            .ok_or(ReportError::NotAReport)
    }
}
