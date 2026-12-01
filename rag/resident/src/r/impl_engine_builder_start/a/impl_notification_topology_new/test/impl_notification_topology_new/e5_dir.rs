use std::option::Option;
use std::path::Path;
use std::path::PathBuf;

pub(crate) fn e5_dir() -> Option<PathBuf> {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("model/multilingual-e5-small");
    (dir.join("model.safetensors").exists() && dir.join("tokenizer.json").exists())
        .then_some(dir)
}
