use crate::a::embedding_input::EmbeddingInput;
use crate::a::embedding_mode::EmbeddingMode;
use crate::d::embedding_task::EmbeddingTask;
use crate::a::model_id::ModelId;
use crate::a::precision::Precision;
use std::convert::Into;

pub(crate) fn task(input: impl Into<EmbeddingInput>) -> EmbeddingTask {
    EmbeddingTask::new(input, ModelId::new("m"), EmbeddingMode::Passage, Precision::F32)
}
