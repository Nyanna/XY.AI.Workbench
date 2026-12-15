use crate::a::nvcc_compiler_nvcc::NvccCompilerNvcc;
use std::convert::Into;
use std::path::PathBuf;

impl NvccCompilerNvcc {
    pub(crate) fn new(nvcc: impl Into<PathBuf>, work_dir: impl Into<PathBuf>) -> Self {
        NvccCompilerNvcc {
            nvcc: nvcc.into(),
            work_dir: work_dir.into(),
        }
    }
}
