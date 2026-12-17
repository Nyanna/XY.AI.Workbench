use crate::b::index_write_request::IndexWriteRequest;
use crate::a::model_id::ModelId;
use crate::c::resident_task::ResidentTask;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::load_gpu_encoder::a::impl_gpu_subengine_load_model::tests::e5_model::e5_model;
use crate::a::embedding_mode::EmbeddingMode::Passage;
use crate::c::resident_task::ResidentTask::Embed;
use std::iter::Iterator;
use std::option::Option;
use std::string::ToString;
use crate::a::task_options::TaskOptions;
pub(crate) fn embed_task(
    texts: &[&str],
    target: Option<IndexWriteRequest>,
) -> ResidentTask {
    Embed {
        texts: texts.iter().map(|t| t.to_string()).collect(),
        mode: Passage,
        precision: TaskOptions::default().precision,
        model: e5_model(),
        target,
    }
}
