use crate::c::model_descriptor::ModelDescriptor;
use crate::a::tokenizer_file_name::TOKENIZER_FILE_NAME;
use std::path::Path;
use std::path::PathBuf;

pub(crate) fn descriptor_tokenizer_path(descriptor: &ModelDescriptor) -> PathBuf {
    let dir = descriptor.config_path.parent().unwrap_or_else(|| Path::new("."));
    dir.join(TOKENIZER_FILE_NAME)
}
