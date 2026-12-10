use crate::b::batch_info::BatchInfo;
use crate::c::capability_set::CapabilitySet;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_planner_builder_subengine::tests::chain_builder::ChainBuilder;
use crate::g::chain_input::ChainInput;
use crate::d::impl_model_descriptor_e5_small_default::a::e5_small_model_id::E5_SMALL_MODEL_ID;
use crate::a::execution_environment::ExecutionEnvironment;
use crate::b::expand_error_expander::ExpandErrorExpander;
use crate::b::idle_notification::IdleNotification;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_planner_builder_subengine::tests::mock_engine::MockEngine;
use crate::c::model_descriptor::ModelDescriptor;
use crate::d::model_descriptors::ModelDescriptors;
use crate::h::op_meta::OpMeta;
use crate::g::operation_descriptor::OperationDescriptor;
use crate::a::operation_kind::OperationKind;
use crate::f::operation_params::OperationParams;
use crate::c::plan_error::PlanError;
use crate::h::planned_operation::PlannedOperation;
use crate::k::planner::Planner;
use crate::k::planner_builder::PlannerBuilder;
use crate::a::planner_config_error::PlannerConfigError;
use crate::a::queue_kind::QueueKind;
use crate::a::resource_kind::ResourceKind;
use crate::e::resource_requirements::ResourceRequirements;
use crate::f::step_output::StepOutput;
use crate::i::step_payload::StepPayload;
use crate::a::task_id::TaskId;
use crate::g::task_spec::TaskSpec;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_planner_builder_subengine::tests::builder::builder;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_planner_builder_subengine::tests::count_fn::count;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_planner_builder_subengine::tests::descriptor_planner::descriptorPlanner;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_planner_builder_subengine::tests::embedding_spec_planner::embedding_specPlanner;
use crate::j::impl_expander_for_standard_expander::a::expand::expand::expand;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_planner_builder_subengine::tests::gpu_idle::gpu_idle;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_planner_builder_subengine::tests::new_log_planner::new_logPlanner;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_planner_builder_subengine::tests::started_planner::startedPlanner;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_planner_builder_subengine::tests::trio_planner::trioPlanner;
use crate::m::impl_task_planner_for_planner::a::impl_planner_plan_task::a::with_model::with_model::with_model;
use std::clone::Clone;
use std::ops::Index;
use std::option::Option::None;
use std::option::Option::Some;
use std::string::ToString;

#[test]
fn place_step_places_and_announces_without_activating() {
    let log = new_logPlanner();
    let values = ChainBuilder::new(None);
    let engines = trioPlanner(&log);
    let planner = builder(&engines, &values).build();
    let models = {
        let mut m = ModelDescriptors::new();
        m.insert(E5_SMALL_MODEL_ID.to_string(), descriptorPlanner());
        m
    };
    let chain = crate::j::impl_expander_for_standard_expander::a::expand::expand::expand(
            &with_model(embedding_specPlanner("m", Some("idx")), E5_SMALL_MODEL_ID),
            &models,
            &CapabilitySet::new(),
            Some(&gpu_idle()),
        )
        .unwrap();
    assert_eq!(
        planner.place_step(TaskId(1), 2, & chain[1], Some(& chain[2])).unwrap_err(),
        PlanError::NotStarted
    );
    planner.start().unwrap();
    let meta = planner.place_step(TaskId(1), 2, &chain[1], Some(&chain[2])).unwrap();
    assert_eq!(meta.queue, QueueKind::Shared);
    assert!(meta.materialize);
    assert_eq!((meta.task_id, meta.priority), (TaskId(1), 2));
    assert!(meta.batch.is_none());
    let last = planner.place_step(TaskId(1), 2, &chain[4], None).unwrap();
    assert_eq!(last.queue, QueueKind::Shared);
    assert!(last.materialize);
    let before_index = planner
        .place_step(TaskId(1), 2, &chain[3], Some(&chain[4]))
        .unwrap();
    assert!(before_index.materialize);
    assert_eq!(count(& log, "announce"), 3);
    assert_eq!(count(& log, "activate"), 0);
    let mut gpu_only = chain[1].clone();
    gpu_only.descriptor.params.requirements.environment = ExecutionEnvironment::GpuOnly;
    assert_eq!(
        planner.place_step(TaskId(1), 0, & gpu_only, None).unwrap().queue, QueueKind::Gpu
    );
    let narrow = startedPlanner(&[trioPlanner(&new_logPlanner())[0].clone()], &values);
    assert_eq!(
        narrow.place_step(TaskId(1), 0, & gpu_only, None).unwrap_err(),
        PlanError::MissingPlanningCapability { kind : OperationKind::Embedding, resource
        : ResourceKind::Encoder, }
    );
}
