use crate::c::claim_queue::ClaimQueue;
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
use std::ops::Index;
use std::option::Option::None;

#[test]
fn expand_routes_in_order() {
    let p = make(vec![QueueKind::Gpu, QueueKind::Cpu, QueueKind::Gpu], false);
    let t = p.submit(1, TaskParams::default(), None);
    let tickets = p.expand(&t).unwrap();
    assert_eq!(tickets.len(), 3);
    assert_eq!(tickets[1].0, QueueKind::Cpu);
    assert_eq!(p.ops_queue(QueueKind::Gpu).len(), 2);
    assert_eq!(p.ops_queue(QueueKind::Cpu).len(), 1);
    assert_eq!(p.ops_queue(QueueKind::Shared).len(), 0);
    let c = p.ops_queue(QueueKind::Gpu).take().unwrap();
    assert_eq!(* c.meta(), 0);
}
