#[cfg(test)]
use crate::m::impl_task_planner_for_planner::a::impl_planner_plan_task::a::with_model::a::impl_model_id_new::tests::env_embedding::EnvEmbedding;
use crate::e::lane::Lane;

impl EnvEmbedding {
    pub(crate) fn lane(&self) -> Lane {
        self.lane_with(false)
    }
}
