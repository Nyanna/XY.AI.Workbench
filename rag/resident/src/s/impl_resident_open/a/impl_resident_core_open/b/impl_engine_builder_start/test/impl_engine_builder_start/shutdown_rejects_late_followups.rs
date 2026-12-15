use crate::g::chain_input::ChainInput;
use crate::c::claim_queue::ClaimQueue;
use crate::o::engine::Engine;
use crate::b::engine_error::EngineError;
use crate::l::engine_step::EngineStep;
use crate::n::engine_wiring::EngineWiring;
use crate::a::follow_up_sink::FollowUpSink;
use crate::h::op_meta::OpMeta;
use crate::g::operation_node::OperationNode;
use crate::h::planned_operation::PlannedOperation;
use crate::h::planned_step::PlannedStep;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::impl_engine_builder_start::tests::probe::Probe;
use crate::d::queue::Queue;
use crate::a::queue_kind::QueueKind;
use crate::a::shutdown_report::ShutdownReport;
use crate::f::step_output::StepOutput;
use crate::i::step_payload::StepPayload;
use crate::f::task::Task;
use crate::b::task_context::TaskContext;
use crate::a::task_error::TaskError;
use crate::a::task_params::TaskParams;
use crate::g::task_spec::TaskSpec;
use crate::c::ticket::Ticket;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::impl_engine_builder_start::tests::embedding_spec_engine::embedding_specEngine;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::impl_engine_builder_start::tests::new_log_engine::new_logEngine;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::impl_engine_builder_start::tests::params_engine::paramsEngine;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::impl_engine_builder_start::tests::start_with::start_with;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::impl_engine_builder_start::tests::trio_engine::trioEngine;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::impl_engine_builder_start::tests::wait_until_engine::wait_untilEngine;
use std::clone::Clone;
use std::option::Option::Some;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::sync::Arc;
use std::vec::Vec;
use crate::a::queue_kind::QueueKind::Cpu;
use crate::a::queue_kind::QueueKind::Gpu;
use crate::a::queue_kind::QueueKind::Shared;

#[test]
fn shutdown_rejects_late_followups() {
    let log = new_logEngine();
    let engine = start_with(&trioEngine(&log));
    let task = engine.enqueue_embedding(embedding_specEngine(), paramsEngine(1)).unwrap();
    let queue = engine.wiring().ops_queue(Cpu);
    wait_untilEngine(|| !queue.is_empty());
    let mut claim = queue.take().unwrap();
    let meta = claim.meta().clone();
    let mut step = claim.take_payload().unwrap();
    claim.complete(Ok(()));
    let context = Arc::clone(step.step.context());
    let sink = Arc::clone(&step.sink);
    let next = step.step.rest.remove(0);
    context.register_follow_ups(1);
    let followup = StepPayload::new(next.node, Arc::clone(&context), Vec::new());
    queue.push(meta, step);
    engine.shutdown().unwrap();
    assert_eq!(context.open_operations(), 1);
    sink.submit(Some(next.placement), followup);
    assert_eq!(context.open_operations(), 0);
    assert!(context.first_error().is_none());
    assert!(matches!(task.result(), Some(Err(TaskError::Cancelled))));
    for kind in [Cpu, Gpu, Shared] {
        assert!(engine.wiring().ops_queue(kind).is_empty());
    }
}
