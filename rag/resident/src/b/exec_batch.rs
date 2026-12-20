use crate::a::batch::Batch;
use crate::a::row_span::RowSpan;
use std::option::Option;
use std::vec::Vec;
pub(crate) struct ExecBatch<P> {
    /// Seed first, then joined tasks in claim order.
    pub(crate) tasks: Vec<P>,
    /// `spans[i]` belongs to `tasks[i]`.
    pub(crate) spans: Vec<RowSpan>,
    /// `Some` for `BatchLimit::Tokens`; `Batch::positions()` index the concatenated rows.
    pub(crate) batches: Option<Vec<Batch>>,
}
impl<P> ExecBatch<P> {
    pub(crate) fn new(
        tasks: Vec<P>,
        spans: Vec<RowSpan>,
        batches: Option<Vec<Batch>>,
    ) -> Self {
        Self { tasks, spans, batches }
    }
}
