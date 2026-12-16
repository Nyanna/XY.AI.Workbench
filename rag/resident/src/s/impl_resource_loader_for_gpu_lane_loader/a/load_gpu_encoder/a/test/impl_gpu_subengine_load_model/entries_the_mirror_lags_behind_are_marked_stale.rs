use crate::a::chunk_meta::ChunkMeta;
use crate::a::d_type_d::DTypeD;
use crate::l::engine_step::EngineStep;
use crate::a::entry_id::EntryId;
use crate::p::gpu_score_runner::GpuScoreRunner;
use crate::b::hit_result::HitResult;
use crate::g::index_store::IndexStore;
use crate::a::resident_error::ResidentError;
use crate::c::resident_task::ResidentTask;
use crate::b::resident_task_error::ResidentTaskError;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::load_gpu_encoder::a::impl_gpu_subengine_load_model::tests::score_rig::ScoreRig;
use crate::c::scored_hit_result::ScoredHitResult;
use crate::a::stamp::Stamp;
use crate::f::step_output::StepOutput;
use crate::f::task::Task;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::load_gpu_encoder::a::impl_gpu_subengine_load_model::tests::chunk_meta_for::chunk_meta_for;
use crate::a::dot_cpu::dotCpu;
use crate::n::index_write_step::a::encode_vector::encode_vector;
use crate::a::lock::lock;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::load_gpu_encoder::a::impl_gpu_subengine_load_model::tests::score_rig_fn::score_rig;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::load_gpu_encoder::a::impl_gpu_subengine_load_model::tests::scored_hits_of::scored_hits_of;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::load_gpu_encoder::a::impl_gpu_subengine_load_model::tests::similarity_step_of::similarity_step_of;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::load_gpu_encoder::a::impl_gpu_subengine_load_model::tests::unit_vector::unit_vector;
use crate::a::scoring::Scoring::DotProduct;
use std::clone::Clone;
use std::cmp::PartialEq;
use std::fs::remove_dir_all;
use std::iter::Iterator;
use std::ops::DerefMut;
use std::ops::Fn;
use std::ops::Index;
use std::vec::Vec;

#[test]
fn entries_the_mirror_lags_behind_are_marked_stale() {
    let rig = score_rig("gpu-score-stale", 20, DTypeD::F16);
    let query = rig.entries[3].1.clone();
    let score = |task_id: u64| {
        let (step, task) = similarity_step_of(DotProduct, &query, task_id);
        rig.run_scoring(vec![step]);
        scored_hits_of(&task)
    };
    assert!(score(1).hits.iter().all(|hit| !hit.stale));

    *lock(&rig.runner.in_flight) += 1;
    let (changed, meta) = chunk_meta_for(3);
    let replacement = unit_vector(900, 384);
    let bytes = encode_vector(DTypeD::F16, &replacement).unwrap();
    rig.store.upsert(changed, &bytes, &meta).unwrap();
    let lagging = score(2);
    let stale: Vec<_> = lagging.hits.iter().filter(|hit| hit.stale).map(|hit| hit.id).collect();
    assert_eq!(stale, vec![changed], "only the rewritten entry lags behind");
    let held = lagging.hits.iter().find(|hit| hit.id == changed).unwrap();
    assert!((held.score - 1.0).abs() < 2e-3, "the slot still holds the old vector");

    *lock(&rig.runner.in_flight) -= 1;
    let fresh = score(3);
    assert!(fresh.hits.iter().all(|hit| !hit.stale), "the mirror caught up between launches");
    let current = fresh.hits.iter().find(|hit| hit.id == changed).unwrap();
    assert!((current.score - dotCpu(&query, &replacement)).abs() < 2e-3);
    assert_eq!((fresh.scored_count, fresh.dropped_count), (20, 0));
    let _ = remove_dir_all(&rig.dir);
}
