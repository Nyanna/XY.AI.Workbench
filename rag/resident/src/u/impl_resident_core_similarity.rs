use crate::a::precision::Precision;
use crate::a::scoring::Scoring;
use crate::b::hit_result::HitResult;
use crate::c::task_result::TaskResult;
use crate::t::resident_error::ResidentError;
use crate::t::resident_task::ResidentTask;
use crate::u::resident_core::ResidentCore;
use std::clone::Clone;
use std::result::Result;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::vec::Vec;

impl ResidentCore {
    /// The `top_k` entries of `index` closest to `vector` by cosine, in rank order.
    pub(crate) fn similarity(
        &self,
        vector: Vec<f32>,
        index: &str,
        top_k: usize,
        precision: Precision,
    ) -> Result<Vec<HitResult>, ResidentError> {
        let store = self.store(index)?;
        let task = ResidentTask::Search {
            query: vector,
            index: store.id.clone(),
            model: self.model.clone(),
            top_k,
            scoring: Scoring::Cosine,
            precision,
        };
        match self.run(task)? {
            TaskResult::Hits(hits) => Ok(hits),
            _ => Err(ResidentError::Task("a search must yield hits".to_string())),
        }
    }
}

#[cfg(test)]
#[path = "test/impl_resident_core_similarity.rs"]
mod tests;
