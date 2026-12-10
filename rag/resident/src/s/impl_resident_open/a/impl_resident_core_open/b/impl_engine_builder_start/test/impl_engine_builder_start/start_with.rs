use crate::g::chain_input::ChainInput;
use crate::o::engine::Engine;
use crate::q::engine_builder::EngineBuilder;
use crate::b::engine_error::EngineError;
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
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::impl_engine_builder_start::tests::test_engine::TestEngine;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::impl_engine_builder_start::tests::base_engine::baseEngine;
use std::clone::Clone;
use std::sync::Arc;

pub(crate) fn start_with(probes: &[Arc<Probe>]) -> TestEngine {
    let late = LateSink::new();
    let mut builder = baseEngine(&late);
    for probe in probes {
        builder = builder.subengine(probe.clone());
    }
    let engine = builder.start().unwrap();
    assert!(late.bind(engine.sink()));
    engine
}
