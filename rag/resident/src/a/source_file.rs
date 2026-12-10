use std::path::PathBuf;
use std::string::String;

pub(crate) struct SourceFile {
    pub(crate) rel_path: String,
    pub(crate) abs_path: PathBuf,
    pub(crate) len: u64,
    pub(crate) mtime_secs: i64,
    pub(crate) mtime_nanos: u32,
}
