use crate::d::bench_error::BenchError;
use crate::a::reference_cache::ReferenceCache;
use crate::c::workload::Workload;
#[cfg(test)]
use crate::g::judge_measurement::judge_measurement::tests::small_workload::small_workload;
use std::default::Default;
use std::ops::Deref;
use std::result::Result::Err;
use std::sync::Arc;

#[test]
fn reference_cache_computes_once_per_query_count() {
    let workload = small_workload();
    let cache = ReferenceCache::default();
    let first = cache.get(&workload, 2).unwrap();
    assert!(Arc::ptr_eq(& first, & cache.get(& workload, 2).unwrap()));
    assert_eq!(* first, workload.reference_scores(2).unwrap());
    assert!(! Arc::ptr_eq(& first, & cache.get(& workload, 3).unwrap()));
    assert!(matches!(cache.get(& workload, 7), Err(BenchError::TooManyQueries { .. })));
}
