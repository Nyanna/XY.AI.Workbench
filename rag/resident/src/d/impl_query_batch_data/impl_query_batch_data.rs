use crate::a::query::Query;
use crate::b::query_batch::QueryBatch;
use std::option::Option;

impl QueryBatch {
    pub(crate) fn data(&self, i: usize) -> Option<&[f32]> {
        self.get(i).map(Query::data)
    }
}
