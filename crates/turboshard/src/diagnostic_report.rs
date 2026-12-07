//! A miette diagnostic, drawn for the step log and annotated for the run page.

use miette::{
    Diagnostic, GraphicalReportHandler, GraphicalTheme, LabeledSpan, SourceSpan,
};
use turboshard_setups::protocol::{RunAnnotation, SourceColumn, SourceLine};

use turboshard_config::ConfigError;

use crate::commands::{LocatedCheckErrors, RefusedTagError};
use crate::environment::NoColor;
use crate::logging::ANNOTATION_TARGET;

/// A diagnostic, drawn for the step log and annotated for the run page.
#[derive(Clone, Copy)]
pub(crate) struct DiagnosticReport<'a>(pub(crate) &'a dyn Diagnostic);

impl DiagnosticReport<'_> {
    /// A failed command's report: a located failure has its annotations
    /// raised and is drawn once; any other is left as it is.
    pub(crate) fn build_failure_report(
        report: eyre::Report,
        no_color: NoColor,
    ) -> eyre::Report {
        let drawn = Self::find_located(&report).map(|found| {
            found.raise_annotations();
            found.render_report(no_color)
        });
        drawn.map_or(report, eyre::Report::msg)
    }

    /// The diagnostic with source spans that a report was made from.
    pub(crate) fn find_located(
        report: &eyre::Report,
    ) -> Option<DiagnosticReport<'_>> {
        let config = report.downcast_ref::<ConfigError>();
        let setups = report.downcast_ref::<LocatedCheckErrors>();
        let tag = report.downcast_ref::<RefusedTagError>();
        let found: Option<&dyn Diagnostic> = config
            .map(|error| error as &dyn Diagnostic)
            .or_else(|| setups.map(|error| error as &dyn Diagnostic))
            .or_else(|| tag.map(|error| error as &dyn Diagnostic));
        found.map(DiagnosticReport)
    }

    /// The report with its source snippets, in color unless `NO_COLOR` asks.
    pub(crate) fn render_report(self, no_color: NoColor) -> String {
        let theme = match no_color {
            NoColor::Unset => GraphicalTheme::unicode(),
            NoColor::Requested => GraphicalTheme::unicode_nocolor(),
        };
        let mut drawn = String::new();
        GraphicalReportHandler::new_themed(theme)
            .render_report(&mut drawn, self.0)
            .ok();
        drawn
    }

    /// One annotation for each label of the diagnostic and of its related ones.
    pub(crate) fn to_annotations(self) -> Vec<RunAnnotation> {
        let own = self
            .0
            .labels()
            .into_iter()
            .flatten()
            .filter_map(|label| self.annotate_label(&label));
        let related = self
            .0
            .related()
            .into_iter()
            .flatten()
            .flat_map(|each| Self(each).to_annotations());
        own.chain(related).collect()
    }

    /// Raises each annotation as an error event.
    fn raise_annotations(self) {
        self.to_annotations().iter().for_each(|each| {
            let file = each.file.as_deref();
            let line = each.line.map(|line| line.0);
            let col = each.col.map(|col| col.0);
            let said = &each.message;
            tracing::error!(
                target: ANNOTATION_TARGET,
                file,
                line,
                col,
                "{said}"
            );
        });
    }

    /// The annotation for one label: its message at the label's place.
    fn annotate_label(self, label: &LabeledSpan) -> Option<RunAnnotation> {
        let source = self.0.source_code()?;
        let contents = source.read_span(label.inner(), 0, 0).ok()?;
        let line_start = SourceSpan::new(
            label.offset().saturating_sub(contents.column()).into(),
            contents.column(),
        );
        let before = source.read_span(&line_start, 0, 0).ok()?;
        let chars_before =
            String::from_utf8_lossy(before.data()).chars().count();
        let help = self.0.help().map(|help| format!("\n{help}"));
        Some(RunAnnotation {
            file: contents.name().map(str::to_owned),
            line: Some(SourceLine::from(contents.line())),
            col: Some(SourceColumn::from(chars_before)),
            ..RunAnnotation::new(format!(
                "{}{}",
                self.0,
                help.unwrap_or_default()
            ))
        })
    }
}

#[cfg(test)]
mod tests;
