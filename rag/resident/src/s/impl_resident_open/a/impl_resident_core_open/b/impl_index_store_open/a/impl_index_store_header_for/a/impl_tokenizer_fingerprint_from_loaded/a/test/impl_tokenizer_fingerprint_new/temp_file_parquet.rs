use std::path::PathBuf;
use std::env::temp_dir;

pub(crate) fn temp_fileParquet(name: &str) -> PathBuf {
    temp_dir().join(format!("parquet_decoder_{}_{}", std::process::id(), name))
}
