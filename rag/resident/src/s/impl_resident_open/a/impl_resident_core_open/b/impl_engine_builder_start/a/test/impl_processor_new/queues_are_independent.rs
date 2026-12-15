use crate::a::channel::Channel;
use crate::i::processor::Processor;
use crate::d::queue::Queue;
use crate::a::queue_kind::QueueKind;
use crate::a::resource_kind::ResourceKind;
use crate::f::task::Task;
use crate::a::task_params::TaskParams;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_processor_new::tests::test_planner_processor::TestPlannerProcessor;
use crate::c::ticket::Ticket;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_processor_new::tests::make::make;
use std::default::Default;
use std::option::Option::None;
use crate::a::channel::Channel::Available;
use crate::a::queue_kind::QueueKind::Cpu;
use crate::a::queue_kind::QueueKind::Gpu;

#[test]
fn queues_are_independent() {
    let p = make(vec![], false);
    let e = p.ops_queue(Cpu).epoch(Available);
    p.submit(1, TaskParams::default(), None);
    p.ops_queue(Gpu).push(1, 1);
    assert_eq!(p.ops_queue(QueueKind::Cpu).epoch(Channel::Available), e);
    assert!(std::ptr::eq(p.ops_queue(QueueKind::Gpu), p.ops_queue(QueueKind::Gpu)));
    assert!(! std::ptr::eq(p.ops_queue(QueueKind::Gpu), p.ops_queue(QueueKind::Shared)));
}
