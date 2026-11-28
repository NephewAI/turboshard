//! What the scheduler should hand the task, layer by layer.

use super::{Layer, Layers};

impl Layers {
    /// What `PATH` should be: the exported directory first, then the base.
    pub(in crate::turbo::order::tests) fn expected_path(
        self,
    ) -> Option<&'static str> {
        match (self.export, self.base) {
            (Layer::Absent, _) => None,
            (Layer::Present, Layer::Absent) => Some("/exported"),
            (Layer::Present, Layer::Present) => Some("/exported:/base"),
        }
    }

    /// What `A` should be: the overlay over an export over the shard's.
    pub(in crate::turbo::order::tests) fn expected(
        self,
    ) -> Option<&'static str> {
        let layers = [
            (self.overlay, "overlay"),
            (self.export, "export"),
            (self.shard, "shard"),
        ];
        let set = layers
            .into_iter()
            .find(|(layer, _)| *layer == Layer::Present);
        set.map(|(_, value)| value)
    }
}
