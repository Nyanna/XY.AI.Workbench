use crate::a::d_type::DType;
use crate::c::model_descriptor::ModelDescriptor;

pub(crate) fn modelCalibration() -> ModelDescriptor {
    ModelDescriptor::e5_small_repo_default(DType::F32)
}
