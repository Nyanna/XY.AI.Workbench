use crate::m::impl_task_planner_for_planner::a::impl_planner_plan_task::a::with_model::a::impl_model_id_new::tests::data::Data;
use crate::d::embedding_task::EmbeddingTask;
use crate::m::impl_task_planner_for_planner::a::impl_planner_plan_task::a::with_model::a::impl_model_id_new::tests::data::Data::Embed;
use std::convert::From;

impl From<EmbeddingTask> for Data {
    fn from(t: EmbeddingTask) -> Self {
        Embed(t)
    }
}
