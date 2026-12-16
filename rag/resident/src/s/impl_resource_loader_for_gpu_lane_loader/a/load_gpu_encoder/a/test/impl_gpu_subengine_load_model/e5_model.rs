use crate::c::model_descriptor::ModelDescriptor;
use crate::a::model_id::ModelId;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::load_gpu_encoder::a::impl_gpu_subengine_load_model::tests::e5_descriptor::e5_descriptor;

pub(crate) fn e5_model() -> ModelId {
    ModelId(e5_descriptor().model_id)
}
