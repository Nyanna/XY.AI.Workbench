use crate::b::batch_info::BatchInfo;
use crate::a::batch_key::BatchKey;
use crate::b::batch_meta::BatchMeta;
use crate::c::capability_set::CapabilitySet;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_planner_builder_subengine::tests::chain_builder::ChainBuilder;
use crate::g::chain_input::ChainInput;
use crate::d::impl_model_descriptor_e5_small_default::a::e5_small_model_id::E5_SMALL_MODEL_ID;
use crate::b::expand_error_expander::ExpandErrorExpander;
use crate::b::has_operation_kind::HasOperationKind;
use crate::f::has_resource_requirements::HasResourceRequirements;
use crate::b::idle_notification::IdleNotification;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_planner_builder_subengine::tests::mock_engine::MockEngine;
use crate::c::model_descriptor::ModelDescriptor;
use crate::d::model_descriptors::ModelDescriptors;
use crate::h::op_meta::OpMeta;
use crate::g::operation_descriptor::OperationDescriptor;
use crate::a::operation_kind::OperationKind;
use crate::c::plan_error::PlanError;
use crate::b::planned_op::PlannedOp;
use crate::h::planned_operation::PlannedOperation;
use crate::k::planner::Planner;
use crate::a::resource_kind::ResourceKind;
use crate::e::resource_requirements::ResourceRequirements;
use crate::f::step_output::StepOutput;
use crate::i::step_payload::StepPayload;
use crate::f::task::Task;
use crate::a::task_id::TaskId;
use crate::g::task_planner::TaskPlanner;
use crate::g::task_spec::TaskSpec;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_planner_builder_subengine::tests::chain_metas::chain_metas;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_planner_builder_subengine::tests::descriptor_planner::descriptorPlanner;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_planner_builder_subengine::tests::embedding_spec_planner::embedding_specPlanner;
use crate::j::impl_expander_for_standard_expander::a::expand::expand::expand;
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
use crate::m::impl_task_planner_for_planner::a::impl_planner_plan_task::a::with_model::with_model::with_model;
use std::clone::Clone;
use std::default::Default;
use std::iter::Iterator;
use std::ops::Index;
use std::option::Option::None;
use std::option::Option::Some;
use std::string::ToString;

#[test]
fn meta_carries_the_planned_values() {
    let log = new_logPlanner();
    let batch = BatchInfo {
        key: BatchKey("k".to_string()),
        seq_lengths: vec![4, 9],
    };
    let values = ChainBuilder::new(Some(batch.clone()));
    let planner = startedPlanner(&trioPlanner(&log), &values);
    let op = one(planner.expand(&new_taskPlanner(embedding_specPlanner("m", Some("idx")))));
    let models = {
        let mut m = ModelDescriptors::new();
        m.insert(E5_SMALL_MODEL_ID.to_string(), descriptorPlanner());
        m
    };
    let expected = crate::j::impl_expander_for_standard_expander::a::expand::expand::expand(
        &with_model(embedding_specPlanner("m", Some("idx")), E5_SMALL_MODEL_ID),
        &models,
        &CapabilitySet::new(),
        Some(&IdleNotification::default()),
        )
        .unwrap();
    let metas = chain_metas(&op);
    assert_eq!(metas.len(), expected.len());
    for (meta, planned) in metas.iter().zip(&expected) {
        assert_eq!(meta.task_id, TaskId(7));
        assert_eq!(meta.priority, 3);
        assert_eq!(meta.kind(), planned.kind());
        assert_eq!(& meta.descriptor, planned.descriptor());
        assert_eq!(meta.resource(), planned.resource());
        assert_eq!(meta.required(), planned.resource().capabilities());
    }
    assert_eq!(op.meta.batch, Some(batch.clone()));
    assert!(metas[1..].iter().all(| m | m.batch.is_none()));
    assert_eq!(op.meta.batch_key(), Some(BatchKey("k".to_string())));
    assert_eq!(op.meta.seq_lengths(), [4, 9]);
    assert_eq!(metas[1].batch_key(), None);
    assert!(metas[1].seq_lengths().is_empty());
    assert_eq!(op.meta.operation_kind(), OperationKind::Tokenization);
    assert_eq!(op.meta.resource_requirements().kind(), ResourceKind::Tokenizer);
}
