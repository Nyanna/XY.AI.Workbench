use crate::a::index_id::IndexId;
use crate::a::model_id::ModelId;
use crate::a::precision::Precision;
use crate::c::resident_task::ResidentTask;
use crate::a::scoring::Scoring;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::impl_gpu_subengine_load_model::tests::e5_model::e5_model;
use std::convert::Into;
use crate::a::scoring::Scoring::DotProduct;
use crate::c::resident_task::ResidentTask::Search;

pub(crate) fn search_task(top_k: usize) -> ResidentTask {
    Search {
        query: vec![0.6, 0.8, 0.0],
        index: IndexId("docs".into()),
        model: e5_model(),
        top_k,
        scoring: DotProduct,
        precision: Precision::new(64),
    }
}
