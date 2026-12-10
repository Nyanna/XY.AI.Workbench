#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_planner_builder_subengine::tests::chain_builder::ChainBuilder;
use crate::g::chain_input::ChainInput;
use crate::d::impl_model_descriptor_e5_small_default::a::e5_small_model_id::E5_SMALL_MODEL_ID;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_planner_builder_subengine::tests::fixed_resolver_planner::FixedResolverPlanner;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_planner_builder_subengine::tests::mock_engine::MockEngine;
use crate::c::model_descriptor::ModelDescriptor;
use crate::e::model_registry::ModelRegistry;
use crate::h::op_meta::OpMeta;
use crate::h::planned_operation::PlannedOperation;
use crate::k::planner_builder::PlannerBuilder;
use crate::a::planner_config_error::PlannerConfigError;
use crate::f::step_output::StepOutput;
use crate::i::step_payload::StepPayload;
use crate::g::task_spec::TaskSpec;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_planner_builder_subengine::tests::test_builder_planner::TestBuilderPlanner;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_planner_builder_subengine::tests::descriptor_planner::descriptorPlanner;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_planner_builder_subengine::tests::registry_planner::registryPlanner;
use std::clone::Clone;
use std::sync::Arc;

pub(crate) fn builder(engines: &[Arc<MockEngine>], values: &Arc<ChainBuilder>) -> TestBuilderPlanner {
    let mut b = PlannerBuilder::new(registryPlanner(), Arc::new(FixedResolverPlanner), values.clone())
        .model(descriptorPlanner())
        .unwrap()
        .default_model(E5_SMALL_MODEL_ID)
        .unwrap();
    for engine in engines {
        b = b.subengine(engine.clone()).unwrap();
    }
    b
}
