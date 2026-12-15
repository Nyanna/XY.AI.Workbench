use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_planner_builder_subengine::tests::mock_engine::MockEngine;
use std::sync::atomic::Ordering;
use std::sync::atomic::Ordering::SeqCst;

impl MockEngine {
    pub(crate) fn activations(&self) -> usize {
        self.activations.load(SeqCst)
    }
}
