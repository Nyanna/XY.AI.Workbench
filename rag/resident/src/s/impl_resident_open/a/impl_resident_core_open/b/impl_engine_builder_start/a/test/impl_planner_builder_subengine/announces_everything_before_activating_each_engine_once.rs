use crate::b::batch_info::BatchInfo;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_planner_builder_subengine::tests::chain_builder::ChainBuilder;
use crate::g::chain_input::ChainInput;
use crate::b::idle_notification::IdleNotification;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_planner_builder_subengine::tests::mock_engine::MockEngine;
use crate::h::op_meta::OpMeta;
use crate::c::plan_error::PlanError;
use crate::b::planned_op::PlannedOp;
use crate::h::planned_operation::PlannedOperation;
use crate::k::planner::Planner;
use crate::f::step_output::StepOutput;
use crate::i::step_payload::StepPayload;
use crate::f::task::Task;
use crate::g::task_planner::TaskPlanner;
use crate::g::task_spec::TaskSpec;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_planner_builder_subengine::tests::embedding_spec_planner::embedding_specPlanner;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_planner_builder_subengine::tests::entries_planner::entriesPlanner;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_planner_builder_subengine::tests::gpu_idle::gpu_idle;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_planner_builder_subengine::tests::new_log_planner::new_logPlanner;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_planner_builder_subengine::tests::new_task_planner::new_taskPlanner;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_planner_builder_subengine::tests::one::one;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_planner_builder_subengine::tests::started_planner::startedPlanner;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_planner_builder_subengine::tests::trio_planner::trioPlanner;
use std::iter::Iterator;
use std::option::Option::None;
use std::option::Option::Some;
use std::vec::Vec;

#[test]
fn announces_everything_before_activating_each_engine_once() {
    let log = new_logPlanner();
    let values = ChainBuilder::new(None);
    let engines = trioPlanner(&log);
    let planner = startedPlanner(&engines, &values);
    planner.set_idle(gpu_idle());
    log.lock().unwrap().clear();
    one(planner.expand(&new_taskPlanner(embedding_specPlanner("m", Some("idx")))));
    let log = entriesPlanner(&log);
    let last_announce = log.iter().rposition(|e| e.contains("announce")).unwrap();
    let first_activate = log.iter().position(|e| e.contains("activate")).unwrap();
    assert!(last_announce < first_activate);
    assert_eq!(
        log.iter().filter(| e | e.contains("announce")).cloned().collect::< Vec < _ >>
        (), ["cpu:announce:Tokenizer", "shared:announce:Encoder",
        "shared:announce:Encoder", "shared:announce:Encoder", "shared:announce:Index",]
    );
    assert_eq!(
        log.iter().filter(| e | e.contains("activate")).cloned().collect::< Vec < _ >>
        (), ["cpu:activate", "shared:activate"]
    );
}
