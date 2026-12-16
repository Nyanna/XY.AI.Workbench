use crate::f::batch_runner::BatchRunner;
use crate::e::cuda_backend::CudaBackend;
use crate::a::d_type_d::DTypeD;
use crate::a::device_class::DeviceClass;
use crate::b::device_counters::DeviceCounters;
use crate::a::device_kind::DeviceKind;
use crate::r::impl_resident_stats::b::device_stats::DeviceStats;
use crate::l::engine_step::EngineStep;
use crate::b::exec_batch::ExecBatch;
use crate::p::gpu_score_runner::GpuScoreRunner;
use crate::g::index_store::IndexStore;
use crate::e::lane::Lane;
use crate::a::launch::Launch;
use crate::r::impl_resident_stats::a::op_class::OpClass;
use crate::a::operation_kind::OperationKind;
use crate::d::ram_data::RamData;
use crate::c::resident_task::ResidentTask;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::load_gpu_encoder::a::impl_gpu_subengine_load_model::tests::score_rig::ScoreRig;
use crate::n::step_closer::StepCloser;
use crate::f::step_output::StepOutput;
use crate::f::task::Task;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::load_gpu_encoder::a::impl_gpu_subengine_load_model::tests::broken::broken;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::load_gpu_encoder::a::impl_gpu_subengine_load_model::tests::exec_batch_fn::exec_batch;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::load_gpu_encoder::a::impl_gpu_subengine_load_model::tests::gpu_lane_gpu_lane::gpu_laneGpuLane;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::load_gpu_encoder::a::impl_gpu_subengine_load_model::tests::on_the_cpu::on_the_cpu;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::load_gpu_encoder::a::impl_gpu_subengine_load_model::tests::score_rig_fn::score_rig;
use crate::p::similarity_step::similarity_step;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::load_gpu_encoder::a::impl_gpu_subengine_load_model::tests::task_output::task_output;
use crate::b::resident_task_error::ResidentTaskError::Op;
use std::fs::remove_dir_all;
use std::ops::Deref;
use std::option::Option::None;

#[test]
fn contract_errors_match_the_cpu_reference() {
    let rig = score_rig("gpu-score-contract", 5, DTypeD::F16);
    let (_backend, mut lane) = gpu_laneGpuLane();
    for case in 0..5 {
        let (step, task) = broken(case, 1);
        let mut batch = exec_batch(vec![step], None);
        rig.runner.run(&mut lane, &mut batch);
        let gpu = task_output(&task).expect_err("the step must fail");
        let (reference, _) = broken(case, 2);
        let cpu = similarity_step(&rig.store, &reference).expect_err("the reference must fail");
        if let Op { kind, device, .. } = &gpu {
            assert_eq!((*kind, *device), (OperationKind::Similarity, DeviceKind::Gpu), "case {case}");
        }
        assert_eq!(on_the_cpu(gpu), cpu, "case {case}");
    }
    assert!(rig.runner.closer.counters.snapshot().ops.is_empty());
    assert_eq!(*rig.runner.in_flight.lock().unwrap(), 0);
    let _ = remove_dir_all(&rig.dir);
}
