use crate::o::engine::Engine;
use crate::b::engine_error::EngineError;
use crate::l::engine_step::EngineStep;
use crate::n::engine_wiring::EngineWiring;
use crate::h::op_meta::OpMeta;
use crate::l::planner_handle::PlannerHandle;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::impl_engine_builder_start::tests::probe::Probe;
use crate::i::processor::Processor;
use crate::d::queue::Queue;
use crate::a::queue_kind::QueueKind;
use crate::f::step_output::StepOutput;
use crate::f::task::Task;
use crate::b::task_meta::TaskMeta;
use crate::a::task_params::TaskParams;
use crate::g::task_spec::TaskSpec;
use crate::a::task_state::TaskState;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::impl_engine_builder_start::tests::embedding_spec_engine::embedding_specEngine;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::impl_engine_builder_start::tests::entries_engine::entriesEngine;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::impl_engine_builder_start::tests::new_log_engine::new_logEngine;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::impl_engine_builder_start::tests::params_engine::paramsEngine;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::impl_engine_builder_start::tests::start_with::start_with;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::impl_engine_builder_start::tests::trio_engine::trioEngine;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::impl_engine_builder_start::tests::wait_until_engine::wait_untilEngine;
use std::cmp::PartialEq;
use std::iter::Iterator;
use std::vec::Vec;

#[test]
fn enqueued_task_is_expanded_by_a_worker() {
    let log = new_logEngine();
    let probes = trioEngine(&log);
    let engine = start_with(&probes);
    let task = engine.enqueue_embedding(embedding_specEngine(), paramsEngine(1)).unwrap();
    wait_untilEngine(|| task.state() == TaskState::Claimed);
    assert_eq!(engine.wiring().ops_queue(QueueKind::Cpu).len(), 1);
    let log = entriesEngine(&log);
    let activations: Vec<_> = log.iter().filter(|e| e.ends_with(":activate")).collect();
    assert_eq!(activations, ["cpu:activate", "shared:activate"]);
    assert!(engine.processor.task_queue().is_empty());
}
