#[cfg(test)]
use crate::c::kernel_compiler::tests::dirs_nvcc::DIRSNvcc;
use std::path::PathBuf;
use std::sync::atomic::Ordering;

pub(crate) fn work_dir() -> PathBuf {
    std::env::temp_dir()
        .join(
            format!(
                "xy_nvcc_compiler_{}_{}", std::process::id(), DIRSNvcc.fetch_add(1,
                                                                                 Ordering::SeqCst)
            ),
        )
}
