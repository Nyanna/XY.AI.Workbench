use crate::a::embedding_mode::EmbeddingMode;
use crate::a::index_id::IndexId;
use crate::g::index_store::IndexStore;
use crate::b::index_write_request::IndexWriteRequest;
use crate::a::model_id::ModelId;
use crate::a::precision::Precision;
use crate::p::resident_core::resident_core::ResidentCore;
use crate::a::resident_error::ResidentError;
use crate::c::task_result::TaskResult;
use crate::c::resident_task::ResidentTask::Embed;
use std::clone::Clone;
use std::option::Option::Some;
use std::option::Option;
use std::result::Result;
use std::string::String;
use std::vec::Vec;
use crate::a::task_result_kind::TaskResultKind;
use crate::g::resident_task_handle::ResidentTaskHandle;
impl ResidentCore {
    pub(crate) fn embed(
        &self,
        texts: Vec<String>,
        mode: EmbeddingMode,
        target: Option<IndexWriteRequest>,
        precision: Precision,
    ) -> Result<TaskResult, ResidentError> {
        if let Some(request) = &target {
            self.store(&request.index.0)?;
        }
        self.run(Embed {
            texts,
            mode,
            model: self.model.clone(),
            target,
            precision,
        })
    }
    /// Enqueues an untargeted embedding task and returns without waiting for it.
    pub(crate) fn submit_embed(
        &self,
        texts: Vec<String>,
        mode: EmbeddingMode,
        precision: Precision,
    ) -> Result<(TaskResultKind, ResidentTaskHandle), ResidentError> {
        self.enqueue(Embed {
            texts,
            mode,
            model: self.model.clone(),
            target: None,
            precision,
        })
    }
}
