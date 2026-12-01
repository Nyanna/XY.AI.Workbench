use crate::a::backend_error_embedding::BackendErrorEmbedding;
use crate::e::impl_embedding_task_run::a::embedding_backend::EmbeddingBackend;
use crate::a::embedding_mode::EmbeddingMode;
use crate::a::extensions::Extensions;
#[cfg(test)]
use crate::m::impl_task_planner_for_planner::a::impl_planner_plan_task::a::with_model::a::impl_model_id_new::tests::mock_backend_embedding::MockBackendEmbedding;
use crate::a::model_id::ModelId;
use crate::a::precision::Precision;
use std::convert::Into;
use std::iter::Iterator;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;
use std::string::String;
use std::sync::atomic::Ordering;
use std::vec::Vec;

impl EmbeddingBackend for MockBackendEmbedding {
    fn embed(
        &self,
        _model: &ModelId,
        _mode: EmbeddingMode,
        _precision: Precision,
        texts: &[String],
        _extensions: &Extensions,
    ) -> Result<Vec<Vec<f32>>, BackendErrorEmbedding> {
        self.calls.fetch_add(1, Ordering::SeqCst);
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
