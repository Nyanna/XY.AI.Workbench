use crate::f::batch_runner::BatchRunner;
use crate::e::cuda_backend::CudaBackend;
use crate::a::d_type::DType;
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
#[cfg(test)]
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::impl_gpu_subengine_load_model::tests::score_rig::ScoreRig;
use crate::c::scored_hit_result::ScoredHitResult;
use crate::a::scoring::Scoring;
use crate::n::step_closer::StepCloser;
use crate::f::step_output::StepOutput;
use crate::f::task::Task;
#[cfg(test)]
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::impl_gpu_subengine_load_model::tests::exec_batch_fn::exec_batch;
#[cfg(test)]
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::impl_gpu_subengine_load_model::tests::gpu_lane_gpu_lane::gpu_laneGpuLane;
#[cfg(test)]
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::impl_gpu_subengine_load_model::tests::score_rig_fn::score_rig;
#[cfg(test)]
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::impl_gpu_subengine_load_model::tests::scored_hits_of::scored_hits_of;
#[cfg(test)]
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::impl_gpu_subengine_load_model::tests::similarity_step_of::similarity_step_of;
use std::fs;
use std::ops::Deref;
use std::option::Option::None;

#[test]
fn an_empty_index_scores_nothing() {
    let rig = score_rig("gpu-score-empty", 0, DType::F16);
    let (step, task) = similarity_step_of(Scoring::Cosine, &vec![0.5; 384], 1);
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
    let _ = fs::remove_dir_all(&rig.dir);
}
