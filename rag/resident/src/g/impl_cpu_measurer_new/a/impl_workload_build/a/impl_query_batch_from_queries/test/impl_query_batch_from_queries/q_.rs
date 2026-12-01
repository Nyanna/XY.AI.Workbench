use crate::a::query::Query;
use crate::a::shape_error::ShapeError;

pub(crate) fn q(dim: u32, tokens: usize) -> Query {
    Query::new(dim, vec![1.0; dim as usize * tokens]).unwrap()
}
