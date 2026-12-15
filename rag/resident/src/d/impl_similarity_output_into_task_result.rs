use crate::b::hit_result::HitResult;
use crate::c::similarity_output::SimilarityOutput;
use crate::c::task_result::TaskResult;
use std::iter::IntoIterator;
use std::iter::Iterator;
use crate::c::task_result::TaskResult::Hits;

impl SimilarityOutput {
    pub(crate) fn into_task_result(self) -> TaskResult {
        Hits(self.per_query.into_iter().flatten().collect())
    }
}
