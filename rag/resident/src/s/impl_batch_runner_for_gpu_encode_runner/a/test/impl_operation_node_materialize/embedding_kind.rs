use crate::f::chain_kind::ChainKind;
use crate::d::embedding_task::EmbeddingTask;
use crate::a::model_id::ModelId;
use crate::f::chain_kind::ChainKind::Embedding;
use crate::a::embedding_mode::EmbeddingMode::Passage;
use std::iter::Iterator;
use std::string::String;
use std::string::ToString;
use std::vec::Vec;

pub(crate) fn embedding_kind(texts: &[&str]) -> ChainKind {
    let texts: Vec<String> = texts.iter().map(|t| t.to_string()).collect();
    Embedding(
        EmbeddingTask::new(texts, ModelId::new("m"), Passage),
    )
}
