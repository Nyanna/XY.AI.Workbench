use crate::a::nvcc_compiler_nvcc::NvccCompilerNvcc;
use std::path::Path;

pub(crate) fn compiler(dir: &Path) -> NvccCompilerNvcc {
    NvccCompilerNvcc::discover(dir)
        .unwrap_or_else(|| NvccCompilerNvcc::new("/usr/local/cuda-13.3/bin/nvcc", dir))
}
