use crate::a::query::Query;
use crate::b::query_batch::QueryBatch;
use std::option::Option;

impl QueryBatch {
    pub(crate) fn get(&self, i: usize) -> Option<&Query> {
        self.queries.get(i)
    }
}
