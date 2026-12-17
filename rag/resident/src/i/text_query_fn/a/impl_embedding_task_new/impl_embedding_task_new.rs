use crate::a::embedding_input::EmbeddingInput;
use crate::a::embedding_mode::EmbeddingMode;
use crate::d::embedding_task::EmbeddingTask;
use crate::a::extensions::Extensions;
use crate::a::model_id::ModelId;
use std::convert::Into;
use std::option::Option::None;
use crate::a::task_options::TaskOptions;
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
