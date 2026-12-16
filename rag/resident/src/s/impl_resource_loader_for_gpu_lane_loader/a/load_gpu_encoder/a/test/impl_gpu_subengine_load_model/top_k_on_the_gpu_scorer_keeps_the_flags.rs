use crate::f::batch_runner::BatchRunner;
use crate::e::cuda_backend::CudaBackend;
use crate::a::d_type_d::DTypeD;
use crate::a::device_class::DeviceClass;
use crate::b::device_counters::DeviceCounters;
use crate::r::impl_resident_stats::b::device_stats::DeviceStats;
use crate::l::engine_step::EngineStep;
use crate::a::entry_id::EntryId;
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
use crate::f::task::Task;
use crate::a::task_id::TaskId;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::load_gpu_encoder::a::impl_gpu_subengine_load_model::tests::exec_batch_fn::exec_batch;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::load_gpu_encoder::a::impl_gpu_subengine_load_model::tests::gpu_lane_gpu_lane::gpu_laneGpuLane;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::load_gpu_encoder::a::impl_gpu_subengine_load_model::tests::hit_top::hitTop;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::load_gpu_encoder::a::impl_gpu_subengine_load_model::tests::score_rig_fn::score_rig;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::load_gpu_encoder::a::impl_gpu_subengine_load_model::tests::search_task::search_task;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::load_gpu_encoder::a::impl_gpu_subengine_load_model::tests::single_step::single_step;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::load_gpu_encoder::a::impl_gpu_subengine_load_model::tests::task_output::task_output;
use crate::g::chain_input::ChainInput::Data;
use crate::a::operation_kind::OperationKind::TopK;
use crate::d::ram_data::RamData::HitList;
use crate::d::ram_data::RamData::ScoredHitResult as RamDataScoredHitResult;
use crate::f::step_output::StepOutput::Ram;
use std::fs::remove_dir_all;
use std::iter::Iterator;
use std::option::Option::None;
use std::result::Result::Ok;
use std::vec::Vec;

#[test]
fn top_k_on_the_gpu_scorer_keeps_the_flags() {
    let rig = score_rig("gpu-score-top-k", 3, DTypeD::F16);
    let scored = ScoredHitResult {
        scored_count: 5,
        dropped_count: 2,
        hits: vec![hitTop(4, 0.1, true), hitTop(1, 0.9, false), hitTop(3, 0.7, true), hitTop(2, 0.8, false)],
    };
    let plain = vec![(EntryId(4), 0.1), (EntryId(1), 0.9), (EntryId(3), 0.7)];
    let (flagged, flagged_task) = single_step(
        &search_task(3),
        TaskId(1),
        TopK,
        Data(Ram(RamDataScoredHitResult(scored))),
    );
    let (listed, listed_task) = single_step(
        &search_task(2),
        TaskId(2),
        TopK,
        Data(Ram(HitList(plain))),
    );
    let (_backend, mut lane) = gpu_laneGpuLane();
    let mut batch = exec_batch(vec![flagged, listed], None);
    assert_eq!(rig.runner.run(&mut lane, &mut batch), Launch::Finished);
    let Ok(RamDataScoredHitResult(kept)) = task_output(&flagged_task) else {
        panic!("TopK of a scored hit result stays a scored hit result");
    };
    assert_eq!((kept.scored_count, kept.dropped_count), (5, 2));
    let kept: Vec<_> = kept.hits.iter().map(|h| (h.id, h.score, h.stale)).collect();
    assert_eq!(
        kept,
        vec![(EntryId(1), 0.9, false), (EntryId(2), 0.8, false), (EntryId(3), 0.7, true)]
    );
    assert_eq!(
        task_output(&listed_task),
        Ok(HitList(vec![(EntryId(1), 0.9), (EntryId(3), 0.7)]))
    );
    assert_eq!(
        rig.runner.closer.counters.snapshot().ops,
        vec![(DeviceClass::Gpu(0), OpClass::TopK, 2)]
    );
    let _ = remove_dir_all(&rig.dir);
}
