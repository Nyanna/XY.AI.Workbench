use crate::c::assessment::Assessment;
use crate::d::bench_error::BenchError;
use crate::a::deviation_config::DeviationConfig;
use crate::c::deviation_outcome::DeviationOutcome;
use crate::e::measure_error::MeasureError;
use crate::a::reference_cache::ReferenceCache;
use crate::c::workload::Workload;
use crate::g::judge_measurement::judge_measurement::judgeMeasurement;
use crate::g::judge_measurement::a::outcome_of::outcome_of;
#[cfg(test)]
use crate::g::judge_measurement::judge_measurement::tests::small_workload::small_workload;
use std::default::Default;
use std::iter::Iterator;
use std::result::Result::Ok;

#[test]
fn judge_matches_workload_evaluate() {
    let workload = small_workload();
    let cache = ReferenceCache::default();
    let cfg = DeviationConfig::new(1e-3).unwrap();
    let mut candidate = workload.reference_scores(3).unwrap();
    for (i, s) in candidate.iter_mut().enumerate() {
        *s += (i % 7) as f32 * 1e-3;
    }
    let assessment = workload.evaluate(3, Ok(&candidate), &cfg).unwrap();
    assert_eq!(
        judgeMeasurement(& workload, & cache, & cfg, 3, Ok(& candidate)).unwrap(),
        outcome_of(assessment)
    );
}
