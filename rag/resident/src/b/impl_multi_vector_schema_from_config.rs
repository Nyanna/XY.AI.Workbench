use crate::a::multi_vector_config::MultiVectorConfig;
use crate::a::multi_vector_schema::MultiVectorSchema;
use std::clone::Clone;

impl MultiVectorSchema {
    /// Copies markers and lengths unchanged from the descriptor config.
    pub(crate) fn from_config(cfg: &MultiVectorConfig, mask_token_id: u32) -> Self {
        Self {
            query_marker: cfg.query_marker.clone(),
            document_marker: cfg.document_marker.clone(),
            max_query_len: cfg.max_query_len,
            max_document_len: cfg.max_document_len,
            mask_token_id,
        }
    }
}

#[cfg(test)]
#[path = "test/impl_multi_vector_schema_from_config.rs"]
mod tests;
