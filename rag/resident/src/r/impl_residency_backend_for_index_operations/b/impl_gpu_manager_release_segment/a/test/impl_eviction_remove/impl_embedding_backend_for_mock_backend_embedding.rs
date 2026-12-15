use crate::a::backend_error_embedding::BackendErrorEmbedding;
use crate::e::impl_embedding_task_run::a::embedding_backend::EmbeddingBackend;
use crate::a::embedding_mode::EmbeddingMode;
use crate::a::extensions::Extensions;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::mock_backend_embedding::MockBackendEmbedding;
use crate::a::model_id::ModelId;
use std::convert::Into;
use std::iter::Iterator;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;
use std::string::String;
use std::sync::atomic::Ordering::SeqCst;
use std::vec::Vec;

impl EmbeddingBackend for MockBackendEmbedding {
    fn embed(
        &self,
        _model: &ModelId,
        _mode: EmbeddingMode,
        texts: &[String],
        _extensions: &Extensions,
    ) -> Result<Vec<Vec<f32>>, BackendErrorEmbedding> {
        self.calls.fetch_add(1, SeqCst);
        if self.fail {
            return Err(BackendErrorEmbedding("boom".into()));
        }
        let mut out: Vec<Vec<f32>> = texts
            .iter()
            .map(|t| vec![t.len() as f32, 1.0])
            .collect();
        if self.wrong_count {
            out.pop();
        }
        Ok(out)
    }
}
