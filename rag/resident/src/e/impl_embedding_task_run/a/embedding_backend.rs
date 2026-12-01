use crate::a::backend_error_embedding::BackendErrorEmbedding;
use crate::a::embedding_mode::EmbeddingMode;
use crate::a::extensions::Extensions;
use crate::a::model_id::ModelId;
use crate::a::precision::Precision;
use std::marker::Send;
use std::marker::Sync;
use std::result::Result;
use std::string::String;
use std::vec::Vec;

pub(crate) trait EmbeddingBackend: Send + Sync {
    fn embed(
        &self,
        model: &ModelId,
        mode: EmbeddingMode,
        precision: Precision,
        texts: &[String],
        extensions: &Extensions,
    ) -> Result<Vec<Vec<f32>>, BackendErrorEmbedding>;
}
