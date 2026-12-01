use crate::a::multi_vector_schema::MultiVectorSchema;
use std::clone::Clone;
use std::cmp::Eq;
use std::cmp::PartialEq;

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum EncodingSchema {
    /// Prefix from `LoadedTokenizer::schema().prefix(mode)`.
    Prefix,
    MultiVector(MultiVectorSchema),
}
