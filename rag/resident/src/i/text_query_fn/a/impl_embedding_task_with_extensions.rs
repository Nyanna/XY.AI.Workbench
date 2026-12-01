use crate::d::embedding_task::EmbeddingTask;
use crate::a::extensions::Extensions;

impl EmbeddingTask {
    pub(crate) fn with_extensions(mut self, extensions: Extensions) -> Self {
        self.extensions = extensions;
        self
    }
}
