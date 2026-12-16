use crate::r::gpu_handle_factory_with_scoring::a::build_gpu_handle::a::gpu_shared_for::a::impl_nvcc_compiler_nvcc_discover::impl_nvcc_compiler_nvcc_discover::tests::dirs_nvcc::DIRSNvcc;
use std::env::temp_dir;
use std::path::PathBuf;
use std::sync::atomic::Ordering;

pub(crate) fn work_dir() -> PathBuf {
    temp_dir()
        .join(
            format!(
                "xy_nvcc_compiler_{}_{}", std::process::id(), DIRSNvcc.fetch_add(1,
                                                                                 Ordering::SeqCst)
            ),
        )
}
