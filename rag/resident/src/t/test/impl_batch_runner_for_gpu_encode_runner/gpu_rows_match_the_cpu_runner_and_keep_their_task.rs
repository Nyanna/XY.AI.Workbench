use crate::a::launch::Launch;
use crate::a::operation_kind::OperationKind;
use crate::d::ram_data::RamData;
use crate::f::batch_runner::BatchRunner;
use crate::t::device_class::DeviceClass;
use crate::t::encode_runner::EncodeRunner;
use crate::t::impl_batch_runner_for_gpu_encode_runner::tests::gpu_runner::gpu_runner;
use crate::t::op_class::OpClass;
use crate::t::resident_fixtures::cosine::cosine;
use crate::t::resident_fixtures::e5_subengine::e5_subengine;
use crate::t::resident_fixtures::exec_batch::exec_batch;
use crate::t::resident_fixtures::gpu_e5_subengine::gpu_e5_subengine;
use crate::t::resident_fixtures::gpu_lane::gpu_lane;
use crate::t::resident_fixtures::task_output::task_output;
use crate::t::resident_fixtures::test_closer::test_closer;
use crate::t::resident_fixtures::test_lane::test_lane;
use crate::t::resident_fixtures::token_steps::token_steps;
use std::result::Result::Ok;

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
    let (_backend, mut lane) = gpu_lane();
    assert_eq!(runner.run(&mut lane, &mut batch), Launch::Pending);
    lane.record_event().unwrap().wait().unwrap();
    runner.collect(&mut lane, batch, Ok(()));

    let cpu = EncodeRunner { sub: e5_subengine(), closer: test_closer(), dimension: 384 };
    let (steps, cpu_tasks, pad) = token_steps(&tasks);
    assert_eq!(cpu.run(&mut test_lane(), &mut exec_batch(steps, Some(pad))), Launch::Finished);

    let mut rows = 0;
    for (gpu, cpu) in gpu_tasks.iter().zip(&cpu_tasks) {
        let (Ok(RamData::Floats(g)), Ok(RamData::Floats(c))) = (task_output(gpu), task_output(cpu)) else {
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
        runner.closer.counters.snapshot().ops,
        vec![(DeviceClass::Gpu(0), OpClass::Embedding, 2)]
    );
    assert!(runner.pending.lock().unwrap().is_empty());
}
