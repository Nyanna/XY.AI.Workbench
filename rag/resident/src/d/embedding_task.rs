use crate::a::embedding_input::EmbeddingInput;
use crate::a::embedding_mode::EmbeddingMode;
use crate::c::embedding_target::EmbeddingTarget;
use crate::a::extensions::Extensions;
use crate::a::model_id::ModelId;
use crate::a::precision::Precision;
use std::clone::Clone;
use std::option::Option;
use std::sync::Arc;

#[derive(Clone)]
pub(crate) struct EmbeddingTask {
    pub(crate) input: EmbeddingInput,
    pub(crate) model: ModelId,
    pub(crate) mode: EmbeddingMode,
    pub(crate) precision: Precision,
    pub(crate) target: Option<Arc<dyn EmbeddingTarget>>,
    pub(crate) extensions: Extensions,
}

#[cfg(test)]
#[path = "test/embedding_task.rs"]
mod tests;
