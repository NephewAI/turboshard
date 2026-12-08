//! The environment values that the scheduler should hand the task, worked out
//! layer by layer.

use super::{LayerCases, LayerSpec};

impl LayerCases {
    /// Returns what `PATH` should be: the exported directory first, then the
    /// base.
    pub(in crate::scheduler::scheduler_tests) fn expected_path_value(
        self,
    ) -> Option<&'static str> {
        match (self.export, self.base) {
            (LayerSpec::Absent, _) => None,
            (LayerSpec::Present, LayerSpec::Absent) => Some("/exported"),
            (LayerSpec::Present, LayerSpec::Present) => Some("/exported:/base"),
        }
    }

    /// Returns what `A` should be, where the overlay beats an export and an
    /// export beats the shard's value.
    pub(in crate::scheduler::scheduler_tests) fn expected_a_value(
        self,
    ) -> Option<&'static str> {
        let layers = [
            (self.overlay, "overlay"),
            (self.export, "export"),
            (self.shard, "shard"),
        ];
        let set = layers
            .into_iter()
            .find(|(layer, _)| *layer == LayerSpec::Present);
        set.map(|(_, value)| value)
    }
}
