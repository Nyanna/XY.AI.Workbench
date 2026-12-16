use std::env::var_os;
use crate::a::nvcc_compiler_nvcc::NvccCompilerNvcc;
use std::convert::From;
use std::convert::Into;
use std::iter::Iterator;
use std::option::Option::Some;
use std::option::Option;
use std::path::PathBuf;
use std::process::Command;

impl NvccCompilerNvcc {
    /// Looks for `nvcc` under `CUDA_HOME`, then `CUDA_PATH`, then on the `PATH`.
    pub(crate) fn discover(work_dir: impl Into<PathBuf>) -> Option<Self> {
        let from_env = ["CUDA_HOME", "CUDA_PATH"]
            .iter()
            .filter_map(var_os)
            .map(|root| PathBuf::from(root).join("bin").join("nvcc"))
            .find(|path| path.is_file());
        let nvcc = from_env
            .or_else(|| {
                Command::new("nvcc")
                    .arg("--version")
                    .output()
                    .ok()
                    .filter(|o| o.status.success())
                    .map(|_| PathBuf::from("nvcc"))
            })?;
        Some(NvccCompilerNvcc::new(nvcc, work_dir))
    }
}

#[cfg(test)]
#[path = "test/impl_nvcc_compiler_nvcc_discover.rs"]
mod tests;
