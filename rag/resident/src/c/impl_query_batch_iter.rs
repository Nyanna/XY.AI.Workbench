use crate::a::query::Query;
use crate::b::query_batch::QueryBatch;

impl QueryBatch {
    pub(crate) fn iter(&self) -> std::slice::Iter<'_, Query> {
        self.queries.iter()
    }
}
