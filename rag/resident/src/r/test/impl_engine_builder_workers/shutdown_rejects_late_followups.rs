use crate::a::queue_kind::QueueKind;
use crate::a::task_error::TaskError;
use crate::i::step_payload::StepPayload;
use crate::r::impl_engine_builder_workers::tests::embedding_spec_engine::embedding_specEngine;
use crate::r::impl_engine_builder_workers::tests::new_log_engine::new_logEngine;
use crate::r::impl_engine_builder_workers::tests::params_engine::paramsEngine;
use crate::r::impl_engine_builder_workers::tests::start_with::start_with;
use crate::r::impl_engine_builder_workers::tests::trio_engine::trioEngine;
use crate::r::impl_engine_builder_workers::tests::wait_until_engine::wait_untilEngine;
use std::sync::Arc;

#[test]
fn shutdown_rejects_late_followups() {
    let log = new_logEngine();
    let engine = start_with(&trioEngine(&log));
    let task = engine.enqueue_embedding(embedding_specEngine(), paramsEngine(1)).unwrap();
    let queue = engine.wiring().ops_queue(QueueKind::Cpu);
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
    for kind in [QueueKind::Cpu, QueueKind::Gpu, QueueKind::Shared] {
        assert!(engine.wiring().ops_queue(kind).is_empty());
    }
}
