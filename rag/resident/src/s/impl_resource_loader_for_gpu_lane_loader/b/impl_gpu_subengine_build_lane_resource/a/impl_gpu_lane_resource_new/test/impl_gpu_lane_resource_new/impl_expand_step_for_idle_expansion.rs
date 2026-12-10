use crate::b::expand_step::ExpandStep;
#[cfg(test)]
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::a::impl_gpu_lane_resource_new::impl_gpu_lane_resource_new::tests::idle_expansion::IdleExpansion;

impl ExpandStep for IdleExpansion {
    fn expand_next(&mut self) -> bool { false }
}
