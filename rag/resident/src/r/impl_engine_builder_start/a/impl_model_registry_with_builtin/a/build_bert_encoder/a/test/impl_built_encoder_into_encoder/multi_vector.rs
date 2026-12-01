use crate::a::multi_vector_config::MultiVectorConfig;
use std::convert::Into;
use std::vec::Vec;

pub(crate) fn multi_vector(dimension: usize) -> MultiVectorConfig {
    MultiVectorConfig {
        max_query_len: 8,
        max_document_len: 16,
        query_marker: "[Q]".into(),
        document_marker: "[D]".into(),
        dimension,
        skiplist: Vec::new(),
    }
}
