use crate::b::claim_error_task::ClaimErrorTask;
use crate::c::claim_queue::ClaimQueue;
use crate::i::processor::Processor;
use crate::d::queue::Queue;
use crate::a::queue_kind::QueueKind;
use crate::a::resource_kind::ResourceKind;
use crate::f::task::Task;
use crate::b::task_meta::TaskMeta;
use crate::a::task_params::TaskParams;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_processor_new::tests::test_planner_processor::TestPlannerProcessor;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_processor_new::tests::make::make;
use std::cmp::PartialEq;
use std::default::Default;
use std::option::Option::None;
use std::option::Option::Some;
use crate::a::resource_kind::ResourceKind::Encoder;
use crate::a::resource_kind::ResourceKind::Scorer;

#[test]
fn task_queue_can_be_filtered_by_first_kind() {
    let p = make(vec![], false);
    p.submit(1, TaskParams::default(), Some(Encoder));
    p.submit(2, TaskParams::default(), None);
    p.submit(3, TaskParams::default(), Some(Scorer));
    let mut claim = p
        .task_queue()
        .take_where(|m| m.first_kind == Some(Scorer))
        .unwrap();
    let payload = claim.take_payload().unwrap();
    assert_eq!(payload.claim().unwrap(), 3);
    assert_eq!(p.task_queue().len(), 2);
}
