use crate::f::has_resource_requirements::HasResourceRequirements;
#[cfg(test)]
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::impl_gpu_subengine_build_lane_resource::tests::meta_subengine::MetaSubengine;
use crate::e::resource_requirements::ResourceRequirements;

impl HasResourceRequirements for MetaSubengine {
    fn resource_requirements(&self) -> &ResourceRequirements {
        &self.requirements
    }
}
