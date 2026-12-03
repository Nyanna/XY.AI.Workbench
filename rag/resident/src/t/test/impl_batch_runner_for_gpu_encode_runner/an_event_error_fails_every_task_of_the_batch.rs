use crate::a::device_handle::DeviceHandle;
use crate::a::device_kind::DeviceKind;
use crate::a::launch::Launch;
use crate::a::operation_kind::OperationKind;
use crate::b::event_error::EventError;
use crate::f::batch_runner::BatchRunner;
use crate::t::impl_batch_runner_for_gpu_encode_runner::tests::gpu_runner::gpu_runner;
use crate::t::resident_fixtures::exec_batch::exec_batch;
use crate::t::resident_fixtures::gpu_e5_subengine::gpu_e5_subengine;
use crate::t::resident_fixtures::gpu_lane::gpu_lane;
use crate::t::resident_fixtures::task_output::task_output;
use crate::t::resident_fixtures::token_steps::token_steps;
use crate::t::resident_task_error::ResidentTaskError;
use std::result::Result::Err;

#[test]
fn an_event_error_fails_every_task_of_the_batch() {
    let (_manager, sub) = gpu_e5_subengine(true);
    let runner = gpu_runner(&sub);
    let (steps, tasks, pad) = token_steps(&[&["passage: eins"], &["passage: zwei", "passage: drei"]]);
    let mut batch = exec_batch(steps, Some(pad));
    let (_backend, mut lane) = gpu_lane();
    assert_eq!(runner.run(&mut lane, &mut batch), Launch::Pending);
    lane.record_event().unwrap().wait().unwrap();
    let failure = EventError { device: DeviceHandle::Gpu(0), cause: "device lost".into() };
    runner.collect(&mut lane, batch, Err(failure));
    for task in &tasks {
        assert_eq!(
            task_output(task),
            Err(ResidentTaskError::Op {
                kind: OperationKind::Embedding,
                device: DeviceKind::Gpu,
                reason: "device lost".into(),
            })
        );
    }
    assert!(runner.closer.counters.snapshot().ops.is_empty());
    assert!(runner.pending.lock().unwrap().is_empty());
}
