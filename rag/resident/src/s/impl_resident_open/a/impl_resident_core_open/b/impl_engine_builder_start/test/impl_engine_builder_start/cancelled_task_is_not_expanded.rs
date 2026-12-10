use crate::o::engine::Engine;
use crate::b::engine_error::EngineError;
use crate::l::engine_step::EngineStep;
use crate::h::op_meta::OpMeta;
use crate::l::planner_handle::PlannerHandle;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::impl_engine_builder_start::tests::probe::Probe;
use crate::i::processor::Processor;
use crate::d::queue::Queue;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::impl_engine_builder_start::tests::release_on_drop::ReleaseOnDrop;
use crate::f::step_output::StepOutput;
use crate::f::task::Task;
use crate::b::task_meta::TaskMeta;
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

#[test]
fn cancelled_task_is_not_expanded() {
    let (engine, cpu, release) = blocked_fixture();
    let first = engine.enqueue_embedding(embedding_specEngine(), paramsEngine(1)).unwrap();
    wait_untilEngine(|| cpu.activations() >= 1);
    let second = engine.enqueue_embedding(embedding_specEngine(), paramsEngine(1)).unwrap();
    assert!(second.cancel());
    release.0.release();
    wait_untilEngine(|| engine.processor.task_queue().is_empty());
    assert_eq!(second.state(), TaskState::Cancelled);
    assert_eq!(first.state(), TaskState::Claimed);
    assert_eq!(cpu.activations(), 1);
}
