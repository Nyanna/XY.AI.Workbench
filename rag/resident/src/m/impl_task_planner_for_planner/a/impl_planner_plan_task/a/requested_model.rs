use crate::d::embedding_task::EmbeddingTask;
use crate::a::model_id::ModelId;
use crate::f::similarity_spec::SimilaritySpec;
use crate::g::task_spec::TaskSpec;
use std::string::String;
use std::string::ToString;

pub(crate) fn requested_model(spec: &TaskSpec) -> String {
    match spec {
        TaskSpec::Embedding { task, .. } => task.model.as_str().to_string(),
        TaskSpec::Similarity(similarity) => similarity.model.as_str().to_string(),
        TaskSpec::Other { .. } => String::new(),
    }
}
