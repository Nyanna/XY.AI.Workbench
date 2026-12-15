use crate::s::impl_resource_loader_for_gpu_lane_loader::a::impl_gpu_subengine_load_model::tests::copied::COPIED;
use crate::a::d_type::DTypeD;
use crate::a::device_class::DeviceClass;
use crate::b::device_counters::DeviceCounters;
use crate::r::impl_resident_stats::b::device_stats::DeviceStats;
use crate::l::engine_step::EngineStep;
use crate::a::entry_id::EntryId;
use crate::p::gpu_score_runner::GpuScoreRunner;
use crate::b::hit_result::HitResult;
use crate::g::index_store::IndexStore;
use crate::r::impl_resident_stats::a::op_class::OpClass;
use crate::e::pending_score::PendingScore;
use crate::d::ram_data::RamData;
use crate::c::resident_task::ResidentTask;
use crate::b::resident_task_error::ResidentTaskError;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::impl_gpu_subengine_load_model::tests::score_rig::ScoreRig;
use crate::c::scored_hit_result::ScoredHitResult;
use crate::a::scoring::Scoring;
use crate::n::step_closer::StepCloser;
use crate::f::step_output::StepOutput;
use crate::f::task::Task;
use crate::a::task_id::TaskId;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::impl_gpu_subengine_load_model::tests::score_rig_fn::score_rig;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::impl_gpu_subengine_load_model::tests::scored_hits_of::scored_hits_of;
use crate::r::impl_batch_runner_for_score_runner::a::similarity_step::similarity_step::similarity_step;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::impl_gpu_subengine_load_model::tests::similarity_step_of::similarity_step_of;
use std::clone::Clone;
use std::cmp::PartialEq;
use std::fs;
use std::iter::IntoIterator;
use std::iter::Iterator;
use std::ops::Deref;
use std::ops::Index;
use std::ops::Sub;
use std::result::Result::Ok;
use std::vec::Vec;
use crate::a::scoring::Scoring::Cosine;
use crate::a::scoring::Scoring::DotProduct;
use crate::a::scoring::Scoring::NegEuclidean;
use crate::d::ram_data::RamData::HitList;
use std::fs::remove_dir_all;

pub(crate) fn matches_the_cpu_reference(dtype: DTypeD, tag: &str) {
    let rig = score_rig(tag, 100, dtype);
    let query = rig.entries[COPIED].1.clone();
    let scorings = [Cosine, DotProduct, NegEuclidean];
    for (n, scoring) in scorings.into_iter().enumerate() {
        let (step, task) = similarity_step_of(scoring, &query, n as u64 + 1);
        rig.run_scoring(vec![step]);
        let gpu = scored_hits_of(&task);
        let (reference, _) = similarity_step_of(scoring, &query, 100);
        let Ok(HitList(cpu)) = similarity_step(&rig.store, &reference) else {
            panic!("the CPU reference must succeed");
        };
        assert_eq!((gpu.scored_count, gpu.dropped_count), (100, 0), "{scoring:?}");
        assert!(gpu.hits.iter().all(| hit | ! hit.stale), "{scoring:?}");
        let gpu_ids: Vec<_> = gpu.hits.iter().map(|hit| hit.id).collect();
        let cpu_ids: Vec<_> = cpu.iter().map(|(id, _)| *id).collect();
        assert_eq!(gpu_ids, cpu_ids, "{scoring:?} ranks like the CPU reference");
        for (hit, (_, expected)) in gpu.hits.iter().zip(&cpu) {
            assert!(
                (hit.score - expected).abs() < 2e-3, "{scoring:?}: {} vs {expected}", hit
                .score
            );
        }
        assert_eq!(gpu.hits[0].id, rig.entries[COPIED].0, "{scoring:?}");
        let best = if scoring == NegEuclidean { 0.0 } else { 1.0 };
        assert!(
            (gpu.hits[0].score - best).abs() < 2e-3, "{scoring:?}: {}", gpu.hits[0].score
        );
    }
    assert_eq!(
        rig.runner.closer.counters.snapshot().ops, vec![(DeviceClass::Gpu(0),
        OpClass::Similarity, 3)]
    );
    assert!(rig.runner.pending.lock().unwrap().is_empty());
    assert_eq!(* rig.runner.in_flight.lock().unwrap(), 0);
    let _ = remove_dir_all(&rig.dir);
}
