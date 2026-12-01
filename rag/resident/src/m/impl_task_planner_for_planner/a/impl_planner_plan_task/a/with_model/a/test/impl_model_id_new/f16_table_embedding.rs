#[cfg(test)]
use crate::m::impl_task_planner_for_planner::a::impl_planner_plan_task::a::with_model::a::impl_model_id_new::tests::f16_to_f32_embedding::f16_to_f32Embedding;
use std::iter::Iterator;
use std::vec::Vec;

pub(crate) fn f16_tableEmbedding() -> Vec<f64> {
    (0..=0x7BFFu16).map(|h| f16_to_f32Embedding(h) as f64).collect()
}
