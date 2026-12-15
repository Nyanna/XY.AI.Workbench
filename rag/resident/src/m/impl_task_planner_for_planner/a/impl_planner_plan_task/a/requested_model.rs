use crate::d::embedding_task::EmbeddingTask;
use crate::a::model_id::ModelId;
use crate::f::similarity_spec::SimilaritySpec;
use crate::g::task_spec::TaskSpec;
use std::string::String;
use std::string::ToString;
use crate::g::task_spec::TaskSpec::Embedding;
use crate::g::task_spec::TaskSpec::Other;
use crate::g::task_spec::TaskSpec::Similarity;

pub(crate) fn requested_model(spec: &TaskSpec) -> String {
    match spec {
        Embedding { task, .. } => task.model.as_str().to_string(),
        Similarity(similarity) => similarity.model.as_str().to_string(),
        Other { .. } => String::new(),
    }
}
