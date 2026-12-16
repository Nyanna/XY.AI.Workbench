use crate::a::d_type_d::DTypeD;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::load_gpu_encoder::a::impl_gpu_subengine_load_model::tests::hidden_subengine::HIDDENSubengine;
use crate::c::model_descriptor::ModelDescriptor;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::load_gpu_encoder::a::impl_gpu_subengine_load_model::tests::seq_subengine::SEQSubengine;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::load_gpu_encoder::a::impl_gpu_subengine_load_model::tests::test_dir_subengine::TestDirSubengine;
use std::string::ToString;
use std::sync::Arc;

pub(crate) fn descriptorSubengine(dir: &TestDirSubengine, architecture: &str) -> Arc<ModelDescriptor> {
    let mut desc = ModelDescriptor::e5_small_default(&dir.0, DTypeD::F32);
    desc.dimension = HIDDENSubengine;
    desc.max_seq_len = SEQSubengine;
    desc.architecture = architecture.to_string();
    Arc::new(desc)
}
