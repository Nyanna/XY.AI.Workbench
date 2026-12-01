use crate::a::embedding_input::EmbeddingInput;
use crate::a::embedding_mode::EmbeddingMode;
use crate::d::embedding_task::EmbeddingTask;
use crate::a::extensions::Extensions;
use crate::a::model_id::ModelId;
use crate::a::precision::Precision;
use std::fmt;

impl fmt::Debug for EmbeddingTask {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("EmbeddingTask")
            .field("input", &self.input)
            .field("model", &self.model)
            .field("mode", &self.mode)
            .field("precision", &self.precision)
            .field("target", &self.target.is_some())
            .field("extensions", &self.extensions)
            .finish()
    }
}
