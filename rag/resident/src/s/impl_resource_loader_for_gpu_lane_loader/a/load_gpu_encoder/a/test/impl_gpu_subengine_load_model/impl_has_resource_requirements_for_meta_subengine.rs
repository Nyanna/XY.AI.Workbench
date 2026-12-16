use crate::f::has_resource_requirements::HasResourceRequirements;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::load_gpu_encoder::a::impl_gpu_subengine_load_model::tests::meta_subengine::MetaSubengine;
use crate::e::resource_requirements::ResourceRequirements;

impl HasResourceRequirements for MetaSubengine {
    fn resource_requirements(&self) -> &ResourceRequirements {
        &self.requirements
    }
}
