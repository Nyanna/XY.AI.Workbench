use crate::c::capability_set::CapabilitySet;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_planner_builder_subengine::tests::mock_engine::MockEngine;
use crate::a::queue_kind::QueueKind;

impl MockEngine {
    pub(crate) fn with_caps(mut self, queue: QueueKind, caps: CapabilitySet) -> Self {
        self.caps = vec![(queue, caps)];
        self
    }
}
