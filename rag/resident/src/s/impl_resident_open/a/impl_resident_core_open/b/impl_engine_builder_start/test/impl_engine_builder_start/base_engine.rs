use crate::q::engine_builder::EngineBuilder;
use crate::l::engine_step::EngineStep;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::impl_engine_builder_start::tests::engine_values::EngineValues;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::impl_engine_builder_start::tests::fixed_resolver_engine::FixedResolverEngine;
use crate::l::late_sink::LateSink;
use crate::c::model_descriptor::ModelDescriptor;
use crate::c::plan_error::PlanError;
use crate::f::step_output::StepOutput;
use crate::g::task_spec::TaskSpec;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::impl_engine_builder_start::tests::test_builder_engine::TestBuilderEngine;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::impl_engine_builder_start::tests::descriptor_engine::descriptorEngine;
use std::clone::Clone;
use std::string::String;
use std::sync::Arc;

pub(crate) fn baseEngine(late: &LateSink<TaskSpec, String>) -> TestBuilderEngine {
    EngineBuilder::new()
        .model(descriptorEngine())
        .task_resolver(Arc::new(FixedResolverEngine))
        .value_builder(Arc::new(EngineValues { late: late.clone() }))
        .plan_error(Arc::new(|e: &PlanError| format!("plan:{e}")))
}
