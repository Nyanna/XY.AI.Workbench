use crate::e::gpu_manager_error::GpuManagerError::Mapping;
use crate::e::gpu_manager_error::GpuManagerError::UnknownSegment;
use crate::a::addr::Addr;
use crate::g::address_map::AddressMap;
use crate::f::entry_address::EntryAddress;
use crate::a::entry_id::EntryId;
use crate::a::evict_key::EvictKey;
use crate::i::eviction::Eviction;
use crate::m::gpu_manager::GpuManager;
use crate::e::gpu_manager_error::GpuManagerError;
use crate::k::gpu_services::GpuServices;
use crate::l::inner_state::InnerState;
use crate::b::map_error::MapError;
use crate::g::record_record::RecordRecord;
use crate::b::region_handle::RegionHandle;
use crate::r::impl_residency_backend_for_index_operations::a::released_segment::ReleasedSegment;
use crate::c::segment::Segment;
use crate::a::segment_id::SegmentId;
use crate::c::segment_spec::SegmentSpec;
use crate::c::segment_table::SegmentTable;
use crate::c::segment_view::SegmentView;
use crate::e::slot_assignment::SlotAssignment;
use crate::a::slot_states::SlotStates;
use crate::j::state_state::StateState;
use crate::a::structure_guard::StructureGuard;
use crate::a::structure_lock::StructureLock;
use crate::a::lock::lock;
use log::info;
use std::clone::Clone;
use std::cmp::PartialEq;
use std::iter::Iterator;
use std::ops::Deref;
use std::option::Option::None;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;
use std::sync::Arc;

impl GpuManager {
    /// Removes a published segment and cleans up its residency.
    pub(crate) fn release_segment(
        &self,
        id: SegmentId,
    ) -> Result<ReleasedSegment, GpuManagerError> {
        let inner = &*self.inner;
        let _structure = inner.services.structure_lock().lock();
        let (segment, entry) = {
            let state = lock(&inner.state);
            let record = state
                .records
                .iter()
                .find(|r| r.id == id)
                .ok_or(UnknownSegment(id.0))?;
            let entry = EntryAddress::new(
                    id,
                    record.view,
                    record.device_base,
                    Arc::clone(&record.states),
                    Arc::clone(&record.assignment),
                )
                .map_err(Mapping)?;
            (record.segment, entry)
        };
        let region = segment.region;
        let table_epoch = inner
            .publish_table(|table| {
                table.remove(&region);
            })?;
        let removed = inner
            .publish_map(|map| {
                map.remove(id);
                Ok(())
            });
        if let Err(e) = removed {
            inner.restore(&entry, region, false);
            return Err(e);
        }
        let manifest = inner
            .manifest_specs(&[id], None)
            .and_then(|specs| inner.publish_manifest(&specs));
        if let Err(e) = manifest {
            inner.restore(&entry, region, true);
            return Err(e);
        }
        inner.services.eviction().remove(EvictKey(id.0));
        let cleared = inner.cleanup_segment(id);
        lock(&inner.deferred).push((segment, table_epoch));
        info!(
            "gpu_manager: segment {} released, {} entries cleared", id.0, cleared.len()
        );
        Ok(ReleasedSegment {
            id,
            region,
            cleared,
        })
    }
}
