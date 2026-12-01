use crate::d::bench_error::BenchError;
use crate::a::hit_topk::HitTopk;
use crate::b::ram_source::RamSource;
use crate::c::range_scorer::RangeScorer;
use crate::a::segment_id::SegmentId;
use crate::c::top_k_error::TopKError;
use crate::c::workload::Workload;
use crate::a::workload_config::WorkloadConfig;
use crate::a::workspace::Workspace;
use std::result::Result::Ok;
use std::result::Result;
use std::vec::Vec;

impl Workload {
    pub(crate) fn reference_top_k(&self, n_queries: usize) -> Result<Vec<Vec<HitTopk>>, BenchError> {
        let scores = self.reference_scores(n_queries)?;
        let mut scorer = RangeScorer::new(n_queries, self.config.top_k);
        scorer.add_range(
            &self.source,
            self.segment(),
            Workspace::new(0, self.config.docs as u32),
            &scores,
        )?;
        Ok(scorer.into_results())
    }
}
