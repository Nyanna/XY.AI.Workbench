use crate::a::d_type::DType;
use crate::a::scoring::Scoring;
use crate::d::ram_data::RamData;
use crate::t::device_class::DeviceClass;
use crate::t::impl_batch_runner_for_gpu_score_runner::tests::scored_hits_of::scored_hits_of;
use crate::t::impl_batch_runner_for_gpu_score_runner::tests::score_rig_fn::score_rig;
use crate::t::impl_batch_runner_for_gpu_score_runner::tests::similarity_step_of::similarity_step_of;
use crate::t::op_class::OpClass;
use crate::t::similarity_step::similarity_step;
use std::fs;
const COPIED: usize = 37;
fn matches_the_cpu_reference(dtype: DType, tag: &str) {
    let rig = score_rig(tag, 100, dtype);
    let query = rig.entries[COPIED].1.clone();
    let scorings = [Scoring::Cosine, Scoring::DotProduct, Scoring::NegEuclidean];
    for (n, scoring) in scorings.into_iter().enumerate() {
        let (step, task) = similarity_step_of(scoring, &query, n as u64 + 1);
        rig.run_scoring(vec![step]);
        let gpu = scored_hits_of(&task);
        let (reference, _) = similarity_step_of(scoring, &query, 100);
        let Ok(RamData::HitList(cpu)) = similarity_step(&rig.store, &reference) else {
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
        let best = if scoring == Scoring::NegEuclidean { 0.0 } else { 1.0 };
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
    let _ = fs::remove_dir_all(&rig.dir);
}
#[test]
fn a_copy_of_an_entry_ranks_first_in_an_f16_mirror() {
    matches_the_cpu_reference(DType::F16, "gpu-score-f16");
}
