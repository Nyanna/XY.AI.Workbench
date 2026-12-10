use crate::o::engine::Engine;
use crate::b::engine_error::EngineError;
use crate::l::engine_step::EngineStep;
use crate::h::op_meta::OpMeta;
use crate::l::planner_handle::PlannerHandle;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::impl_engine_builder_start::tests::probe::Probe;
use crate::i::processor::Processor;
use crate::d::queue::Queue;
use crate::a::shutdown_report::ShutdownReport;
use crate::f::step_output::StepOutput;
use crate::f::task::Task;
use crate::b::task_meta::TaskMeta;
use crate::a::task_params::TaskParams;
use crate::g::task_spec::TaskSpec;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::impl_engine_builder_start::tests::embedding_spec_engine::embedding_specEngine;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::impl_engine_builder_start::tests::foreign_spec::foreign_spec;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::impl_engine_builder_start::tests::new_log_engine::new_logEngine;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::impl_engine_builder_start::tests::params_engine::paramsEngine;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::impl_engine_builder_start::tests::similarity_spec_engine::similarity_specEngine;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::impl_engine_builder_start::tests::start_with::start_with;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::impl_engine_builder_start::tests::trio_engine::trioEngine;
use std::result::Result::Err;
use std::result::Result::Ok;

#[test]
fn shutdown_is_idempotent_and_closes_the_engine() {
    let log = new_logEngine();
    let engine = start_with(&trioEngine(&log));
    assert_eq!(engine.shutdown(), Ok(ShutdownReport { cancelled_tasks : 0 }));
    assert_eq!(engine.shutdown(), Ok(ShutdownReport { cancelled_tasks : 0 }));
    assert!(! engine.is_running());
    assert!(
        matches!(engine.enqueue(foreign_spec(), paramsEngine(1)), Err(EngineError::ShutDown))
    );
    assert!(
        matches!(engine.enqueue_embedding(embedding_specEngine(), paramsEngine(1)),
        Err(EngineError::ShutDown))
    );
    assert!(
        matches!(engine.enqueue_similarity(similarity_specEngine(), paramsEngine(1)),
        Err(EngineError::ShutDown))
    );
    assert!(engine.processor.task_queue().is_empty());
}
