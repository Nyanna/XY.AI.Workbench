use crate::a::compute_capability::ComputeCapability;
use crate::a::d_type::DTypeD;
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::dev_buf::DevBuf;
use crate::a::device_handle::DeviceHandle;
use crate::b::doorbell::Doorbell;
use crate::a::doorbell_cell::DoorbellCell;
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::driver_launcher_gpu::DriverLauncherGpu;
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::driver_loader_gpu::DriverLoaderGpu;
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::driver_stream::DriverStream;
use crate::h::gpu_kernels::GpuKernels;
use crate::a::kernel_error::KernelError;
use crate::g::kernel_register::KernelRegister;
use crate::e::lane::Lane;
use crate::b::lane_config::LaneConfig;
use crate::a::lane_kind::LaneKind;
use crate::d::library_kernel_source::LibraryKernelSource;
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::mapped_cell::MappedCell;
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::nvcc_compiler_gpu::NvccCompilerGpu;
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::rig_counter::RIG_COUNTER;
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::rig_gpu::RigGpu;
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::stream_handle::StreamHandle;
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::find_nvcc_gpu::find_nvccGpu;
use crate::e::library_kernel_source_fn::library_kernel_source_fn::library_kernel_source;
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_score_runner_for::a::register_gpu_kernels::register_gpu_kernels::register_gpu_kernels;
use cudarc::driver::CudaContext;
use cudarc::driver::result as drv;
use cudarc::driver::result;
use std::boxed::Box;
use std::clone::Clone;
use std::option::Option::Some;
use std::ptr::NonNull;
use std::sync::Arc;
use std::sync::atomic::AtomicU64;
use std::sync::atomic::Ordering;
use crate::a::device_handle::DeviceHandle::GpuHandle;
use crate::a::lane_kind::LaneKind::Query;
use cudarc::driver::result::stream::StreamKind::NonBlocking;
use cudarc::driver::result::stream::create;
use std::env::temp_dir;
use std::fs::create_dir_all;
use std::fs::remove_dir_all;

impl<const DIM: usize> RigGpu<DIM> {
    pub(crate) fn new(dtype: DTypeD) -> RigGpu<DIM> {
            let nvcc = find_nvccGpu().unwrap();
            let ctx = CudaContext::new(0).unwrap();
            ctx.bind_to_thread().unwrap();
            let (major, minor) = ctx.compute_capability().unwrap();
            let dir = temp_dir()
                .join(
                    format!(
                        "xy_gpu_kernel_launch_{}_{}", std::process::id(), RIG_COUNTER
                        .fetch_add(1, Ordering::SeqCst)
                    ),
                );
            let _ = remove_dir_all(&dir);
            create_dir_all(&dir).unwrap();
            let raw = create(NonBlocking).unwrap();
            let owner = Arc::new(StreamHandle {
                ctx: Arc::clone(&ctx),
                raw,
            });
            let register = Arc::new(
                KernelRegister::new(
                    GpuHandle(0),
                    Arc::new(NvccCompilerGpu {
                        nvcc,
                        dir: dir.clone(),
                    }),
                    Arc::new(DriverLoaderGpu {
                        ctx: Arc::clone(&ctx),
                        cc: ComputeCapability::new(major as u32, minor as u32),
                    }),
                    library_kernel_source(),
                ),
            );
            register_gpu_kernels(&register).unwrap();
            let launcher = Arc::new(DriverLauncherGpu {
                ctx: Arc::clone(&ctx),
                owner: Arc::clone(&owner),
            });
            let lane = Lane::new(
                LaneConfig::preset(Query, GpuHandle(0)),
                Some(Box::new(DriverStream { owner })),
            );
            let cell = Arc::new(MappedCell::new(&ctx));
            let completed_dev = cell.dev;
            let ptr = NonNull::new(cell.host.cast::<AtomicU64>()).unwrap();
            let completed = unsafe { DoorbellCell::from_raw(ptr, cell) };
            let block_ctr = DevBuf::zeroed(&ctx, 8);
            RigGpu {
                ctx,
                dtype,
                kernels: GpuKernels::new(register, launcher),
                lane,
                doorbell: Doorbell::new(completed, DoorbellCell::new_local()),
                completed_dev,
                block_ctr,
                dir,
            }
        }
}
