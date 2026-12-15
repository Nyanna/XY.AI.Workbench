use crate::a::backend_error_embedding::BackendErrorEmbedding;
use crate::e::impl_embedding_task_run::a::embedding_backend::EmbeddingBackend;
use crate::b::embedding_error::EmbeddingError;
use crate::a::embedding_input::EmbeddingInput;
use crate::a::embedding_mode::EmbeddingMode;
use crate::c::embedding_target::EmbeddingTarget;
use crate::d::embedding_task::EmbeddingTask;
use crate::a::entry_id::EntryId;
use crate::b::entry_metadata::EntryMetadata;
use crate::a::extensions::Extensions;
use crate::a::model_id::ModelId;
use crate::a::target_error::TargetError;
use crate::c::task_result::TaskResult;
use std::clone::Clone;
use std::iter::Iterator;
use std::option::Option::None;
use std::option::Option::Some;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;
use std::vec::Vec;
use crate::b::embedding_error::EmbeddingError::Backend;
use crate::b::embedding_error::EmbeddingError::CountMismatch;
use crate::b::embedding_error::EmbeddingError::Target;
use crate::c::task_result::TaskResult::Embeddings;
use crate::c::task_result::TaskResult::EntryRefs;

impl EmbeddingTask {
    pub(crate) fn run(
        &self,
        backend: &dyn EmbeddingBackend,
    ) -> Result<TaskResult, EmbeddingError> {
        let texts = self.input.texts();
        if texts.is_empty() {
            return Ok(
                match self.target {
                    Some(_) => EntryRefs(Vec::new()),
                    None => Embeddings(Vec::new()),
                },
            );
        }
        let vectors = backend
            .embed(&self.model, self.mode, texts, &self.extensions)
            .map_err(Backend)?;
        if vectors.len() != texts.len() {
            return Err(CountMismatch {
                expected: texts.len(),
                got: vectors.len(),
            });
        }
        let Some(target) = &self.target else {
            return Ok(Embeddings(vectors));
        };
        let expected = vectors.len();
        let metadata = texts
            .iter()
            .map(|t| EntryMetadata {
                text: t.clone(),
                model: self.model.clone(),
                mode: self.mode,
            })
            .collect();
        let ids = target
            .write(vectors, metadata, &self.extensions)
            .map_err(Target)?;
        if ids.len() != expected {
            return Err(CountMismatch {
                expected,
                got: ids.len(),
            });
        }
        Ok(EntryRefs(ids))
    }
}
