use crate::g::allocator_set::AllocatorSet;
use crate::d::arena_set::ArenaSet;
use crate::a::block::Block;
use crate::f::copy_stream::CopyStream;
use crate::a::device_handle::DeviceHandle;
use crate::a::driver_query_gpu::DriverQueryGpu;
use crate::c::slots::SLOTS;
use candle_core::CudaDevice;
use cudarc::driver::CudaContext;
use std::option::Option;
use std::sync::Arc;
use std::sync::Mutex;
use std::sync::RwLock;

/// Memory backend for one Nvidia device. `Send + Sync`.
pub(crate) struct GpuBackendGpu {
    pub(crate) device: DeviceHandle,
    pub(crate) ordinal: usize,
    pub(crate) ctx: Arc<CudaContext>,
    pub(crate) query: DriverQueryGpu,
    pub(crate) arenas: Arc<ArenaSet>,
    pub(crate) allocators: AllocatorSet,
    pub(crate) blocks: [RwLock<Option<Block>>; SLOTS],
    pub(crate) copy: CopyStream,
    pub(crate) candle: Mutex<Option<CudaDevice>>,
}

#[cfg(test)]
#[path = "test/gpu_backend_gpu.rs"]
mod tests;
