use crate::a::channel::Channel;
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
use std::clone::Clone;
use std::default::Default;
use std::option::Option::Some;
use crate::a::channel::Channel::Available;
use crate::a::resource_kind::ResourceKind::Encoder;

#[test]
fn submit_pushes_into_task_queue() {
    let p = make(vec![], false);
    let a = p.task_queue().epoch(Available);
    let params = TaskParams {
        priority: 3,
        ..Default::default()
    };
    let t = p.submit(7, params.clone(), Some(Encoder));
    assert_eq!(t.params(), & params);
    assert_ne!(p.task_queue().epoch(Channel::Available), a);
    assert_eq!(p.task_queue().len(), 1);
    let claim = p.task_queue().take().unwrap();
    assert_eq!(claim.meta().params, params);
    assert_eq!(claim.meta().first_kind, Some(ResourceKind::Encoder));
}
