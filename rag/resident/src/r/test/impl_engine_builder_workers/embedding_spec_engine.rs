use crate::a::embedding_mode::EmbeddingMode;
use crate::d::embedding_task::EmbeddingTask;
use crate::a::index_id::IndexId;
use crate::a::model_id::ModelId;
use crate::g::task_spec::TaskSpec;
use crate::a::precision::Precision as EmbeddingPrecision;
use std::option::Option::None;
use std::string::ToString;

pub(crate) fn embedding_specEngine() -> TaskSpec {
    TaskSpec::Embedding {
        task: EmbeddingTask::new(
            "hello".to_string(),
            ModelId::new("m"),
            EmbeddingMode::Query,
            EmbeddingPrecision::F32,
        ),
        target_index: None,
    }
}
