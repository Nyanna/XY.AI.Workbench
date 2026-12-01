#[cfg(test)]
use crate::m::impl_task_planner_for_planner::a::impl_planner_plan_task::a::with_model::a::impl_model_id_new::tests::log_embedding::LogEmbedding;
use std::sync::Arc;
use std::sync::atomic::AtomicBool;
use std::sync::atomic::AtomicUsize;

#[derive(Debug)]
pub(crate) struct FakeStreamEmbedding {
    pub(crate) ready: Arc<AtomicBool>,
    pub(crate) syncs: Arc<AtomicUsize>,
    pub(crate) fail_record: bool,
    pub(crate) log: LogEmbedding,
}
