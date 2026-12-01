#[cfg(test)]
use crate::m::impl_task_planner_for_planner::a::impl_planner_plan_task::a::with_model::a::impl_model_id_new::tests::call_embedding::CallEmbedding;
#[cfg(test)]
use crate::m::impl_task_planner_for_planner::a::impl_planner_plan_task::a::with_model::a::impl_model_id_new::tests::env_embedding::EnvEmbedding;

pub(crate) fn assert_untouched(env: &EnvEmbedding) {
    assert!(env.calls().is_empty());
    assert!(! env.log.lock().unwrap().contains(& "record"));
}
