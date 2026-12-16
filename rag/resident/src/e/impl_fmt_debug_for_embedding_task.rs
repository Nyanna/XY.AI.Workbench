use std::fmt::Debug;
use std::fmt::Formatter;
use std::fmt::Result;
use crate::a::embedding_input::EmbeddingInput;
use crate::a::embedding_mode::EmbeddingMode;
use crate::d::embedding_task::EmbeddingTask;
use crate::a::extensions::Extensions;
use crate::a::model_id::ModelId;
use std::fmt;

impl Debug for EmbeddingTask {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        f.debug_struct("EmbeddingTask")
            .field("input", &self.input)
            .field("model", &self.model)
            .field("mode", &self.mode)
            .field("target", &self.target.is_some())
            .field("extensions", &self.extensions)
            .finish()
    }
}
