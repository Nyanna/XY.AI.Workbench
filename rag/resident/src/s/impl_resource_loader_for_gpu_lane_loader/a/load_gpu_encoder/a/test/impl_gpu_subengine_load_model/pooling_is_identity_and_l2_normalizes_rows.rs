use crate::f::batch_runner::BatchRunner;
use crate::j::cpu_subengine::CpuSubengine;
use crate::a::device_class::DeviceClass;
use crate::b::device_counters::DeviceCounters;
use crate::a::device_kind::DeviceKind;
use crate::r::impl_resident_stats::b::device_stats::DeviceStats;
use crate::o::encode_runner::EncodeRunner;
use crate::l::engine_step::EngineStep;
use crate::b::exec_batch::ExecBatch;
use crate::b::index_write_request::IndexWriteRequest;
use crate::e::lane::Lane;
use crate::a::launch::Launch;
use crate::r::impl_resident_stats::a::op_class::OpClass;
use crate::c::resident_task::ResidentTask;
use crate::b::resident_task_error::ResidentTaskError;
use crate::n::step_closer::StepCloser;
use crate::f::task::Task;
use crate::a::task_id::TaskId;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::load_gpu_encoder::a::impl_gpu_subengine_load_model::tests::e5_subengine::e5_subengine;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::load_gpu_encoder::a::impl_gpu_subengine_load_model::tests::embed_task::embed_task;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::load_gpu_encoder::a::impl_gpu_subengine_load_model::tests::exec_batch_fn::exec_batch;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::load_gpu_encoder::a::impl_gpu_subengine_load_model::tests::single_step::single_step;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::load_gpu_encoder::a::impl_gpu_subengine_load_model::tests::task_output::task_output;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::load_gpu_encoder::a::impl_gpu_subengine_load_model::tests::test_closer::test_closer;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::load_gpu_encoder::a::impl_gpu_subengine_load_model::tests::test_lane::test_lane;
use crate::g::chain_input::ChainInput::Data;
use crate::a::operation_kind::OperationKind::L2Normalization;
use crate::a::operation_kind::OperationKind::Pooling;
use crate::a::operation_kind::OperationKind::Tokenization;
use crate::d::ram_data::RamData::Floats;
use crate::d::ram_data::RamData::TextList;
use crate::f::step_output::StepOutput::Ram;
use std::clone::Clone;
use std::convert::Into;
use std::ops::Fn;
use std::option::Option::None;
use std::option::Option::Some;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::vec::Vec;
#[test]
fn pooling_is_identity_and_l2_normalizes_rows() {
    let data = embed_task(&["a", "b"], None);
    let floats = |values: Vec<f32>| Data(Ram(Floats(values)));
    let rows = vec![3.0, 4.0, 0.0, 0.0];
    let (pool, pool_task) = single_step(&data, TaskId(1), Pooling, floats(rows.clone()));
    let (norm, norm_task) = single_step(
        &data,
        TaskId(2),
        L2Normalization,
        floats(rows.clone()),
    );
    let (ragged, ragged_task) = single_step(
        &data,
        TaskId(3),
        L2Normalization,
        floats(vec![1.0; 3]),
    );
    let (wrong, wrong_task) = single_step(
        &data,
        TaskId(4),
        Tokenization,
        Data(Ram(TextList(vec!["a".into()]))),
    );
    let runner = EncodeRunner {
        sub: e5_subengine(),
        closer: test_closer(),
        dimension: 2,
        profiles: None,
    };
    let mut lane = test_lane();
    for step in [pool, norm, ragged, wrong] {
        runner.run(&mut lane, &mut exec_batch(vec![step], Some(0)));
    }
    assert_eq!(task_output(& pool_task), Ok(Floats(rows)));
    assert_eq!(task_output(& norm_task), Ok(Floats(vec![0.6, 0.8, 0.0, 0.0])));
    assert!(matches!(task_output(& ragged_task), Err(ResidentTaskError::Contract(_))));
    assert!(
        matches!(task_output(& wrong_task), Err(ResidentTaskError::Op { kind :
        Tokenization, device : DeviceKind::Cpu, .. }))
    );
    assert_eq!(
        runner.closer.counters.snapshot().ops, vec![(DeviceClass::Cpu, OpClass::Pooling,
        1), (DeviceClass::Cpu, OpClass::L2Normalization, 1),]
    );
}
