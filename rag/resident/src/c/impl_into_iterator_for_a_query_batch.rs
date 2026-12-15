use crate::a::query::Query;
use crate::b::query_batch::QueryBatch;
use std::iter::IntoIterator;
use std::slice::Iter;

impl<'a> IntoIterator for &'a QueryBatch {
    type IntoIter = Iter<'a, Query>;

    type Item = &'a Query;

    fn into_iter(self) -> Self::IntoIter {
        self.queries.iter()
    }
}
