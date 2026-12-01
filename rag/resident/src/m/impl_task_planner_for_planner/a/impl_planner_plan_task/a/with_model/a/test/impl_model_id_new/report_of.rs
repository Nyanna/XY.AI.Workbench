use crate::a::entry_id::EntryId;
use crate::a::index_id::IndexId;
use crate::c::metrics::Metrics;
use crate::b::report_hit::ReportHit;
use crate::e::similarity_params::SimilarityParams;
use crate::f::similarity_report::SimilarityReport;
use crate::a::task_id::TaskId;
use std::iter::Iterator;
use std::option::Option::None;

pub(crate) fn report_of(ids: &[u64]) -> SimilarityReport {
    SimilarityReport {
        task_id: TaskId(1),
        params: SimilarityParams::new(IndexId::new("7")).with_top_k(3),
        candidate_count: ids.len(),
        dropped_count: 0,
        stale_count: 0,
        hits: ids
            .iter()
            .map(|&id| ReportHit {
                entry_id: EntryId(id),
                score: 1.0,
                stale: false,
                source_link: None,
            })
            .collect(),
        metrics: None,
    }
}
