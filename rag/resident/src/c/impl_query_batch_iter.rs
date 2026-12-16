use crate::a::query::Query;
use crate::b::query_batch::QueryBatch;
use std::slice::Iter;

impl QueryBatch {
    pub(crate) fn iter(&self) -> Iter<'_, Query> {
        self.queries.iter()
    }
}
