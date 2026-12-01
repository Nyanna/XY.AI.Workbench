use crate::c::task_result::TaskResult;
use crate::f::similarity_report::SimilarityReport as RankedReport;
use std::clone::Clone;
use std::cmp::PartialEq;

/// Final result of a chain.
#[derive(Debug, Clone, PartialEq)]
pub(crate) enum CollectedResult {
    Task(TaskResult),
    Report(RankedReport),
}
