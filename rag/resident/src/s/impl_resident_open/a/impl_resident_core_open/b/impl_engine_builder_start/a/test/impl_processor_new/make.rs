#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_processor_new::tests::p_::P;
use crate::i::processor::Processor;
use crate::a::queue_kind::QueueKind;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_processor_new::tests::test_planner_processor::TestPlannerProcessor;
use std::sync::Arc;
use std::sync::atomic::AtomicUsize;
use std::vec::Vec;

pub(crate) fn make(kinds: Vec<QueueKind>, fail: bool) -> Arc<P> {
    Processor::new(TestPlannerProcessor {
        kinds,
        fail,
        calls: AtomicUsize::new(0),
    })
}
