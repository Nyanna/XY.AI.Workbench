use crate::a::query::Query;
use crate::b::query_batch::QueryBatch;
use std::option::Option;

impl QueryBatch {
    pub(crate) fn tokens(&self, i: usize) -> Option<usize> {
        self.get(i).map(Query::tokens)
    }
}
