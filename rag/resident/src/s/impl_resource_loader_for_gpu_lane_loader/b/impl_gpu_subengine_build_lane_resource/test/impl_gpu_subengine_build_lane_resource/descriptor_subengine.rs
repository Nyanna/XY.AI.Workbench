use crate::a::d_type::DType;
#[cfg(test)]
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::impl_gpu_subengine_build_lane_resource::tests::hidden_subengine::HIDDENSubengine;
use crate::c::model_descriptor::ModelDescriptor;
#[cfg(test)]
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::impl_gpu_subengine_build_lane_resource::tests::seq_subengine::SEQSubengine;
#[cfg(test)]
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::impl_gpu_subengine_build_lane_resource::tests::test_dir_subengine::TestDirSubengine;
use std::string::ToString;
use std::sync::Arc;

pub(crate) fn descriptorSubengine(dir: &TestDirSubengine, architecture: &str) -> Arc<ModelDescriptor> {
    let mut desc = ModelDescriptor::e5_small_default(&dir.0, DType::F32);
    desc.dimension = HIDDENSubengine;
    desc.max_seq_len = SEQSubengine;
    desc.architecture = architecture.to_string();
    Arc::new(desc)
}
