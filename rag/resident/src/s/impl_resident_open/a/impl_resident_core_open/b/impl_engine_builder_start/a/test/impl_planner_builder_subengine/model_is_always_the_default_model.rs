use crate::b::batch_info::BatchInfo;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_planner_builder_subengine::tests::chain_builder::ChainBuilder;
use crate::g::chain_input::ChainInput;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_planner_builder_subengine::tests::delegating_expander::DelegatingExpander;
use crate::d::impl_model_descriptor_e5_small_default::a::e5_small_model_id::E5_SMALL_MODEL_ID;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_planner_builder_subengine::tests::mock_engine::MockEngine;
use crate::a::model_id::ModelId;
use crate::h::op_meta::OpMeta;
use crate::c::plan_error::PlanError;
use crate::b::planned_op::PlannedOp;
use crate::h::planned_operation::PlannedOperation;
use crate::k::planner::Planner;
use crate::k::planner_builder::PlannerBuilder;
use crate::a::planner_config_error::PlannerConfigError;
use crate::e::resource_requirements::ResourceRequirements;
use crate::f::step_output::StepOutput;
use crate::i::step_payload::StepPayload;
use crate::f::task::Task;
use crate::a::task_kind_tag::TaskKindTag;
use crate::g::task_planner::TaskPlanner;
use crate::g::task_spec::TaskSpec;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_planner_builder_subengine::tests::builder::builder;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_planner_builder_subengine::tests::embedding_spec_planner::embedding_specPlanner;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_planner_builder_subengine::tests::new_log_planner::new_logPlanner;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_planner_builder_subengine::tests::new_task_planner::new_taskPlanner;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_planner_builder_subengine::tests::one::one;
use crate::m::impl_task_planner_for_planner::a::impl_planner_plan_task::a::requested_model::requested_model;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_planner_builder_subengine::tests::trio_planner::trioPlanner;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_planner_builder_subengine::tests::vector_spec::vector_spec;
use std::clone::Clone;
use std::iter::Iterator;
use std::option::Option::None;
use std::option::Option::Some;
use std::string::String;
use std::sync::Arc;
use std::sync::Mutex;
use std::vec::Vec;

#[test]
fn model_is_always_the_default_model() {
    let log = new_logPlanner();
    let values = ChainBuilder::new(None);
    let recorder = Arc::new(DelegatingExpander {
        seen_models: Mutex::new(Vec::new()),
    });
    let planner = builder(&trioPlanner(&log), &values)
        .expander(E5_SMALL_MODEL_ID, TaskKindTag::Embedding, recorder.clone())
        .expander(E5_SMALL_MODEL_ID, TaskKindTag::Similarity, recorder.clone())
        .build();
    planner.start().unwrap();
    let op = one(planner.expand(&new_taskPlanner(embedding_specPlanner("ghost", None))));
    assert_eq!(op.meta.resource().model().map(ModelId::as_str), Some(E5_SMALL_MODEL_ID));
    one(planner.expand(&new_taskPlanner(vector_spec())));
    let seen = recorder.seen_models.lock().unwrap().clone();
    assert_eq!(seen, [E5_SMALL_MODEL_ID, E5_SMALL_MODEL_ID]);
    let built: Vec<String> = values
        .seen
        .lock()
        .unwrap()
        .iter()
        .map(requested_model)
        .collect();
    assert_eq!(built, [E5_SMALL_MODEL_ID, E5_SMALL_MODEL_ID]);
}
