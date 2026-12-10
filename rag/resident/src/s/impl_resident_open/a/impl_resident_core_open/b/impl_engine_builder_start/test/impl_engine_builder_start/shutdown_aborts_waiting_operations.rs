use crate::g::chain_input::ChainInput;
use crate::c::claim_queue::ClaimQueue;
use crate::o::engine::Engine;
use crate::b::engine_error::EngineError;
use crate::l::engine_step::EngineStep;
use crate::n::engine_wiring::EngineWiring;
use crate::h::op_meta::OpMeta;
use crate::h::planned_operation::PlannedOperation;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::impl_engine_builder_start::tests::probe::Probe;
use crate::d::queue::Queue;
use crate::a::queue_kind::QueueKind;
use crate::a::shutdown_report::ShutdownReport;
use crate::d::impl_ticket_wait::a::state_queue::StateQueue;
use crate::f::step_output::StepOutput;
use crate::i::step_payload::StepPayload;
use crate::f::task::Task;
use crate::b::task_context::TaskContext;
use crate::a::task_error::TaskError;
use crate::a::task_params::TaskParams;
use crate::g::task_spec::TaskSpec;
use crate::a::task_state::TaskState;
use crate::c::ticket::Ticket;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::impl_engine_builder_start::tests::embedding_spec_engine::embedding_specEngine;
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
use std::clone::Clone;
use std::option::Option::Some;
use std::result::Result::Err;
use std::result::Result::Ok;

#[test]
fn shutdown_aborts_waiting_operations() {
    for kind in [QueueKind::Cpu, QueueKind::Gpu, QueueKind::Shared] {
        let log = new_logEngine();
        let engine = start_with(&trioEngine(&log));
        let task = engine
            .enqueue_embedding(embedding_specEngine(), paramsEngine(1))
            .unwrap();
        let cpu = engine.wiring().ops_queue(QueueKind::Cpu);
        wait_untilEngine(|| !cpu.is_empty());
        let mut claim = cpu.take().unwrap();
        let meta = claim.meta().clone();
        let step = claim.take_payload().unwrap();
        let context = step.step.context().clone();
        claim.complete(Ok(()));
        let ticket = engine.wiring().ops_queue(kind).push(meta, step);
        assert_eq!(task.state(), TaskState::Claimed);
        engine.shutdown().unwrap();
        assert_eq!(task.state(), TaskState::Cancelled);
        assert!(matches!(task.result(), Some(Err(TaskError::Cancelled))));
        assert_eq!(ticket.state(), StateQueue::Abandoned);
        assert!(context.is_cancelled());
        assert_eq!(context.open_operations(), 0);
        assert!(context.first_error().is_none());
        for queue in [QueueKind::Cpu, QueueKind::Gpu, QueueKind::Shared] {
            assert!(engine.wiring().ops_queue(queue).is_empty());
        }
    }
}
