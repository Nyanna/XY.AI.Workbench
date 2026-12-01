use crate::c::capability_set::CapabilitySet;
#[cfg(test)]
use crate::r::impl_engine_builder_start::a::impl_planner_builder_subengine::tests::mock_engine::MockEngine;
use crate::a::queue_kind::QueueKind;

impl MockEngine {
    pub(crate) fn with_caps(mut self, queue: QueueKind, caps: CapabilitySet) -> Self {
        self.caps = vec![(queue, caps)];
        self
    }
}
