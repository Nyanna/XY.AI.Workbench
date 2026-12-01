use crate::c::metrics::Metrics;
use crate::b::report_hit::ReportHit;
use crate::e::similarity_params::SimilarityParams;
use crate::a::task_id::TaskId;
use std::clone::Clone;
use std::cmp::PartialEq;
use std::option::Option;
use std::vec::Vec;

#[derive(Debug, Clone, PartialEq)]
pub(crate) struct SimilarityReport {
    pub(crate) task_id: TaskId,
    pub(crate) params: SimilarityParams,
    pub(crate) candidate_count: usize,
    pub(crate) dropped_count: usize,
    pub(crate) stale_count: usize,
    pub(crate) hits: Vec<ReportHit>,
    pub(crate) metrics: Option<Metrics>,
}

#[cfg(test)]
#[path = "test/similarity_report.rs"]
mod tests;
