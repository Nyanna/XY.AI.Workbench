use crate::d::bench_error::BenchError;
use crate::a::reference_cache::ReferenceCache;
use crate::c::workload::Workload;
use crate::a::lock::lock;
use std::clone::Clone;
use std::option::Option::Some;
use std::result::Result::Ok;
use std::result::Result;
use std::sync::Arc;
use std::vec::Vec;

impl ReferenceCache {
    pub(crate) fn get(&self, workload: &Workload, n: usize) -> Result<Arc<Vec<f32>>, BenchError> {
        let cached = lock(&self.scores).get(&n).cloned();
        if let Some(reference) = cached {
            return Ok(reference);
        }
        let reference = Arc::new(workload.reference_scores(n)?);
        lock(&self.scores).insert(n, Arc::clone(&reference));
        Ok(reference)
    }
}
