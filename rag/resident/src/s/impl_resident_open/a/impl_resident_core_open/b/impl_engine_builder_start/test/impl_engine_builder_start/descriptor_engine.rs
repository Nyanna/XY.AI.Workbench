use crate::a::d_type_d::DTypeD;
use crate::c::model_descriptor::ModelDescriptor;
use std::path::Path;

pub(crate) fn descriptorEngine() -> ModelDescriptor {
    ModelDescriptor::e5_small_default(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("model/multilingual-e5-small"),
        DTypeD::F16,
    )
}
