use crate::a::query::Query;
use crate::b::query_batch::QueryBatch;

impl QueryBatch {
    pub(crate) fn len(&self) -> usize {
        self.queries.len()
    }
}
