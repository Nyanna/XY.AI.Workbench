use crate::a::closed_gate::ClosedGate;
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
use crate::a::shutdown_report::ShutdownReport;
use crate::f::step_output::StepOutput;
use crate::f::task::Task;
use crate::a::task_error::TaskError;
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
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::impl_engine_builder_start::tests::similarity_spec_engine::similarity_specEngine;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::impl_engine_builder_start::tests::wait_until_engine::wait_untilEngine;
use std::clone::Clone;
use std::option::Option::Some;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::sync::Arc;
use std::thread;

#[test]
fn shutdown_cancels_tasks_no_worker_took() {
    let (engine, cpu, _release) = blocked_fixture();
    let first = engine
        .enqueue_embedding(embedding_specEngine(), paramsEngine(1))
        .unwrap();
    wait_untilEngine(|| cpu.activations() >= 1);
    let second = engine
        .enqueue_embedding(embedding_specEngine(), paramsEngine(1))
        .unwrap();
    let third = engine
        .enqueue_similarity(similarity_specEngine(), paramsEngine(1))
        .unwrap();
    let gate = Arc::clone(&engine.gate);
    let report = thread::scope(|s| {
        s.spawn(|| {
            wait_untilEngine(|| gate.is_closed());
            cpu.release();
        });
        engine.shutdown()
    });
    assert_eq!(report, Ok(ShutdownReport { cancelled_tasks : 2 }));
    assert!(! engine.is_running());
    assert_eq!(first.state(), TaskState::Cancelled);
    for task in [&second, &third] {
        assert_eq!(task.state(), TaskState::Cancelled);
        assert!(matches!(task.result(), Some(Err(TaskError::Cancelled))));
    }
    assert!(engine.processor.task_queue().is_empty());
}
