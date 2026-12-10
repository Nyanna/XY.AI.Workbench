use crate::c::claim_queue::ClaimQueue;
use crate::o::engine::Engine;
use crate::l::engine_step::EngineStep;
use crate::h::op_meta::OpMeta;
use crate::l::planner_handle::PlannerHandle;
use crate::i::processor::Processor;
use crate::d::queue::Queue;
use crate::a::resource_kind::ResourceKind;
use crate::f::step_output::StepOutput;
use crate::f::task::Task;
use crate::b::task_meta::TaskMeta;
use crate::g::task_spec::TaskSpec;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::impl_engine_builder_start::tests::test_engine::TestEngine;
use std::option::Option;
use std::vec::Vec;

pub(crate) fn pending_first_kinds(engine: &TestEngine) -> Vec<Option<ResourceKind>> {
    let mut seen = Vec::new();
    let none = engine
        .processor
        .task_queue()
        .take_where(|m| {
            seen.push(m.first_kind);
            false
        });
    assert!(none.is_none());
    seen
}
