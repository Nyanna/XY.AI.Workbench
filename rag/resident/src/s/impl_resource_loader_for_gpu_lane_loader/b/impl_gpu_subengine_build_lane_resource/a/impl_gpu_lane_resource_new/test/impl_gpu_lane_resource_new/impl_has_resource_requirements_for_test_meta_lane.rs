use crate::f::has_resource_requirements::HasResourceRequirements;
use crate::e::resource_requirements::ResourceRequirements;
#[cfg(test)]
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::a::impl_gpu_lane_resource_new::impl_gpu_lane_resource_new::tests::test_meta_lane::TestMetaLane;

impl HasResourceRequirements for TestMetaLane {
    fn resource_requirements(&self) -> &ResourceRequirements {
        &self.requirements
    }
}
