use crate::c::access_region::AccessRegion;
#[cfg(test)]
use crate::k::fixture_or_skip::a::bytes::a::mem_backend_embedding::MemBackendEmbedding;
#[cfg(test)]
use crate::m::impl_task_planner_for_planner::a::impl_planner_plan_task::a::with_model::a::impl_model_id_new::tests::mem_with::mem_with;
use std::option::Option::None;
use std::sync::Arc;

pub(crate) fn mem(len: usize) -> (AccessRegion, Arc<MemBackendEmbedding>) {
    mem_with(len, None)
}
