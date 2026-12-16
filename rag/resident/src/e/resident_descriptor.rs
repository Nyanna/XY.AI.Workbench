use crate::a::resident_error::ResidentError::Model;
use crate::a::d_type_d::DTypeD;
use crate::a::model_config_error::ModelConfigError;
use crate::c::model_descriptor::ModelDescriptor;
use crate::a::resident_error::ResidentError;
use crate::a::tokenizer_file_name::TOKENIZER_FILE_NAME;
use std::path::Path;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;

/// Descriptor of the multilingual-e5-small model in `model_dir` with half-precision index
/// storage; a missing model file fails with its path.
pub(crate) fn resident_descriptor(model_dir: &Path) -> Result<ModelDescriptor, ResidentError> {
    let files = ["model.safetensors", TOKENIZER_FILE_NAME, "config.json", "1_Pooling/config.json"];
    for file in files {
        let path = model_dir.join(file);
        if !path.is_file() {
            return Err(Model(format!("missing model file {}", path.display())));
        }
    }
    let descriptor = ModelDescriptor::e5_small_default(model_dir, DTypeD::F16);
    descriptor
        .validate()
        .map_err(|e| Model(format!("{}: {e}", model_dir.display())))?;
    Ok(descriptor)
}

#[cfg(test)]
#[path = "test/resident_descriptor.rs"]
mod tests;
