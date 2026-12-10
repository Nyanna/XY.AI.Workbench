use crate::b::batch_info::BatchInfo;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_planner_builder_subengine::tests::chain_builder::ChainBuilder;
use crate::g::chain_input::ChainInput;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_planner_builder_subengine::tests::mock_engine::MockEngine;
use crate::a::model_id::ModelId;
use crate::h::op_meta::OpMeta;
use crate::h::planned_operation::PlannedOperation;
use crate::k::planner::Planner;
use crate::k::planner_builder::PlannerBuilder;
use crate::a::planner_config_error::PlannerConfigError;
use crate::a::resource_kind::ResourceKind;
use crate::m::impl_planner_resource_status::a::resource_status::ResourceStatus;
use crate::f::step_output::StepOutput;
use crate::i::step_payload::StepPayload;
use crate::g::task_spec::TaskSpec;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_planner_builder_subengine::tests::test_planner_planner::TestPlannerPlanner;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_planner_builder_subengine::tests::builder::builder;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_planner_builder_subengine::tests::count_fn::count;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_planner_builder_subengine::tests::new_log_planner::new_logPlanner;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_planner_builder_subengine::tests::trio_planner::trioPlanner;
use std::ops::Fn;
use std::option::Option::None;
use std::sync::atomic::Ordering;

#[test]
fn resource_status_reports_available_and_loaded() {
    let log = new_logPlanner();
    let engines = trioPlanner(&log);
    let values = ChainBuilder::new(None);
    let planner = builder(&engines, &values).build();
    let status = |p: &TestPlannerPlanner, kind| p.resource_status(kind, None);
    assert_eq!(
        status(& planner, ResourceKind::Tokenizer), ResourceStatus { available : false,
        loaded : false }
    );
    planner.start().unwrap();
    assert_eq!(
        status(& planner, ResourceKind::Tokenizer), ResourceStatus { available : true,
        loaded : false }
    );
    engines[0].loaded.store(true, Ordering::SeqCst);
    assert_eq!(
        status(& planner, ResourceKind::Tokenizer), ResourceStatus { available : true,
        loaded : true }
    );
    assert_eq!(
        status(& planner, ResourceKind::Normalizer), ResourceStatus { available : false,
        loaded : false }
    );
    assert_eq!(count(& log, "activate"), 0);
}
