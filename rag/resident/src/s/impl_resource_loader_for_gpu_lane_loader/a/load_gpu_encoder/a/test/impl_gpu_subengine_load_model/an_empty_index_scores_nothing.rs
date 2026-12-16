use crate::f::batch_runner::BatchRunner;
use crate::e::cuda_backend::CudaBackend;
use crate::a::d_type_d::DTypeD;
use crate::a::device_class::DeviceClass;
use crate::b::device_counters::DeviceCounters;
use crate::r::impl_resident_stats::b::device_stats::DeviceStats;
use crate::l::engine_step::EngineStep;
use crate::b::exec_batch::ExecBatch;
use crate::p::gpu_score_runner::GpuScoreRunner;
use crate::b::hit_result::HitResult;
use crate::e::lane::Lane;
use crate::a::launch::Launch;
use crate::r::impl_resident_stats::a::op_class::OpClass;
use crate::c::resident_task::ResidentTask;
use crate::b::resident_task_error::ResidentTaskError;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::load_gpu_encoder::a::impl_gpu_subengine_load_model::tests::score_rig::ScoreRig;
use crate::c::scored_hit_result::ScoredHitResult;
use crate::n::step_closer::StepCloser;
use crate::f::step_output::StepOutput;
use crate::f::task::Task;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::load_gpu_encoder::a::impl_gpu_subengine_load_model::tests::exec_batch_fn::exec_batch;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::load_gpu_encoder::a::impl_gpu_subengine_load_model::tests::gpu_lane_gpu_lane::gpu_laneGpuLane;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::load_gpu_encoder::a::impl_gpu_subengine_load_model::tests::score_rig_fn::score_rig;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::load_gpu_encoder::a::impl_gpu_subengine_load_model::tests::scored_hits_of::scored_hits_of;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::load_gpu_encoder::a::impl_gpu_subengine_load_model::tests::similarity_step_of::similarity_step_of;
use crate::a::scoring::Scoring::Cosine;
use std::fs::remove_dir_all;
use std::ops::Deref;
use std::option::Option::None;

#[test]
fn an_empty_index_scores_nothing() {
    let rig = score_rig("gpu-score-empty", 0, DTypeD::F16);
    let (step, task) = similarity_step_of(Cosine, &vec![0.5; 384], 1);
    let (_backend, mut lane) = gpu_laneGpuLane();
    let mut batch = exec_batch(vec![step], None);
    assert_eq!(rig.runner.run(&mut lane, &mut batch), Launch::Finished);
    let result = scored_hits_of(&task);
    assert_eq!((result.scored_count, result.dropped_count, result.hits.len()), (0, 0, 0));
    assert_eq!(
        rig.runner.closer.counters.snapshot().ops,
        vec![(DeviceClass::Gpu(0), OpClass::Similarity, 1)]
    );
    assert_eq!(*rig.runner.in_flight.lock().unwrap(), 0);
    let _ = remove_dir_all(&rig.dir);
}
