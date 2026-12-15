use crate::g::allocator_set::AllocatorSet;
use crate::b::allocator_set_error::AllocatorSetError;
use crate::b::arena::Arena;
use crate::b::arena_capacities::ArenaCapacities;
use crate::a::arena_kind::ArenaKind;
use crate::d::arena_set::ArenaSet;
use crate::b::backend_error_memory::BackendErrorMemory;
use crate::a::block::Block;
use crate::e::bookkeeping::Bookkeeping;
use crate::a::budget::Budget;
use crate::a::budget_error::BudgetError;
use crate::f::copy_stream::CopyStream;
use crate::b::copy_stream_backend::CopyStreamBackend;
use crate::a::device_handle::DeviceHandle;
use crate::a::device_kind::DeviceKind;
use crate::a::driver_query_gpu::DriverQueryGpu;
use crate::h::gpu_backend_gpu::GpuBackendGpu;
use crate::e::lane::Lane;
use crate::b::lane_config::LaneConfig;
use crate::a::lane_kind::LaneKind;
use crate::c::slots::SLOTS;
use crate::a::stream_owner_gpu::StreamOwnerGpu;
use crate::e::fit_check::fit_check;
use crate::b::mib::mib;
use crate::b::release_block::release_block;
use crate::c::slot_of::slot_of;
use crate::a::text_gpu::textGpu;
use crate::c::unavailable_gpu::unavailableGpu;
use cudarc::driver::CudaContext;
use cudarc::driver::result as drv;
use cudarc::driver::result;
use cudarc::driver::sys::CUmemPool_attribute_enum as CUmemPool_attribute;
use cudarc::driver::sys;
use libc::c_void;
use log::info;
use std::boxed::Box;
use std::clone::Clone;
use std::cmp::PartialEq;
use std::convert::TryFrom;
use std::iter::Iterator;
use std::ops::Index;
use std::option::Option::None;
use std::option::Option::Some;
use std::option::Option;
use std::panic::AssertUnwindSafe;
use std::panic::catch_unwind;
use std::ptr;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;
use std::string::String;
use std::string::ToString;
use std::sync::Arc;
use std::sync::Mutex;
use std::sync::RwLock;
use std::vec::Vec;
use crate::a::arena_kind::ArenaKind::MappedHost;
use crate::a::arena_kind::ArenaKind::Staging;
use crate::a::lane_kind::LaneKind::CopyH2D;
use crate::b::backend_error_memory::BackendErrorMemory::AllocationFailed;
use cudarc::driver::result::device::get_default_mem_pool;
use cudarc::driver::result::free_async;
use cudarc::driver::result::free_host;
use cudarc::driver::result::malloc_async;
use cudarc::driver::result::malloc_host;
use cudarc::driver::result::mem_pool::set_attribute;
use cudarc::driver::result::memset_d8_async;
use cudarc::driver::sys::CU_MEMHOSTALLOC_DEVICEMAP;
use cudarc::driver::sys::CUdeviceptr;
use cudarc::driver::sys::CUstream;
use cudarc::driver::sys::cuMemHostGetDevicePointer_v2;
use std::array::from_fn;
use std::ptr::null_mut;
use std::ptr::write_bytes;

impl GpuBackendGpu {
    pub(crate) fn new(
        device: DeviceHandle,
        caps: ArenaCapacities,
        headroom: u64,
    ) -> Result<GpuBackendGpu, BackendErrorMemory> {
        let ordinal = match device {
            DeviceHandle::GpuHandle(ordinal) => ordinal,
            _ => return Err(unavailableGpu("device is not a GPU")),
        };
        let ctx = open_context(ordinal)?;
        let query = DriverQueryGpu {
            ctx: Arc::clone(&ctx),
        };
        let budget = Budget::from_query(&query, 0)?;
        fit_check(&caps, budget.free, headroom)?;
        let arenas = Arc::new(ArenaSet::new(caps));
        arenas.set_capacity(Staging, 0);
        let mut created = Vec::with_capacity(SLOTS);
        for kind in ArenaKind::ALL {
            created.push(arenas.ensure(kind, &budget)?);
        }
        let bookkeeping = Arc::new(Bookkeeping::new(Arc::clone(&arenas)));
        let specs: Vec<(Arena, DeviceKind)> = created
            .iter()
            .map(|a| (*a, DeviceKind::GpuKind))
            .collect();
        let allocators = AllocatorSet::new(bookkeeping, &specs)
            .map_err(|_| AllocationFailed)?;
        let owner = StreamOwnerGpu::create(&ctx).map_err(unavailableGpu)?;
        let built = setup_blocks(&ctx, &owner, &created).map_err(unavailableGpu)?;
        let mut by_slot: [Option<Block>; SLOTS] = from_fn(|_| None);
        for (slot, block) in built {
            by_slot[slot] = Some(block);
        }
        let lane = Lane::new(
            LaneConfig::preset(CopyH2D, device),
            Some(
                Box::new(CopyStreamBackend {
                    owner: Arc::clone(&owner),
                }),
            ),
        );
        info!(
            "gpu backend {}: free {} MiB, total {} MiB, weights {} MiB, index {} MiB, workspace {} MiB, staging {} MiB, parameters {} MiB, mapped host {} MiB",
            ordinal, mib(budget.free), mib(budget.total),
            mib(created[slot_of(ArenaKind::Weights)].capacity),
            mib(created[slot_of(ArenaKind::IndexSegments)].capacity),
            mib(created[slot_of(ArenaKind::Workspace)].capacity),
            mib(created[slot_of(ArenaKind::Staging)].capacity),
            mib(created[slot_of(ArenaKind::ParameterBlock)].capacity),
            mib(created[slot_of(ArenaKind::MappedHost)].capacity),
        );
        Ok(GpuBackendGpu {
            device,
            ordinal: ordinal as usize,
            ctx,
            query,
            arenas,
            allocators,
            blocks: by_slot.map(RwLock::new),
            copy: CopyStream {
                owner,
                lane,
                gate: Mutex::new(()),
            },
            candle: Mutex::new(None),
        })
    }
}

pub(crate) fn alloc_device(stream: CUstream, capacity: u64) -> Result<Block, String> {
    let len = usize::try_from(capacity)
        .map_err(|_| "arena exceeds address space".to_string())?;
    let dev = unsafe { malloc_async(stream, len) }.map_err(textGpu)?;
    if let Err(e) = unsafe { memset_d8_async(dev, 0, len, stream) } {
        let _ = unsafe { free_async(dev, stream) };
        return Err(textGpu(e));
    }
    Ok(Block {
        dev,
        host: null_mut(),
        len: capacity,
    })
}

pub(crate) fn alloc_mapped(capacity: u64) -> Result<Block, String> {
    let len = usize::try_from(capacity)
        .map_err(|_| "arena exceeds address space".to_string())?;
    let raw = unsafe { malloc_host(len, CU_MEMHOSTALLOC_DEVICEMAP) }
        .map_err(textGpu)?;
    let mut dev: CUdeviceptr = 0;
    if let Err(e) = unsafe { cuMemHostGetDevicePointer_v2(&mut dev, raw, 0) }
        .result()
    {
        let _ = unsafe { free_host(raw) };
        return Err(textGpu(e));
    }
    let host = raw.cast::<u8>();
    unsafe { write_bytes(host, 0, len) };
    Ok(Block { dev, host, len: capacity })
}

pub(crate) fn fill_blocks(
    stream: CUstream,
    arenas: &[Arena],
    made: &mut Vec<(usize, Block)>,
) -> Result<(), String> {
    for arena in arenas {
        if arena.capacity == 0 {
            continue;
        }
        let block = if arena.kind.is_device() {
            alloc_device(stream, arena.capacity)?
        } else if arena.kind == MappedHost {
            alloc_mapped(arena.capacity)?
        } else {
            continue;
        };
        made.push((slot_of(arena.kind), block));
    }
    Ok(())
}

pub(crate) fn finish_setup(ctx: &Arc<CudaContext>, owner: &StreamOwnerGpu) -> Result<(), String> {
    let pool = unsafe { get_default_mem_pool(ctx.cu_device()) }
        .map_err(textGpu)?;
    let mut threshold = u64::MAX;
    unsafe {
        set_attribute(
            pool,
            sys::CUmemPool_attribute::CU_MEMPOOL_ATTR_RELEASE_THRESHOLD,
            (&mut threshold as *mut u64).cast::<c_void>(),
        )
    }
        .map_err(textGpu)?;
    owner.synchronize()?;
    ctx.synchronize().map_err(textGpu)
}

pub(crate) fn open_context(ordinal: u32) -> Result<Arc<CudaContext>, BackendErrorMemory> {
    match catch_unwind(AssertUnwindSafe(|| CudaContext::new(ordinal as usize))) {
        Ok(Ok(ctx)) => Ok(ctx),
        Ok(Err(e)) => Err(unavailableGpu(textGpu(e))),
        Err(_) => Err(unavailableGpu("CUDA driver could not be loaded")),
    }
}

pub(crate) fn rollback(ctx: &Arc<CudaContext>, owner: &StreamOwnerGpu, made: &[(usize, Block)]) {
    if ctx.bind_to_thread().is_err() {
        return;
    }
    let _ = owner.synchronize();
    for (_, block) in made {
        let _ = release_block(owner.raw, block);
    }
    let _ = owner.synchronize();
}

pub(crate) fn setup_blocks(
    ctx: &Arc<CudaContext>,
    owner: &StreamOwnerGpu,
    arenas: &[Arena],
) -> Result<Vec<(usize, Block)>, String> {
    ctx.bind_to_thread().map_err(textGpu)?;
    let mut made = Vec::new();
    let outcome = fill_blocks(owner.raw, arenas, &mut made)
        .and_then(|()| finish_setup(ctx, owner));
    match outcome {
        Ok(()) => Ok(made),
        Err(e) => {
            rollback(ctx, owner, &made);
            Err(e)
        }
    }
}

#[cfg(test)]
#[path = "test/impl_gpu_backend_gpu_new.rs"]
mod tests;
