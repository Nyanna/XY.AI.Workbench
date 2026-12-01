use crate::a::d_type::DType;
use crate::c::model_descriptor::ModelDescriptor;
use std::path::Path;

pub(crate) fn descriptorExpander() -> ModelDescriptor {
    ModelDescriptor::e5_small_default(Path::new("/tmp/model"), DType::F16)
}
