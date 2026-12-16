use crate::d::embedding_task::EmbeddingTask;
use crate::a::index_id::IndexId;
use crate::a::model_id::ModelId;
use crate::f::similarity_spec::SimilaritySpec;
use crate::g::task_spec::TaskSpec;
use crate::g::task_spec::TaskSpec::Embedding;
use crate::g::task_spec::TaskSpec::Similarity;

pub(crate) fn with_model(spec: TaskSpec, model: &str) -> TaskSpec {
    match spec {
        Embedding { mut task, target_index } => {
            task.model = ModelId::new(model);
            Embedding {
                task,
                target_index,
            }
        }
        Similarity(mut similarity) => {
            similarity.model = ModelId::new(model);
            Similarity(similarity)
        }
        other => other,
    }
}
