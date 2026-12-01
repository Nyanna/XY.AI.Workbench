use crate::b::query_batch::QueryBatch;

impl QueryBatch {
    pub(crate) fn dim(&self) -> u32 {
        self.dim
    }
}
