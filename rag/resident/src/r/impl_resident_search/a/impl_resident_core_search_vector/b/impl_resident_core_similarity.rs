use crate::b::hit_result::HitResult;
use crate::a::index_id::IndexId;
use crate::g::index_store::IndexStore;
use crate::a::model_id::ModelId;
use crate::a::precision::Precision;
use crate::p::resident_core::resident_core::ResidentCore;
use crate::a::resident_error::ResidentError;
use crate::a::resident_error::ResidentError::Task;
use crate::c::resident_task::ResidentTask::Search;
use crate::a::scoring::Scoring::Cosine;
use crate::c::task_result::TaskResult::Hits;
use std::clone::Clone;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;
use std::string::ToString;
use std::vec::Vec;
use crate::a::resident_error::ResidentError::Index;
impl ResidentCore {
    /// The global `top_k` entries of `index` closest to `vector` by cosine.
    pub(crate) fn similarity(
        &self,
        vector: Vec<f32>,
        index: &str,
        top_k: usize,
        precision: Precision,
    ) -> Result<Vec<HitResult>, ResidentError> {
        let index = IndexId(index.to_owned());
        if self.engine.index(&index).is_none() {
            return Err(Index(format!("index {index} is not open")));
        }
        let task = Search {
            query: vector,
            index,
            model: self.model.clone(),
            top_k,
            scoring: Cosine,
            precision,
        };
        match self.run(task)? {
            Hits(hits) => Ok(hits),
            _ => Err(Task("a search must yield hits".to_string())),
        }
    }
}
