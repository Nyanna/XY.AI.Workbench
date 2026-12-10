use crate::c::model_descriptor::ModelDescriptor;
use crate::a::resident_error::ResidentError;
use crate::a::tokenizer_file_name::TOKENIZER_FILE_NAME;
use crate::e::resident_descriptor::resident_descriptor;
use std::option::Option::None;
use std::path::Path;
use std::string::String;
use tokenizers::Tokenizer;

pub(crate) fn tokenizer() -> (Tokenizer, String) {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("model/multilingual-e5-small");
    let descriptor = resident_descriptor(&dir).unwrap();
    let mut tokenizer = Tokenizer::from_file(dir.join(TOKENIZER_FILE_NAME)).unwrap();
    tokenizer.with_padding(None);
    tokenizer.with_truncation(None).unwrap();
    (tokenizer, descriptor.passage_prefix)
}
