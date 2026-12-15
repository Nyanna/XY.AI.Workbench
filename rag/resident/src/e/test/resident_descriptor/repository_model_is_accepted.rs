use crate::a::d_type_d::DTypeD;
use crate::c::model_descriptor::ModelDescriptor;
use crate::a::resident_error::ResidentError;
use crate::e::resident_descriptor::resident_descriptor;
use std::path::Path;

#[test]
fn repository_model_is_accepted() {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("model/multilingual-e5-small");
    let descriptor = resident_descriptor(&dir).unwrap();
    assert_eq!(descriptor.dimension, 384);
    assert_eq!(descriptor.storage_dtype, DTypeD::F16);
    assert_eq!(descriptor.config_path, dir.join("config.json"));
    assert_eq!(descriptor.weight_paths, vec![dir.join("model.safetensors")]);
}
