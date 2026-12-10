use crate::a::access_error::AccessError;
use crate::c::access_region::AccessRegion;
use crate::a::addr::Addr;
use crate::b::arena::Arena;
use crate::a::arena_kind::ArenaKind;
use crate::a::compute_capability::ComputeCapability;
use crate::d::event::Event;
use crate::b::event_signal::EventSignal;
use crate::f::gpu_backend_backend::GpuBackendBackend;
use crate::b::gpu_device_info::GpuDeviceInfo;
use crate::b::gpu_probe::GpuProbe;
use crate::a::host_root_slot::HostRootSlot;
use crate::e::lane::Lane;
#[cfg(test)]
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::impl_gpu_subengine_build_lane_resource::tests::mib_fixture::MIBFixture;
#[cfg(test)]
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::impl_gpu_subengine_build_lane_resource::tests::mem_region::MemRegion;
use crate::b::memory_query::MemoryQuery;
#[cfg(test)]
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::impl_gpu_subengine_build_lane_resource::tests::mock_backend_fixture::MockBackendFixture;
#[cfg(test)]
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::impl_gpu_subengine_build_lane_resource::tests::mock_probe::MockProbe;
#[cfg(test)]
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::impl_gpu_subengine_build_lane_resource::tests::mock_query::MockQuery;
#[cfg(test)]
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::impl_gpu_subengine_build_lane_resource::tests::mock_stream_fixture::MockStreamFixture;
#[cfg(test)]
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::impl_gpu_subengine_build_lane_resource::tests::null_sink_fixture::NullSinkFixture;
use crate::a::priority::Priority;
use crate::b::region_backend::RegionBackend;
use crate::b::region_handle::RegionHandle;
use crate::a::root_slot::RootSlot;
#[cfg(test)]
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::impl_gpu_subengine_build_lane_resource::tests::segments_base::SEGMENTS_BASE;
use crate::b::stream_backend::StreamBackend;
use crate::c::table_sink::TableSink;
use crate::a::lock::lock;
use std::boxed::Box;
use std::clone::Clone;
use std::cmp::PartialEq;
use std::convert::From;
use std::ops::Deref;
use std::option::Option::None;
use std::option::Option::Some;
use std::option::Option;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;
use std::string::String;
use std::string::ToString;
use std::sync::Arc;
use std::sync::Mutex;
use std::sync::Weak;
use std::sync::atomic::Ordering;
use std::vec::Vec;

impl GpuBackendBackend for MockBackendFixture {
    fn create_stream(
        &self,
        ordinal: u32,
        priority: Priority,
    ) -> Result<Box<dyn StreamBackend>, String> {
        let mut streams = lock(&self.streams);
        if streams.len() >= self.streams_before_failure.load(Ordering::SeqCst) {
            return Err("stream limit reached".to_string());
        }
        streams.push((ordinal, priority));
        Ok(Box::new(MockStreamFixture))
    }

    fn device_base(&self, ordinal: u32, handle: &RegionHandle) -> Option<Addr> {
        Some(Addr(SEGMENTS_BASE + u64::from(ordinal) * 0x1_0000_0000 + handle.offset()))
    }

    fn devices(&self) -> Result<Vec<GpuDeviceInfo>, String> {
        if self.fail_devices.load(Ordering::SeqCst) {
            return Err("enumeration failed".to_string());
        }
        Ok(lock(&self.devices).clone())
    }

    fn memory_query(&self, _ordinal: u32) -> Arc<dyn MemoryQuery> {
        Arc::new(MockQuery {
            free: Arc::clone(&self.free),
            total: 6 * 1024 * MIBFixture,
        })
    }

    fn probe(&self, ordinal: u32) -> Arc<dyn GpuProbe> {
        let capability = if lock(&self.no_context).contains(&ordinal) {
            None
        } else {
            Some(*lock(&self.compute_capability))
        };
        Arc::new(MockProbe { capability })
    }

    fn reserve_arena(&self, ordinal: u32, arena: Arena) -> Result<AccessRegion, String> {
        if *lock(&self.fail_reserve) == Some(arena.kind) {
            return Err(format!("out of memory for {:?}", arena.kind));
        }
        lock(&self.reserved).push((ordinal, arena.kind));
        self.live.fetch_add(1, Ordering::SeqCst);
        let len = if *lock(&self.shrink) == Some(arena.kind) {
            16
        } else {
            arena.capacity as usize
        };
        let region = Arc::new(MemRegion {
            bytes: Mutex::new(vec![0u8; len]),
            live: Arc::clone(&self.live),
        });
        lock(&self.memory).insert((ordinal, arena.kind), Arc::downgrade(&region));
        Ok(AccessRegion::new(region))
    }

    fn retain_primary_context(&self, ordinal: u32) -> Result<(), String> {
        lock(&self.retained).push(ordinal);
        if lock(&self.fail_retain).contains(&ordinal) {
            return Err(format!("context of device {ordinal} is busy"));
        }
        Ok(())
    }

    fn root_slot(&self, _ordinal: u32) -> Arc<dyn RootSlot> {
        Arc::new(HostRootSlot::new())
    }

    fn table_sink(&self, _ordinal: u32) -> Arc<dyn TableSink> {
        Arc::new(NullSinkFixture)
    }

    fn write_kernel_table(
        &self,
        _ordinal: u32,
        _lane: &mut Lane,
        table: &[u8],
    ) -> Result<u64, String> {
        let mut tables = lock(&self.tables);
        tables.push(table.to_vec());
        Ok(0x2000_0000 + tables.len() as u64 * 0x1000)
    }

    fn write_visible(
        &self,
        ordinal: u32,
        handle: &RegionHandle,
        offset: u64,
        bytes: &[u8],
    ) -> Result<Event, String> {
        let region = lock(&self.memory)
            .get(&(ordinal, ArenaKind::IndexSegments))
            .and_then(Weak::upgrade)
            .ok_or_else(|| "the IndexSegments arena is not reserved".to_string())?;
        let start = (handle.offset() + offset) as usize;
        if start + bytes.len() > region.len() {
            return Err("write beyond the arena".to_string());
        }
        region.write_raw(start, bytes).map_err(|e| e.to_string())?;
        self.visible_writes.fetch_add(1, Ordering::SeqCst);
        let (event, signal) = Event::cpu();
        signal.signal();
        Ok(event)
    }
}
