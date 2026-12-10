use crate::b::batch_info::BatchInfo;
use crate::c::capability_set::CapabilitySet;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_planner_builder_subengine::tests::chain_builder::ChainBuilder;
use crate::g::chain_input::ChainInput;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_planner_builder_subengine::tests::mock_engine::MockEngine;
use crate::a::name::Name;
use crate::h::op_meta::OpMeta;
use crate::h::planned_operation::PlannedOperation;
use crate::k::planner::Planner;
use crate::a::queue_kind::QueueKind;
use crate::a::resource_kind::ResourceKind;
use crate::f::step_output::StepOutput;
use crate::i::step_payload::StepPayload;
use crate::g::task_spec::TaskSpec;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_planner_builder_subengine::tests::new_log_planner::new_logPlanner;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_planner_builder_subengine::tests::started_planner::startedPlanner;
use std::convert::Into;
use std::option::Option::None;
use std::sync::Arc;

#[test]
fn capabilities_are_unions_per_queue_and_overall() {
    let log = new_logPlanner();
    let cpu = Arc::new(
        MockEngine::new("cpu", QueueKind::Cpu, &[ResourceKind::Tokenizer], &log)
            .with_caps(QueueKind::Cpu, CapabilitySet::new().with("operands", "fp32")),
    );
    let gpu_a = Arc::new(
        MockEngine::new("gpu_a", QueueKind::Gpu, &[], &log)
            .with_caps(QueueKind::Gpu, CapabilitySet::new().with("operands", "fp16")),
    );
    let gpu_b = Arc::new(
        MockEngine::new("gpu_b", QueueKind::Gpu, &[], &log)
            .with_caps(QueueKind::Gpu, CapabilitySet::new().with("fusion", "on")),
    );
    let values = ChainBuilder::new(None);
    let planner = startedPlanner(&[cpu, gpu_a, gpu_b], &values);
    let gpu_caps = planner.queue_capabilities(QueueKind::Gpu);
    assert!(gpu_caps.contains(& "operands".into(), & "fp16".into()));
    assert!(gpu_caps.contains(& "fusion".into(), & "on".into()));
    assert!(! gpu_caps.contains(& "operands".into(), & "fp32".into()));
    assert!(planner.queue_capabilities(QueueKind::Shared).is_empty());
    let all = planner.capabilities();
    for (axis, value) in [("operands", "fp32"), ("operands", "fp16"), ("fusion", "on")] {
        assert!(all.contains(& axis.into(), & value.into()));
    }
}
