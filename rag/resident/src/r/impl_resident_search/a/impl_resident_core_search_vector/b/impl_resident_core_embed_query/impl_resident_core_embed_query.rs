use crate::a::embedding_mode::EmbeddingMode;
use crate::b::index_write_request::IndexWriteRequest;
use crate::p::resident_core::resident_core::ResidentCore;
use crate::a::resident_error::ResidentError;
use crate::c::task_result::TaskResult;
use std::borrow::ToOwned;
use std::ops::Index;
use std::option::Option::None;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;
use std::vec::Vec;
use crate::a::embedding_mode::EmbeddingMode::Query;
use crate::a::resident_error::ResidentError::Task;
use crate::c::task_result::TaskResult::Embeddings;

impl ResidentCore {
    pub(crate) fn embed_query(&self, query_text: &str) -> Result<Vec<f32>, ResidentError> {
        match self.embed(vec![query_text.to_owned()], Query, None)? {
            Embeddings(mut rows) if rows.len() == 1 && rows[0].len() == self.dimension => {
                Ok(rows.swap_remove(0))
            }
            _ => Err(Task(format!(
                "a query embedding must yield exactly one vector of dimension {}",
                self.dimension,
            ))),
        }
    }
}
