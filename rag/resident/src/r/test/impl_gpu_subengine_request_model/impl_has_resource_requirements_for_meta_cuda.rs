use crate::f::has_resource_requirements::HasResourceRequirements;
#[cfg(test)]
use crate::r::impl_gpu_subengine_request_model::tests::meta_cuda::MetaCuda;
use crate::e::resource_requirements::ResourceRequirements;

impl HasResourceRequirements for MetaCuda {
    fn resource_requirements(&self) -> &ResourceRequirements {
        &self.requirements
    }
}
