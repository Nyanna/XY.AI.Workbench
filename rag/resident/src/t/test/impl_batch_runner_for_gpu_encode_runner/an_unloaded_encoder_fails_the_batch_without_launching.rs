use crate::a::device_kind::DeviceKind;
use crate::a::launch::Launch;
use crate::a::operation_kind::OperationKind;
use crate::e::init_request::InitRequest;
use crate::f::batch_runner::BatchRunner;
use crate::t::impl_batch_runner_for_gpu_encode_runner::tests::gpu_runner::gpu_runner;
use crate::t::resident_fixtures::e5_model::e5_model;
use crate::t::resident_fixtures::exec_batch::exec_batch;
use crate::t::resident_fixtures::gpu_e5_subengine::gpu_e5_subengine;
use crate::t::resident_fixtures::gpu_lane::gpu_lane;
use crate::t::resident_fixtures::task_output::task_output;
use crate::t::resident_fixtures::token_steps::token_steps;
use crate::t::resident_task_error::ResidentTaskError;
use std::time::Instant;

#[test]
fn an_unloaded_encoder_fails_the_batch_without_launching() {
    let (_manager, sub) = gpu_e5_subengine(false);
    let runner = gpu_runner(&sub);
    let (steps, tasks, pad) = token_steps(&[&["passage: eins"]]);
    let mut batch = exec_batch(steps, Some(pad));
    let (_backend, mut lane) = gpu_lane();
    assert_eq!(runner.run(&mut lane, &mut batch), Launch::Finished);
    let Err(ResidentTaskError::Op { kind, device, reason }) = task_output(&tasks[0]) else {
        panic!("the batch must fail");
    };
    assert_eq!((kind, device), (OperationKind::Embedding, DeviceKind::Gpu));
    assert!(reason.contains("not loaded"), "{reason}");
    assert!(runner.pending.lock().unwrap().is_empty());
    assert!(matches!(
        sub.request_model(&e5_model(), 9, Instant::now()).unwrap(),
        InitRequest::Started(_)
    ));
}
