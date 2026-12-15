use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_nvcc_compiler_nvcc_discover::impl_nvcc_compiler_nvcc_discover::tests::dirs_nvcc::DIRSNvcc;
use std::path::PathBuf;
use std::sync::atomic::Ordering;
use std::env::temp_dir;

pub(crate) fn work_dir() -> PathBuf {
    temp_dir()
        .join(
            format!(
                "xy_nvcc_compiler_{}_{}", std::process::id(), DIRSNvcc.fetch_add(1,
                                                                                 Ordering::SeqCst)
            ),
        )
}
