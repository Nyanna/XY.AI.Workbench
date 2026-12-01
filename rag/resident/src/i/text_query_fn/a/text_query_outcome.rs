use crate::f::similarity_report::SimilarityReport;
use crate::f::task::Task;
use std::option::Option;

pub(crate) struct TextQueryOutcome<D, T, E> {
    pub(crate) embedding: Task<D, T, E>,
    pub(crate) similarity: Task<D, T, E>,
    pub(crate) rerank: Option<Task<D, T, E>>,
    /// Report of the rerank task if one ran, otherwise of the similarity task.
    pub(crate) report: SimilarityReport,
}
