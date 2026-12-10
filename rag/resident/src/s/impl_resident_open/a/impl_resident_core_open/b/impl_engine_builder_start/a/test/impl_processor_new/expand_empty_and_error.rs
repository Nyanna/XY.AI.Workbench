use crate::a::expand_error_processor::ExpandErrorProcessor;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_processor_new::tests::p_err::PErr;
use crate::i::processor::Processor;
use crate::d::queue::Queue;
use crate::a::queue_kind::QueueKind;
use crate::a::resource_kind::ResourceKind;
use crate::f::task::Task;
use crate::a::task_params::TaskParams;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_processor_new::tests::test_planner_processor::TestPlannerProcessor;
use crate::c::ticket::Ticket;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_processor_new::tests::make::make;
use std::default::Default;
use std::option::Option::None;
use std::result::Result::Err;

#[test]
fn expand_empty_and_error() {
    let p = make(vec![], false);
    let t = p.submit(1, TaskParams::default(), None);
    assert!(p.expand(& t).unwrap().is_empty());
    let p = make(vec![QueueKind::Cpu], true);
    let t = p.submit(1, TaskParams::default(), None);
    assert!(matches!(p.expand(& t), Err(ExpandErrorProcessor::Planner(PErr))));
    assert_eq!(p.ops_queue(QueueKind::Cpu).len(), 0);
}
