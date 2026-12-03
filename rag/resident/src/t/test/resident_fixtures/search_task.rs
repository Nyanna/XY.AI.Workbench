use crate::a::index_id::IndexId;
use crate::a::scoring::Scoring;
use crate::t::resident_fixtures::e5_model::e5_model;
use crate::t::resident_task::ResidentTask;
use crate::a::precision::Precision;
pub(crate) fn search_task(top_k: usize) -> ResidentTask {
    ResidentTask::Search {
        query: vec![0.6, 0.8, 0.0],
        index: IndexId("docs".into()),
        model: e5_model(),
        top_k,
        scoring: Scoring::DotProduct,
        precision: Precision::new(64),
    }
}
