use crate::a::embedding_mode::EmbeddingMode;
use crate::t::index_write_request::IndexWriteRequest;
use crate::t::resident_fixtures::e5_model::e5_model;
use crate::t::resident_task::ResidentTask;

pub(crate) fn embed_task(texts: &[&str], target: Option<IndexWriteRequest>) -> ResidentTask {
    ResidentTask::Embed {
        texts: texts.iter().map(|t| t.to_string()).collect(),
        mode: EmbeddingMode::Passage,
        model: e5_model(),
        target,
    }
}
