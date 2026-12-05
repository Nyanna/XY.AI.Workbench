use crate::t::resident_descriptor::resident_descriptor;
use crate::t::resident_error::ResidentError;
use crate::t::resident_fixtures::scratch_dir::scratch_dir;

#[test]
fn missing_model_file_is_named() {
    let dir = scratch_dir("descriptor-missing");
    match resident_descriptor(&dir) {
        Err(ResidentError::Model(text)) => {
            assert!(text.contains(&dir.join("model.safetensors").display().to_string()), "{text}");
        }
        Err(other) => panic!("unexpected error: {other}"),
        Ok(_) => panic!("a missing model must fail"),
    }
}
