use std::path::Path;
use std::path::PathBuf;

pub(crate) fn model_dirTokenizerLoader() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("model/multilingual-e5-small")
}
