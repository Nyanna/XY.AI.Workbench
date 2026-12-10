use crate::g::chain_input::ChainInput;
use crate::o::engine::Engine;
use crate::l::engine_step::EngineStep;
use crate::l::late_sink::LateSink;
use crate::h::op_meta::OpMeta;
use crate::h::planned_operation::PlannedOperation;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::impl_engine_builder_start::tests::probe::Probe;
use crate::f::step_output::StepOutput;
use crate::i::step_payload::StepPayload;
use crate::g::task_spec::TaskSpec;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::impl_engine_builder_start::tests::start_with::start_with;
use std::clone::Clone;
use std::string::String;

#[test]
fn late_sink_binds_once() {
    let late: LateSink<TaskSpec, String> = LateSink::new();
    assert!(! late.is_bound());
    let engine = start_with(&[]);
    assert!(late.bind(engine.sink()));
    assert!(late.is_bound());
    assert!(! late.clone().bind(engine.sink()));
}
