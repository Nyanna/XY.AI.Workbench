use crate::f::batch_runner::BatchRunner;
use crate::j::cpu_subengine::CpuSubengine;
use crate::e::cuda_backend::CudaBackend;
use crate::a::device_class::DeviceClass;
use crate::b::device_counters::DeviceCounters;
use crate::r::impl_resident_stats::b::device_stats::DeviceStats;
use crate::o::encode_runner::EncodeRunner;
use crate::h::encoder_profiles::EncoderProfiles;
use crate::l::engine_step::EngineStep;
use crate::d::event::Event;
use crate::b::event_error::EventError;
use crate::b::exec_batch::ExecBatch;
use crate::q::gpu_device_manager::GpuDeviceManager;
use crate::q::gpu_encode_runner::GpuEncodeRunner;
use crate::p::gpu_subengine::GpuSubengine;
use crate::e::lane::Lane;
use crate::c::lane_error::LaneError;
use crate::a::launch::Launch;
use crate::r::impl_resident_stats::a::op_class::OpClass;
use crate::c::resident_task::ResidentTask;
use crate::b::resident_task_error::ResidentTaskError;
use crate::n::step_closer::StepCloser;
use crate::f::step_output::StepOutput;
use crate::f::task::Task;
use crate::a::task_id::TaskId;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::load_gpu_encoder::load_gpu_encoder::tests::cosine::cosine;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::load_gpu_encoder::load_gpu_encoder::tests::e5_subengine::e5_subengine;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::load_gpu_encoder::load_gpu_encoder::tests::exec_batch_fn::exec_batch;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::load_gpu_encoder::load_gpu_encoder::tests::gpu_e5_subengine::gpu_e5_subengine;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::load_gpu_encoder::load_gpu_encoder::tests::gpu_lane_gpu_lane::gpu_laneGpuLane;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::load_gpu_encoder::load_gpu_encoder::tests::gpu_runner::gpu_runner;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::load_gpu_encoder::load_gpu_encoder::tests::task_output::task_output;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::load_gpu_encoder::load_gpu_encoder::tests::test_closer::test_closer;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::load_gpu_encoder::load_gpu_encoder::tests::test_lane::test_lane;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::load_gpu_encoder::load_gpu_encoder::tests::token_steps::token_steps;
use crate::d::ram_data::RamData::Floats;
use std::iter::Iterator;
use std::option::Option::None;
use std::option::Option::Some;
use std::result::Result::Ok;
use std::sync::Arc;
#[test]
fn gpu_rows_match_the_cpu_runner_and_keep_their_task() {
    let tasks: [&[&str]; 2] = [
        &[
            "passage: Rust is a systems programming language focused on safety and speed.",
            "passage: Hallo",
        ],
        &["passage: Bananen sind gelb."],
    ];
    let (_manager, sub) = gpu_e5_subengine(true);
    let runner = gpu_runner(&sub);
    let (steps, gpu_tasks, pad) = token_steps(&tasks);
    let mut batch = exec_batch(steps, Some(pad));
    let (_backend, mut lane) = gpu_laneGpuLane();
    assert_eq!(runner.run(& mut lane, & mut batch), Launch::Pending);
    lane.record_event().unwrap().wait().unwrap();
    runner.collect(&mut lane, batch, Ok(()));
    let cpu = EncodeRunner {
        sub: e5_subengine(),
        closer: test_closer(),
        dimension: 384,
        profiles: None,
    };
    let (steps, cpu_tasks, pad) = token_steps(&tasks);
    assert_eq!(
        cpu.run(& mut test_lane(), & mut exec_batch(steps, Some(pad))), Launch::Finished
    );
    let mut rows = 0;
    for (gpu, cpu) in gpu_tasks.iter().zip(&cpu_tasks) {
        let (Ok(Floats(g)), Ok(Floats(c))) = (task_output(gpu), task_output(cpu)) else {
            panic!("both runners must embed every task");
        };
        assert_eq!(g.len(), c.len());
        for (g, c) in g.chunks(384).zip(c.chunks(384)) {
            let similarity = cosine(g, c);
            assert!(similarity >= 0.999, "cosine {similarity}");
            rows += 1;
        }
    }
    assert_eq!(rows, 3);
    assert_eq!(
        runner.closer.counters.snapshot().ops, vec![(DeviceClass::Gpu(0),
        OpClass::Embedding, 2)]
    );
}
#[test]
fn overlapping_gpu_batches_keep_outputs_on_their_operations() {
    let (_manager, sub) = gpu_e5_subengine(true);
    let runner = gpu_runner(&sub);
    let (steps, first, pad) = token_steps(
        &[&["passage: one"], &["passage: two", "passage: three"]],
    );
    let mut first_batch = exec_batch(steps, Some(pad));
    let (steps, second, pad) = token_steps(
        &[&["passage: four", "passage: five", "passage: six"]],
    );
    let mut second_batch = exec_batch(steps, Some(pad));
    assert_eq!(
        first_batch.tasks[0].step.node.task_id, second_batch.tasks[0].step.node.task_id
    );
    let (_backend, mut lane) = gpu_laneGpuLane();
    assert_eq!(runner.run(& mut lane, & mut first_batch), Launch::Pending);
    assert_eq!(runner.run(& mut lane, & mut second_batch), Launch::Pending);
    let first_output = &first_batch.tasks[0].embedding.as_ref().unwrap().output;
    let next_output = &first_batch.tasks[1].embedding.as_ref().unwrap().output;
    let second_output = &second_batch.tasks[0].embedding.as_ref().unwrap().output;
    assert!(Arc::ptr_eq(first_output, next_output));
    assert!(! Arc::ptr_eq(first_output, second_output));
    assert!(first_output.host_rows.get().is_none());
    lane.record_event().unwrap().wait().unwrap();
    first_batch.tasks.swap(0, 1);
    runner.collect(&mut lane, second_batch, Ok(()));
    runner.collect(&mut lane, first_batch, Ok(()));
    for (task, expected_rows) in first.iter().chain(&second).zip([1, 2, 3]) {
        let Ok(Floats(values)) = task_output(task) else {
            panic!("every operation must publish its own output");
        };
        assert_eq!(values.len(), expected_rows * 384);
    }
}
