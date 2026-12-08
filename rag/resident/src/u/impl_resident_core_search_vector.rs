use crate::a::embedding_mode::EmbeddingMode;
use crate::a::precision::Precision;
use crate::b::hit_result::HitResult;
use crate::c::task_result::TaskResult;
use crate::t::resident_error::ResidentError;
use crate::u::resident_core::ResidentCore;

impl ResidentCore {
    pub(crate) fn search_vector(
        &self,
        query_text: &str,
        index: &str,
        top_k: usize,
        precision: Precision,
    ) -> Result<Vec<HitResult>, ResidentError> {
        if query_text.trim().is_empty() {
            return Err(ResidentError::Config("search query is empty".to_owned()));
        }
        self.store(index).map_err(|error| match error {
            ResidentError::Index(message) => ResidentError::Config(message),
            other => other,
        })?;
        if top_k == 0 {
            return Ok(Vec::new());
        }

        let vector = self.embed_query(query_text)?;
        let mut hits = self.similarity(vector, index, top_k, precision)?;
        hits.sort_by(|left, right| right.score.total_cmp(&left.score));
        hits.truncate(top_k);
        Ok(hits)
    }

    fn embed_query(&self, query_text: &str) -> Result<Vec<f32>, ResidentError> {
        match self.embed(vec![query_text.to_owned()], EmbeddingMode::Query, None)? {
            TaskResult::Embeddings(mut rows) if rows.len() == 1 && rows[0].len() == self.dimension => {
                Ok(rows.swap_remove(0))
            }
            _ => Err(ResidentError::Task(format!(
                "a query embedding must yield exactly one vector of dimension {}",
                self.dimension,
            ))),
        }
    }
}

#[cfg(test)]
#[path = "test/impl_resident_core_search_vector.rs"]
mod tests;
