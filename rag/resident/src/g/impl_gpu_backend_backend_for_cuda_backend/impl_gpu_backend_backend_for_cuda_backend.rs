use crate::c::access_region::AccessRegion;
use crate::a::addr::Addr;
use crate::b::arena::Arena;
use crate::a::arena_kind::ArenaKind;
use crate::a::compute_capability::ComputeCapability;
use crate::a::cu_event_cuda::CuEventCuda;
use crate::e::cuda_backend::CudaBackend;
use crate::b::cuda_stream::CudaStreamCuda;
use crate::b::device_probe::DeviceProbe;
use crate::c::device_region::DeviceRegion;
use crate::b::device_state::DeviceState;
use crate::c::driver_query_cuda::DriverQueryCuda;
use crate::d::event::Event;
use crate::a::failed_sink::FailedSink;
use crate::f::gpu_backend_backend::GpuBackendBackend;
use crate::b::gpu_device_info::GpuDeviceInfo;
use crate::b::gpu_probe::GpuProbe;
use crate::a::host_region::HostRegion;
use crate::a::host_root_slot::HostRootSlot;
use crate::e::lane::Lane;
use crate::a::mapped_root::MappedRoot;
use crate::b::memory_query::MemoryQuery;
use crate::a::priority::Priority;
use crate::b::region_handle::RegionHandle;
use crate::a::root_slot::RootSlot;
use crate::e::segment_sink_cuda::SegmentSinkCuda;
use crate::b::stream_backend::StreamBackend;
use crate::a::stream_owner_cuda::StreamOwnerCuda;
use crate::c::table_sink::TableSink;
use crate::e::device_region_fn::device_region;
use crate::a::lock::lock;
use crate::a::text_cuda::textCuda;
use cudarc::driver::CudaContext;
use cudarc::driver::result as drv;
use cudarc::driver::result;
use cudarc::driver::sys;
use std::boxed::Box;
use std::clone::Clone;
use std::cmp::Ord;
use std::cmp::PartialEq;
use std::convert::TryFrom;
use std::iter::Iterator;
use std::ops::Deref;
use std::ops::DerefMut;
use std::option::Option::None;
use std::option::Option::Some;
use std::option::Option;
use std::panic::AssertUnwindSafe;
use std::panic::catch_unwind;
use std::ptr::NonNull;
use std::ptr;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;
use std::string::String;
use std::string::ToString;
use std::sync::Arc;
use std::sync::Mutex;
use std::vec::Vec;
use crate::a::arena_kind::ArenaKind::IndexSegments;
use crate::a::arena_kind::ArenaKind::ParameterBlock;
use crate::a::priority::Priority::Normal;
use cudarc::driver::result::device::get_count;
use cudarc::driver::result::init;
use cudarc::driver::result::malloc_host;
use cudarc::driver::result::malloc_sync;
use cudarc::driver::sys::CU_MEMHOSTALLOC_PORTABLE;

impl GpuBackendBackend for CudaBackend {
    fn create_stream(
        &self,
        ordinal: u32,
        priority: Priority,
    ) -> Result<Box<dyn StreamBackend>, String> {
        let state = self.state(ordinal)?;
        let owner = StreamOwnerCuda::create(&state.ctx, priority)?;
        Ok(Box::new(CudaStreamCuda { owner }))
    }

    fn device_base(&self, ordinal: u32, handle: &RegionHandle) -> Option<Addr> {
        if !matches!(handle.arena(), ArenaKind::IndexSegments | ArenaKind::Workspace) {
            return None;
        }
        let arena = device_region(&self.regions, ordinal, handle.arena()).ok()?;
        (handle.end() <= arena.len as u64).then(|| Addr(arena.dev + handle.offset()))
    }

    fn devices(&self) -> Result<Vec<GpuDeviceInfo>, String> {
        ensure_driver()?;
        let count = get_count().map_err(textCuda)?;
        (0..count.max(0) as u32)
            .map(|ordinal| Self::describe(ordinal).map(|(info, _)| info))
            .collect()
    }

    fn memory_query(&self, ordinal: u32) -> Arc<dyn MemoryQuery> {
        Arc::new(DriverQueryCuda {
            state: self.state(ordinal).ok(),
        })
    }

    fn probe(&self, ordinal: u32) -> Arc<dyn GpuProbe> {
        let retained = lock(&self.devices).contains_key(&ordinal);
        let described = if retained { Self::describe(ordinal).ok() } else { None };
        Arc::new(DeviceProbe {
            capability: described.as_ref().map(|(info, _)| info.compute_capability),
            name: described.map(|(info, _)| info.name),
        })
    }

    fn reserve_arena(&self, ordinal: u32, arena: Arena) -> Result<AccessRegion, String> {
        let state = self.state(ordinal)?;
        let len = usize::try_from(arena.capacity)
            .map_err(|_| "arena exceeds the address space".to_string())?;
        state.ctx.bind_to_thread().map_err(textCuda)?;
        if !arena.kind.is_device() {
            let ptr = if len == 0 {
                None
            } else {
                let raw = unsafe { malloc_host(len, CU_MEMHOSTALLOC_PORTABLE) }
                    .map_err(textCuda)?;
                let ptr = NonNull::new(raw.cast::<u8>()).ok_or("null host allocation")?;
                unsafe { ptr::write_bytes(ptr.as_ptr(), 0, len) };
                Some(ptr)
            };
            let region = HostRegion {
                ctx: Arc::clone(&state.ctx),
                ptr,
                len,
                access: Mutex::new(()),
            };
            return Ok(AccessRegion::new(Arc::new(region)));
        }
        let dev = if len == 0 {
            0
        } else {
            unsafe { malloc_sync(len) }.map_err(textCuda)?
        };
        let region = Arc::new(DeviceRegion {
            state: Arc::clone(&state),
            dev,
            len,
        });
        if len > 0 {
            state.zero(dev, len)?;
        }
        lock(&self.regions).insert((ordinal, arena.kind), Arc::downgrade(&region));
        Ok(AccessRegion::new(region))
    }

    fn retain_primary_context(&self, ordinal: u32) -> Result<(), String> {
        ensure_driver()?;
        if lock(&self.devices).contains_key(&ordinal) {
            return Ok(());
        }
        let ctx = catch_unwind(AssertUnwindSafe(|| CudaContext::new(ordinal as usize)))
            .map_err(|_| "CUDA driver could not be loaded".to_string())?
            .map_err(textCuda)?;
        let copy = StreamOwnerCuda::create(&ctx, Normal)?;
        let root = Arc::new(MappedRoot::create(&ctx)?);
        let state = Arc::new(DeviceState {
            ctx,
            copy,
            gate: Mutex::new(()),
            root,
            next_table: Mutex::new(0),
        });
        lock(&self.devices).entry(ordinal).or_insert(state);
        Ok(())
    }

    fn root_slot(&self, ordinal: u32) -> Arc<dyn RootSlot> {
        match self.state(ordinal) {
            Ok(state) => Arc::clone(&state.root) as Arc<dyn RootSlot>,
            Err(_) => Arc::new(HostRootSlot::new()),
        }
    }

    fn table_sink(&self, ordinal: u32) -> Arc<dyn TableSink> {
        match self.state(ordinal) {
            Ok(state) => {
                Arc::new(SegmentSinkCuda {
                    ordinal,
                    state,
                    regions: Arc::clone(&self.regions),
                })
            }
            Err(reason) => Arc::new(FailedSink(reason)),
        }
    }

    /// The table is written completely before the call returns, so it is ordered before any
    /// later work of `lane`. Two halves of the ParameterBlock arena alternate: the previous
    /// table stays intact until the next one is written.
    fn write_kernel_table(
        &self,
        ordinal: u32,
        _lane: &mut Lane,
        table: &[u8],
    ) -> Result<u64, String> {
        let state = self.state(ordinal)?;
        let arena = device_region(&self.regions, ordinal, ParameterBlock)?;
        let half = (arena.len / 2) / TABLE_ALIGN * TABLE_ALIGN;
        if table.len() > half {
            return Err(
                format!(
                    "kernel table of {} bytes exceeds the {half} bytes of a ParameterBlock half",
                    table.len()
                ),
            );
        }
        let mut next = lock(&state.next_table);
        let dst = arena.dev + (*next * half) as u64;
        state.copy_in(dst, table)?;
        *next ^= 1;
        Ok(dst)
    }

    fn write_visible(
        &self,
        ordinal: u32,
        handle: &RegionHandle,
        offset: u64,
        bytes: &[u8],
    ) -> Result<Event, String> {
        let state = self.state(ordinal)?;
        let arena = device_region(&self.regions, ordinal, IndexSegments)?;
        let start = handle.offset().checked_add(offset);
        let end = start.and_then(|s| s.checked_add(bytes.len() as u64));
        if handle.arena() != IndexSegments
            || offset.checked_add(bytes.len() as u64).is_none_or(|e| e > handle.len())
            || end.is_none_or(|e| e > arena.len as u64)
        {
            return Err("write beyond the region".to_string());
        }
        let event = state.copy_in_visible(arena.dev + start.unwrap_or(0), bytes)?;
        Ok(Event::gpu(ordinal, Box::new(event)))
    }
}

const TABLE_ALIGN: usize = 256;

fn ensure_driver() -> Result<(), String> {
    match catch_unwind(AssertUnwindSafe(init)) {
        Ok(Ok(())) => Ok(()),
        Ok(Err(e)) => Err(textCuda(e)),
        Err(_) => Err("CUDA driver could not be loaded".to_string()),
    }
}
