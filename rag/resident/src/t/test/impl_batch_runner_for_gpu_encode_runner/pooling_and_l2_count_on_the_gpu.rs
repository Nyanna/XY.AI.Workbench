use crate::a::launch::Launch;
use crate::a::operation_kind::OperationKind;
use crate::a::task_id::TaskId;
use crate::d::ram_data::RamData;
use crate::f::batch_runner::BatchRunner;
use crate::f::step_output::StepOutput;
use crate::g::chain_input::ChainInput;
use crate::t::device_class::DeviceClass;
use crate::t::impl_batch_runner_for_gpu_encode_runner::tests::gpu_runner::gpu_runner;
use crate::t::op_class::OpClass;
use crate::t::resident_fixtures::embed_task::embed_task;
use crate::t::resident_fixtures::exec_batch::exec_batch;
use crate::t::resident_fixtures::gpu_e5_subengine::gpu_e5_subengine;
use crate::t::resident_fixtures::gpu_lane::gpu_lane;
use crate::t::resident_fixtures::single_step::single_step;
use crate::t::resident_fixtures::task_output::task_output;
use std::result::Result::Ok;

#[test]
fn pooling_and_l2_count_on_the_gpu() {
    let (_manager, sub) = gpu_e5_subengine(false);
    let mut runner = gpu_runner(&sub);
    runner.dimension = 2;
    let data = embed_task(&["a"], None);
    let rows = || ChainInput::Data(StepOutput::Ram(RamData::Floats(vec![3.0, 4.0, 0.0, 2.0])));
    let (pooling, pooled) = single_step(&data, TaskId(1), OperationKind::Pooling, rows());
    let (l2, normalized) = single_step(&data, TaskId(2), OperationKind::L2Normalization, rows());
    let (_backend, mut lane) = gpu_lane();
    assert_eq!(runner.run(&mut lane, &mut exec_batch(vec![pooling], None)), Launch::Finished);
    assert_eq!(runner.run(&mut lane, &mut exec_batch(vec![l2], None)), Launch::Finished);
    assert_eq!(task_output(&pooled), Ok(RamData::Floats(vec![3.0, 4.0, 0.0, 2.0])));
    assert_eq!(task_output(&normalized), Ok(RamData::Floats(vec![0.6, 0.8, 0.0, 1.0])));
    let ops = runner.closer.counters.snapshot().ops;
    assert!(ops.contains(&(DeviceClass::Gpu(0), OpClass::Pooling, 1)), "{ops:?}");
    assert!(ops.contains(&(DeviceClass::Gpu(0), OpClass::L2Normalization, 1)), "{ops:?}");
}
