use crate::a::query::Query;
use crate::b::query_batch::QueryBatch;

impl QueryBatch {
    pub(crate) fn is_empty(&self) -> bool {
        self.queries.is_empty()
    }
}
