use crate::a::arch_level::ArchLevel;
use crate::a::code_kind::CodeKind;
use crate::e::cuda_backend::CudaBackend;
use crate::a::d_type::DTypeD;
use crate::a::device_handle::DeviceHandle;
use crate::a::driver_launcher_driver::DriverLauncherDriver;
use crate::d::event::Event;
use crate::b::event_error::EventError;
use crate::f::gpu_backend_backend::GpuBackendBackend;
use crate::q::gpu_device_manager::GpuDeviceManager;
use crate::c::gpu_kernel::GpuKernel;
use crate::f::gpu_launcher::GpuLauncher;
use crate::i::gpu_shared::GpuShared;
use crate::d::kernel::Kernel;
use crate::a::kernel_error::KernelError;
use crate::b::kernel_key::KernelKey;
use crate::g::kernel_register::KernelRegister;
use crate::b::kernel_source::KernelSource;
use crate::e::lane::Lane;
use crate::b::lane_config::LaneConfig;
use crate::c::lane_error::LaneError;
use crate::a::lane_kind::LaneKind;
use crate::a::launch_config::LaunchConfig;
use crate::a::priority::Priority;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::impl_gpu_subengine_load_model::tests::smoke_count::SMOKE_COUNT;
use crate::a::variant::Variant;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::impl_gpu_subengine_load_model::tests::real_gpu::real_gpu;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::impl_gpu_subengine_load_model::tests::smoke_kernel::smoke_kernel;
use cudarc::driver::CudaContext;
use cudarc::driver::result as drv;
use cudarc::driver::result;
use std::default::Default;
use std::iter::Iterator;
use std::option::Option::Some;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::vec::Vec;
use crate::a::lane_kind::LaneKind::Query;
use crate::a::priority::Priority::Normal;
use cudarc::driver::result::free_sync;
use cudarc::driver::result::malloc_sync;
use cudarc::driver::result::memcpy_dtoh_sync;
use cudarc::driver::result::memset_d8_sync;

#[test]
fn a_jit_compiled_kernel_runs_on_a_gpu_lane() {
    let (shared, _manager) = real_gpu();
    shared.kernels.register_source(smoke_kernel()).unwrap();
    let kernel = match shared
        .kernels
        .request("smoke_write_values", DTypeD::F32, Variant::default())
    {
        Ok(Kernel::Gpu(kernel)) => kernel,
        Ok(_) => panic!("a registered source yields a GPU kernel"),
        Err(e) => panic!("JIT build failed: {e:?}"),
    };
    assert_eq!(kernel.key.arch.jit_arch(), "sm_75");
    assert_eq!(kernel.image_kind, CodeKind::Ptx);
    let backend = CudaBackend::new();
    backend.retain_primary_context(0).unwrap();
    let stream = backend.create_stream(0, Normal).unwrap();
    let lane = Lane::new(
        LaneConfig::preset(Query, DeviceHandle::GpuHandle(0)),
        Some(stream),
    );
    let ctx = CudaContext::new(0).unwrap();
    ctx.bind_to_thread().unwrap();
    let bytes = SMOKE_COUNT as usize * 4;
    let out = unsafe { malloc_sync(bytes) }.unwrap();
    unsafe { memset_d8_sync(out, 0, bytes) }.unwrap();
    let mut params = Vec::with_capacity(16);
    params.extend_from_slice(&out.to_ne_bytes());
    params.extend_from_slice(&7u32.to_ne_bytes());
    params.extend_from_slice(&SMOKE_COUNT.to_ne_bytes());
    let cfg = LaunchConfig {
        grid: SMOKE_COUNT.div_ceil(128),
        block: 128,
        dynamic_shared: 0,
    };
    let launched = DriverLauncherDriver.launch(&kernel.function, &lane, &cfg, &params);
    let finished = launched
        .and_then(|()| {
            lane.record_event()
                .map_err(|e| format!("{e:?}"))?
                .wait()
                .map_err(|e| format!("{e:?}"))
        });
    ctx.bind_to_thread().unwrap();
    let mut got = vec![0u32; SMOKE_COUNT as usize];
    let copied = unsafe { memcpy_dtoh_sync(&mut got, out) };
    let _ = unsafe { free_sync(out) };
    finished.unwrap();
    copied.unwrap();
    let want: Vec<u32> = (0..SMOKE_COUNT).map(|i| 7 + i).collect();
    assert_eq!(got, want);
}
