use crate::b::batch_info::BatchInfo;
use crate::c::capability_set::CapabilitySet;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_planner_builder_subengine::tests::chain_builder::ChainBuilder;
use crate::g::chain_input::ChainInput;
use crate::d::impl_model_descriptor_e5_small_default::a::e5_small_model_id::E5_SMALL_MODEL_ID;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_planner_builder_subengine::tests::mock_engine::MockEngine;
use crate::h::op_meta::OpMeta;
use crate::a::operation_kind::OperationKind;
use crate::c::plan_error::PlanError;
use crate::b::planned_op::PlannedOp;
use crate::h::planned_operation::PlannedOperation;
use crate::k::planner::Planner;
use crate::k::planner_builder::PlannerBuilder;
use crate::a::planner_config_error::PlannerConfigError;
use crate::a::queue_kind::QueueKind;
use crate::a::queue_kind::QueueKind::Cpu;
use crate::a::queue_kind::QueueKind::Gpu;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_planner_builder_subengine::tests::require_expander::RequireExpander;
use crate::a::resource_kind::ResourceKind;
use crate::f::step_output::StepOutput;
use crate::i::step_payload::StepPayload;
use crate::f::task::Task;
use crate::a::task_kind_tag::TaskKindTag;
use crate::g::task_planner::TaskPlanner;
use crate::g::task_spec::TaskSpec;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_planner_builder_subengine::tests::builder::builder;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_planner_builder_subengine::tests::count_fn::count;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_planner_builder_subengine::tests::embedding_spec_planner::embedding_specPlanner;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_planner_builder_subengine::tests::new_log_planner::new_logPlanner;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_planner_builder_subengine::tests::new_task_planner::new_taskPlanner;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_planner_builder_subengine::tests::one::one;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_planner_builder_subengine::tests::plan_err::plan_err;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_planner_builder_subengine::tests::queues_fn::queues;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_planner_builder_subengine::tests::trio_planner::trioPlanner;
use std::clone::Clone;
use std::option::Option::None;
use std::sync::Arc;
use crate::a::resource_kind::ResourceKind::Encoder;
use crate::a::task_kind_tag::TaskKindTag::Embedding;

#[test]
fn queue_capabilities_must_satisfy_the_requirements() {
    let log = new_logPlanner();
    let [cpu, _, shared] = trioPlanner(&log);
    let gpu = Arc::new(
        MockEngine::new("gpu", Gpu, &[Encoder], &log)
            .with_caps(Gpu, CapabilitySet::new().with("operands", "fp16")),
    );
    let values = ChainBuilder::new(None);
    let planner = builder(&[cpu.clone(), gpu.clone(), shared.clone()], &values)
        .expander(E5_SMALL_MODEL_ID, Embedding, Arc::new(RequireExpander))
        .build();
    planner.start().unwrap();
    let op = one(planner.expand(&new_taskPlanner(embedding_specPlanner("m", None))));
    assert_eq!(queues(& op), [Cpu, Gpu, Gpu, Gpu]);
    let log = new_logPlanner();
    let engines = trioPlanner(&log);
    let planner = builder(&engines, &values)
        .expander(E5_SMALL_MODEL_ID, Embedding, Arc::new(RequireExpander))
        .build();
    planner.start().unwrap();
    assert_eq!(
        plan_err(planner.expand(& new_taskPlanner(embedding_specPlanner("m", None)))),
        PlanError::MissingPlanningCapability { kind : OperationKind::Embedding, resource
        : ResourceKind::Encoder, }
    );
    assert_eq!(count(& log, "announce"), 0);
    assert_eq!(count(& log, "activate"), 0);
}
