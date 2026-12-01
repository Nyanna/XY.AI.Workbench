use crate::o::engine::Engine;
use crate::b::engine_error::EngineError;
use crate::l::engine_step::EngineStep;
use crate::n::engine_wiring::EngineWiring;
use crate::h::op_meta::OpMeta;
use crate::l::planner_handle::PlannerHandle;
#[cfg(test)]
use crate::r::impl_engine_builder_workers::tests::probe::Probe;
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
use crate::r::impl_engine_builder_workers::tests::embedding_spec_engine::embedding_specEngine;
#[cfg(test)]
use crate::r::impl_engine_builder_workers::tests::entries_engine::entriesEngine;
#[cfg(test)]
use crate::r::impl_engine_builder_workers::tests::new_log_engine::new_logEngine;
#[cfg(test)]
use crate::r::impl_engine_builder_workers::tests::params_engine::paramsEngine;
#[cfg(test)]
use crate::r::impl_engine_builder_workers::tests::start_with::start_with;
#[cfg(test)]
use crate::r::impl_engine_builder_workers::tests::trio_engine::trioEngine;
#[cfg(test)]
use crate::r::impl_engine_builder_workers::tests::wait_until_engine::wait_untilEngine;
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
