use crate::c::embedding_target::EmbeddingTarget;
use crate::d::embedding_task::EmbeddingTask;
use std::option::Option::Some;
use std::sync::Arc;

impl EmbeddingTask {
    pub(crate) fn with_target(mut self, target: Arc<dyn EmbeddingTarget>) -> Self {
        self.target = Some(target);
        self
    }
}
