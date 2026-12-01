use crate::a::embedding_mode::EmbeddingMode;
use crate::d::embedding_task::EmbeddingTask;
use crate::a::index_id::IndexId;
#[cfg(test)]
use crate::m::impl_task_planner_for_planner::a::impl_planner_plan_task::a::with_model::a::impl_model_id_new::tests::model::MODEL;
use crate::a::model_id::ModelId;
use crate::g::task_spec::TaskSpec;
use crate::a::precision::Precision as EmbeddingPrecision;
use std::option::Option;
use std::string::ToString;

pub(crate) fn embedding(mode: EmbeddingMode, target: Option<&str>) -> TaskSpec {
    TaskSpec::Embedding {
        task: EmbeddingTask::new(
            "hello".to_string(),
            ModelId::new(MODEL),
            mode,
            EmbeddingPrecision::F32,
        ),
        target_index: target.map(IndexId::new),
    }
}
