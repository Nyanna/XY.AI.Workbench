use crate::d::embedding_task::EmbeddingTask;
use crate::a::index_id::IndexId;
use crate::a::model_id::ModelId;
use crate::f::similarity_spec::SimilaritySpec;
use crate::g::task_spec::TaskSpec;

pub(crate) fn with_model(spec: TaskSpec, model: &str) -> TaskSpec {
    match spec {
        TaskSpec::Embedding { mut task, target_index } => {
            task.model = ModelId::new(model);
            TaskSpec::Embedding {
                task,
                target_index,
            }
        }
        TaskSpec::Similarity(mut similarity) => {
            similarity.model = ModelId::new(model);
            TaskSpec::Similarity(similarity)
        }
        other => other,
    }
}
