use crate::f::chain_kind::ChainKind;
use crate::a::embedding_mode::EmbeddingMode;
use crate::d::embedding_task::EmbeddingTask;
use crate::a::model_id::ModelId;
use crate::a::precision::Precision;
use std::iter::Iterator;
use std::string::String;
use std::string::ToString;
use std::vec::Vec;

pub(crate) fn embedding_kind(texts: &[&str]) -> ChainKind {
    let texts: Vec<String> = texts.iter().map(|t| t.to_string()).collect();
    ChainKind::Embedding(
        EmbeddingTask::new(
            texts,
            ModelId::new("m"),
            EmbeddingMode::Passage,
            Precision::F32,
        ),
    )
}
