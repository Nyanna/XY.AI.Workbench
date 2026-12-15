use crate::c::model_descriptor::ModelDescriptor;
use crate::a::resident_error::ResidentError;
use crate::e::resident_descriptor::resident_descriptor;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::impl_gpu_subengine_load_model::tests::scratch_dir_scratch_dir::scratch_dirScratchDir;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::string::ToString;
use crate::a::resident_error::ResidentError::Model;

#[test]
fn missing_model_file_is_named() {
    let dir = scratch_dirScratchDir("descriptor-missing");
    match resident_descriptor(&dir) {
        Err(Model(text)) => {
            assert!(text.contains(&dir.join("model.safetensors").display().to_string()), "{text}");
        }
        Err(other) => panic!("unexpected error: {other}"),
        Ok(_) => panic!("a missing model must fail"),
    }
}
