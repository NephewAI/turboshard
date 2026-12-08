//! The wrapper that renders a miette diagnostic for the step log and turns its
//! labels into run annotations.

use miette::{
    Diagnostic, GraphicalReportHandler, GraphicalTheme, LabeledSpan, SourceSpan,
};
use turboshard_setups::protocol::{RunAnnotation, SourceColumn, SourceLine};

use crate::environment::{NoColor, ProcessEnvironment};
use crate::logging::ANNOTATION_TARGET;

/// A borrowed miette diagnostic that can be drawn with its source snippets and
/// annotated on the run page.
#[derive(Clone, Copy)]
pub(crate) struct DiagnosticReport<'a>(pub(crate) &'a dyn Diagnostic);

impl DiagnosticReport<'_> {
    /// Raises one annotation per label, then returns the drawn report as the
    /// error to print once.
    pub(crate) fn build_failure_report(
        error: &dyn Diagnostic,
        no_color: NoColor,
    ) -> eyre::Report {
        DiagnosticReport(error).raise_annotations();
        eyre::Report::msg(DiagnosticReport(error).render_report(no_color))
    }

    /// Draws the report with its source snippets, in color unless `NO_COLOR`
    /// asks for plain text.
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

    /// Builds one annotation for each label of the diagnostic and of its
    /// related diagnostics.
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

    /// Emits each annotation as an error event on the annotation target.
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

    /// Builds the annotation for one label, placing its message at the label's
    /// file, line and column.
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

impl ProcessEnvironment {
    /// Turns a diagnostic with source locations into the report that the run
    /// page and the step log show.
    pub(crate) fn draw_located(&self, error: &dyn Diagnostic) -> eyre::Report {
        DiagnosticReport::build_failure_report(error, self.no_color)
    }
}

#[cfg(test)]
mod diagnostic_report_tests;
