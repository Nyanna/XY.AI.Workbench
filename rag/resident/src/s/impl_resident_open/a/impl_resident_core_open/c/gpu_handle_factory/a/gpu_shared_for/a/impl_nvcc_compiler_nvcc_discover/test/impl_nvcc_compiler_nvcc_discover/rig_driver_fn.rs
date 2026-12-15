use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_nvcc_compiler_nvcc_discover::impl_nvcc_compiler_nvcc_discover::tests::buffer::Buffer;
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_nvcc_compiler_nvcc_discover::impl_nvcc_compiler_nvcc_discover::tests::count::COUNT;
use crate::b::code_image::CodeImage;
use crate::a::code_kind::CodeKind;
use crate::b::compile_request::CompileRequest;
use crate::a::compiler_error::CompilerError;
use crate::a::compute_capability::ComputeCapability;
use crate::e::cuda_backend::CudaBackend;
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_nvcc_compiler_nvcc_discover::impl_nvcc_compiler_nvcc_discover::tests::dirs_driver::DIRSDriver;
use crate::a::device_handle::DeviceHandle;
use crate::b::driver_loader_driver::DriverLoaderDriver;
use crate::f::gpu_backend_backend::GpuBackendBackend;
use crate::b::gpu_device_info::GpuDeviceInfo;
use crate::c::kernel_compiler::KernelCompiler;
use crate::e::lane::Lane;
use crate::b::lane_config::LaneConfig;
use crate::a::lane_kind::LaneKind;
use crate::a::load_failure::LoadFailure;
use crate::c::module_loader::ModuleLoader;
use crate::a::nvcc_compiler_nvcc::NvccCompilerNvcc;
use crate::a::priority::Priority;
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_nvcc_compiler_nvcc_discover::impl_nvcc_compiler_nvcc_discover::tests::rig_driver::RigDriver;
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_nvcc_compiler_nvcc_discover::impl_nvcc_compiler_nvcc_discover::tests::write_values::WRITE_VALUES;
use std::clone::Clone;
use std::option::Option::Some;
use std::string::ToString;
use std::sync::Arc;
use std::sync::atomic::Ordering;
use crate::a::code_kind::CodeKind::Ptx;
use crate::a::device_handle::DeviceHandle::GpuHandle;
use crate::a::lane_kind::LaneKind::Query;
use crate::a::priority::Priority::Normal;
use std::env::temp_dir;
use std::fs::remove_dir_all;

pub(crate) fn rigDriver() -> RigDriver {
    let backend = CudaBackend::new();
    assert!(! backend.devices().expect("CUDA driver is available").is_empty());
    backend.retain_primary_context(0).unwrap();
    let stream = backend.create_stream(0, Normal).unwrap();
    let lane = Lane::new(
        LaneConfig::preset(Query, GpuHandle(0)),
        Some(stream),
    );
    let loader = DriverLoaderDriver::new(0).unwrap();
    let dir = temp_dir()
        .join(
            format!(
                "xy_driver_launcher_{}_{}", std::process::id(), DIRSDriver.fetch_add(1,
                                                                                     Ordering::SeqCst)
            ),
        );
    let compiler = NvccCompilerNvcc::discover(&dir)
        .unwrap_or_else(|| NvccCompilerNvcc::new("/usr/local/cuda-13.3/bin/nvcc", &dir));
    let image = compiler
        .compile(
            &CompileRequest {
                file_name: "write_values.cu".to_string(),
                source: WRITE_VALUES.to_string(),
                arch: loader.device_capability().unwrap().jit_arch(),
                kind: Ptx,
            },
        )
        .unwrap();
    let _ = remove_dir_all(&dir);
    let function = loader.load(&image, "write_values").unwrap();
    let ctx = Arc::clone(loader.context());
    let buffer = Buffer::new(&ctx, COUNT as usize);
    RigDriver {
        _backend: backend,
        ctx,
        lane,
        function,
        buffer,
    }
}
