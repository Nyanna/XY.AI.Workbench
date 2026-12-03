use crate::a::arena_kind::ArenaKind;
use crate::a::launch::Launch;
use crate::d::ram_data::RamData;
use crate::f::batch_runner::BatchRunner;
use crate::f::step_output::StepOutput;
use crate::t::device_class::DeviceClass;
use crate::t::gpu_workspace_for::gpu_workspace_for;
use crate::t::impl_batch_runner_for_gpu_encode_runner::tests::gpu_runner::gpu_runner;
use crate::t::op_class::OpClass;
use crate::t::resident_fixtures::device_token_steps::device_token_steps;
use crate::t::resident_fixtures::exec_batch::exec_batch;
use crate::t::resident_fixtures::gpu_arena_subengine::gpu_arena_subengine;
use crate::t::resident_fixtures::gpu_lane::gpu_lane;
use crate::t::resident_fixtures::task_output::task_output;
use std::result::Result::Ok;
use std::sync::Arc;

#[test]
fn embedding_outputs_stay_in_the_workspace() {
    let texts: [&[&str]; 2] = [
        &[
            "passage: Rust is a systems programming language focused on safety and speed.",
            "passage: Hallo",
        ],
        &["passage: Bananen sind gelb."],
    ];
    let (_manager, sub) = gpu_arena_subengine(true);
    let workspace = Arc::new(gpu_workspace_for(&sub).unwrap());
    let mut runner = gpu_runner(&sub);
    runner.workspace = Some(Arc::clone(&workspace));
    let (_backend, mut lane) = gpu_lane();

    let (steps, host_tasks, pad) = device_token_steps(&texts, true);
    let mut batch = exec_batch(steps, Some(pad));
    assert_eq!(runner.run(&mut lane, &mut batch), Launch::Pending);
    lane.record_event().unwrap().wait().unwrap();
    runner.collect(&mut lane, batch, Ok(()));

    let (steps, device_tasks, pad) = device_token_steps(&texts, false);
    let mut batch = exec_batch(steps, Some(pad));
    assert_eq!(runner.run(&mut lane, &mut batch), Launch::Pending);
    lane.record_event().unwrap().wait().unwrap();
    runner.collect(&mut lane, batch, Ok(()));

    let allocator = workspace.allocators.allocator(ArenaKind::Workspace).unwrap();
    for (host, device) in host_tasks.iter().zip(&device_tasks) {
        let Ok(RamData::Floats(expected)) = task_output(host) else {
            panic!("the materializing run must embed every task");
        };
        let result = match device.result() {
            Some(Ok(StepOutput::Device(result))) => result.clone(),
            other => panic!("the output must stay on the device: {other:?}"),
        };
        assert!(allocator.bookkeeping.is_live(&result.handle));
        assert_eq!(workspace.read_rows(&result, 384).unwrap(), expected);
        workspace.release(result.handle);
        assert!(!allocator.bookkeeping.is_live(&result.handle));
    }
    assert_eq!(
        runner.closer.counters.snapshot().ops,
        vec![(DeviceClass::Gpu(0), OpClass::Embedding, 4)]
    );
    assert!(runner.pending.lock().unwrap().is_empty());
}
