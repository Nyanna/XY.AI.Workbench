use crate::a::embedding_mode::EmbeddingMode;
use crate::c::task_result::TaskResult;
use crate::t::index_write_request::IndexWriteRequest;
use crate::t::resident_error::ResidentError;
use crate::t::resident_task::ResidentTask;
use crate::u::resident_core::ResidentCore;
use std::clone::Clone;
use std::option::Option;
use std::option::Option::Some;
use std::result::Result;
use std::string::String;
use std::vec::Vec;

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
        self.run(ResidentTask::Embed {
            texts,
            mode,
            model: self.model.clone(),
            target,
        })
    }
}

#[cfg(test)]
#[path = "test/impl_resident_core_embed.rs"]
mod tests;
