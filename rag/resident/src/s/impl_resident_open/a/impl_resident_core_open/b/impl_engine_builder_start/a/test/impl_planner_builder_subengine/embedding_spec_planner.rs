use crate::a::embedding_mode::EmbeddingMode;
use crate::d::embedding_task::EmbeddingTask;
use crate::a::index_id::IndexId;
use crate::a::model_id::ModelId;
use crate::g::task_spec::TaskSpec;
use std::option::Option;
use std::string::ToString;
use crate::a::embedding_mode::EmbeddingMode::Query;
use crate::g::task_spec::TaskSpec::Embedding;

pub(crate) fn embedding_specPlanner(model: &str, target: Option<&str>) -> TaskSpec {
    Embedding {
        task: EmbeddingTask::new(
            "hello".to_string(),
            ModelId::new(model),
            Query,
        ),
        target_index: target.map(IndexId::new),
    }
}
