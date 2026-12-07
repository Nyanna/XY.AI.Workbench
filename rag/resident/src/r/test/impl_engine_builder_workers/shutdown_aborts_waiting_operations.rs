use crate::a::queue_kind::QueueKind;
use crate::a::task_error::TaskError;
use crate::a::task_state::TaskState;
use crate::d::impl_ticket_wait::a::state_queue::StateQueue;
use crate::r::impl_engine_builder_workers::tests::embedding_spec_engine::embedding_specEngine;
use crate::r::impl_engine_builder_workers::tests::new_log_engine::new_logEngine;
use crate::r::impl_engine_builder_workers::tests::params_engine::paramsEngine;
use crate::r::impl_engine_builder_workers::tests::start_with::start_with;
use crate::r::impl_engine_builder_workers::tests::trio_engine::trioEngine;
use crate::r::impl_engine_builder_workers::tests::wait_until_engine::wait_untilEngine;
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
