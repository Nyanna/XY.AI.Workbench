use crate::a::d_type_d::DTypeD;
use crate::c::model_descriptor::ModelDescriptor;

pub(crate) fn modelCalibration() -> ModelDescriptor {
    ModelDescriptor::e5_small_repo_default(DTypeD::F32)
}
