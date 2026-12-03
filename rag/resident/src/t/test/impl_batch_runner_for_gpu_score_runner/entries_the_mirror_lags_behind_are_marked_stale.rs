use crate::a::d_type::DType;
use crate::a::dot_cpu::dotCpu;
use crate::a::lock::lock;
use crate::a::scoring::Scoring;
use crate::t::encode_vector::encode_vector;
use crate::t::impl_batch_runner_for_gpu_score_runner::tests::scored_hits_of::scored_hits_of;
use crate::t::impl_batch_runner_for_gpu_score_runner::tests::score_rig_fn::score_rig;
use crate::t::impl_batch_runner_for_gpu_score_runner::tests::similarity_step_of::similarity_step_of;
use crate::t::impl_batch_runner_for_gpu_score_runner::tests::unit_vector::unit_vector;
use crate::t::resident_fixtures::chunk_meta_for::chunk_meta_for;
use std::fs;

#[test]
fn entries_the_mirror_lags_behind_are_marked_stale() {
    let rig = score_rig("gpu-score-stale", 20, DType::F16);
    let query = rig.entries[3].1.clone();
    let score = |task_id: u64| {
        let (step, task) = similarity_step_of(Scoring::DotProduct, &query, task_id);
        rig.run_scoring(vec![step]);
        scored_hits_of(&task)
    };
    assert!(score(1).hits.iter().all(|hit| !hit.stale));

    *lock(&rig.runner.in_flight) += 1;
    let (changed, meta) = chunk_meta_for(3);
    let replacement = unit_vector(900, 384);
    let bytes = encode_vector(DType::F16, &replacement).unwrap();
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
    let _ = fs::remove_dir_all(&rig.dir);
}
