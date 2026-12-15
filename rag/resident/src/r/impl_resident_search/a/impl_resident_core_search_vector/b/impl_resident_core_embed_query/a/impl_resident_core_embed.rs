use crate::a::embedding_mode::EmbeddingMode;
use crate::a::index_id::IndexId;
use crate::g::index_store::IndexStore;
use crate::b::index_write_request::IndexWriteRequest;
use crate::a::model_id::ModelId;
use crate::p::resident_core::resident_core::ResidentCore;
use crate::a::resident_error::ResidentError;
use crate::c::resident_task::ResidentTask;
use crate::c::task_result::TaskResult;
use std::clone::Clone;
use std::option::Option::Some;
use std::option::Option;
use std::result::Result;
use std::string::String;
use std::vec::Vec;
use crate::c::resident_task::ResidentTask::Embed;

impl ResidentCore {
    /// Embeds `texts`; the result is `Embeddings` without `target`, else the written `EntryRefs`.
    /// `mode` selects the prefix the engine prepends.
    pub(crate) fn embed(
        &self,
        texts: Vec<String>,
        mode: EmbeddingMode,
        target: Option<IndexWriteRequest>,
    ) -> Result<TaskResult, ResidentError> {
        if let Some(request) = &target {
            self.store(&request.index.0)?;
        }
        self.run(Embed {
            texts,
            mode,
            model: self.model.clone(),
            target,
        })
    }
}
