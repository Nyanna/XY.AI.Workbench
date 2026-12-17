use crate::a::embedding_input::EmbeddingInput;
use crate::a::embedding_mode::EmbeddingMode;
use crate::d::embedding_task::EmbeddingTask;
use crate::a::extensions::Extensions;
use crate::a::model_id::ModelId;
use crate::a::precision::Precision;
use crate::b::task_options::TaskOptions;
use std::convert::Into;
use std::default::Default;
use std::option::Option::None;

impl EmbeddingTask {
    pub(crate) fn new(
        input: impl Into<EmbeddingInput>,
        model: ModelId,
        mode: EmbeddingMode,
    ) -> Self {
        Self {
            input: input.into(),
            model,
            mode,
            target: None,
            precision: TaskOptions::default().precision,
            extensions: Extensions::new(),
        }
    }
}
