use crate::b::index_write_request::IndexWriteRequest;
use crate::a::model_id::ModelId;
use crate::a::precision::Precision;
use crate::c::resident_task::ResidentTask;
use crate::b::task_options::TaskOptions;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::load_gpu_encoder::load_gpu_encoder::tests::e5_model::e5_model;
use crate::a::embedding_mode::EmbeddingMode::Passage;
use crate::c::resident_task::ResidentTask::Embed;
use std::default::Default;
use std::iter::Iterator;
use std::option::Option;
use std::string::ToString;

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
