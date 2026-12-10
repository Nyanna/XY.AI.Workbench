use crate::o::engine::Engine;
use crate::q::engine_builder::EngineBuilder;
use crate::b::engine_error::EngineError;
use crate::l::engine_step::EngineStep;
use crate::l::late_sink::LateSink;
use crate::a::planner_config_error::PlannerConfigError;
use crate::f::step_output::StepOutput;
use crate::g::task_spec::TaskSpec;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::impl_engine_builder_start::tests::base_engine::baseEngine;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::impl_engine_builder_start::tests::start_error::start_error;

#[test]
fn planner_configuration_errors_are_wrapped() {
    let late = LateSink::new();
    let e = start_error(baseEngine(&late).default_model("no-such-model").start());
    assert!(matches!(e, EngineError::Planner(_)));
}
