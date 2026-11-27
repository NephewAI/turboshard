//! A `MakeWriter` of defused writers.

use tracing_subscriber::fmt::MakeWriter;

use super::Defused;

/// A `MakeWriter` whose writers are defused.
#[derive(Debug, Clone, Copy)]
pub struct Defusing<M>(pub M);

impl<'a, M: MakeWriter<'a>> MakeWriter<'a> for Defusing<M> {
    type Writer = Defused<M::Writer>;

    fn make_writer(&'a self) -> Self::Writer {
        Defused::new(self.0.make_writer())
    }
}
