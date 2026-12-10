use crate::a::closed_gate::ClosedGate;
use crate::o::engine::Engine;
use crate::b::engine_error::EngineError;
use crate::l::engine_step::EngineStep;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::impl_engine_builder_start::tests::probe::Probe;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::impl_engine_builder_start::tests::release_on_drop::ReleaseOnDrop;
use crate::f::step_output::StepOutput;
use crate::f::task::Task;
use crate::a::task_params::TaskParams;
use crate::g::task_spec::TaskSpec;
use crate::a::task_state::TaskState;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::impl_engine_builder_start::tests::blocked_fixture::blocked_fixture;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::impl_engine_builder_start::tests::embedding_spec_engine::embedding_specEngine;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::impl_engine_builder_start::tests::params_engine::paramsEngine;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::impl_engine_builder_start::tests::wait_until_engine::wait_untilEngine;
use std::clone::Clone;
use std::mem::drop;
use std::sync::Arc;
use std::thread;

#[test]
fn drop_cancels_pending_tasks() {
    let (engine, cpu, _release) = blocked_fixture();
    engine.enqueue_embedding(embedding_specEngine(), paramsEngine(1)).unwrap();
    wait_untilEngine(|| cpu.activations() >= 1);
    let pending = engine.enqueue_embedding(embedding_specEngine(), paramsEngine(1)).unwrap();
    let gate = Arc::clone(&engine.gate);
    thread::scope(|s| {
        s.spawn(|| {
            wait_untilEngine(|| gate.is_closed());
            cpu.release();
        });
        drop(engine);
    });
    assert_eq!(pending.state(), TaskState::Cancelled);
}
