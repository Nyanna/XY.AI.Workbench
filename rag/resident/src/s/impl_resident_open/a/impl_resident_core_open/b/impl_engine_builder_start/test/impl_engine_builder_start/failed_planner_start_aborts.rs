use crate::o::engine::Engine;
use crate::q::engine_builder::EngineBuilder;
use crate::b::engine_error::EngineError;
use crate::l::engine_step::EngineStep;
use crate::l::late_sink::LateSink;
use crate::a::planner_config_error::PlannerConfigError;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::impl_engine_builder_start::tests::probe::Probe;
use crate::a::queue_kind::QueueKind;
use crate::a::resource_kind::ResourceKind;
use crate::f::step_output::StepOutput;
use crate::g::task_spec::TaskSpec;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::impl_engine_builder_start::tests::base_engine::baseEngine;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::impl_engine_builder_start::tests::new_log_engine::new_logEngine;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::impl_engine_builder_start::tests::start_error::start_error;
use std::sync::Arc;
use crate::a::queue_kind::QueueKind::Cpu;
use crate::a::resource_kind::ResourceKind::Tokenizer;

#[test]
fn failed_planner_start_aborts() {
    let log = new_logEngine();
    let probe = Probe::new("cpu", Cpu, &[Tokenizer], &log)
        .failing_start("nope");
    let late = LateSink::new();
    let e = start_error(baseEngine(&late).subengine(Arc::new(probe)).start());
    assert!(matches!(e, EngineError::Planner(PlannerConfigError::StartFailed { .. })));
}
