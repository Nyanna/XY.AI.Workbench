use crate::b::batch_info::BatchInfo;
use crate::c::capability_set::CapabilitySet;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_planner_builder_subengine::tests::chain_builder::ChainBuilder;
use crate::g::chain_input::ChainInput;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_planner_builder_subengine::tests::mock_engine::MockEngine;
use crate::h::op_meta::OpMeta;
use crate::a::operation_kind::OperationKind;
use crate::c::plan_error::PlanError;
use crate::b::planned_op::PlannedOp;
use crate::h::planned_operation::PlannedOperation;
use crate::k::planner::Planner;
use crate::a::queue_kind::QueueKind;
use crate::a::resource_kind::ResourceKind;
use crate::b::scorer_choice::ScorerChoice;
use crate::f::step_output::StepOutput;
use crate::i::step_payload::StepPayload;
use crate::f::task::Task;
use crate::g::task_planner::TaskPlanner;
use crate::g::task_spec::TaskSpec;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_planner_builder_subengine::tests::chain_metas::chain_metas;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_planner_builder_subengine::tests::new_log_planner::new_logPlanner;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_planner_builder_subengine::tests::new_task_planner::new_taskPlanner;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_planner_builder_subengine::tests::one::one;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_planner_builder_subengine::tests::queues_fn::queues;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_planner_builder_subengine::tests::similarity_spec_planner::similarity_specPlanner;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_planner_builder_subengine::tests::started_planner::startedPlanner;
use std::iter::Iterator;
use std::option::Option::None;
use std::string::ToString;
use std::sync::Arc;
use std::vec::Vec;

#[test]
fn cross_encoder_chain_is_planned_when_capable() {
    let log = new_logPlanner();
    let values = ChainBuilder::new(None);
    let cpu = Arc::new(
        MockEngine::new("cpu", QueueKind::Cpu, &[ResourceKind::Tokenizer], &log)
            .with_caps(
                QueueKind::Cpu,
                CapabilitySet::new().with("cross_encoder", "minilm"),
            ),
    );
    let gpu = Arc::new(
        MockEngine::new("gpu", QueueKind::Gpu, &[ResourceKind::CrossEncoder], &log),
    );
    let planner = startedPlanner(&[cpu, gpu], &values);
    let spec = similarity_specPlanner(ScorerChoice::CrossEncoder("minilm".to_string()), 3);
    let op = one(planner.expand(&new_taskPlanner(spec)));
    use QueueKind::*;
    assert_eq!(queues(& op), [Cpu, Gpu, Gpu]);
    let kinds: Vec<_> = chain_metas(&op).iter().map(|m| m.kind()).collect();
    assert_eq!(
        kinds, [OperationKind::Tokenization, OperationKind::Inference,
        OperationKind::Similarity]
    );
}
