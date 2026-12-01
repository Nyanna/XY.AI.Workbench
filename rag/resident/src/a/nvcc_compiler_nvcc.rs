use std::clone::Clone;
use std::path::PathBuf;

#[derive(Debug, Clone)]
pub(crate) struct NvccCompilerNvcc {
    pub(crate) nvcc: PathBuf,
    pub(crate) work_dir: PathBuf,
}
