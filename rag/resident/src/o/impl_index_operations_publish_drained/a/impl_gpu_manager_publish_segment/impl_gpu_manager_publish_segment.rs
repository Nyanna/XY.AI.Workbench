use crate::a::addr::Addr;
use crate::g::address_map::AddressMap;
use crate::f::entry_address::EntryAddress;
use crate::a::entry_id::EntryId;
use crate::b::entry_ref::EntryRef;
use crate::a::evict_key::EvictKey;
use crate::i::eviction::Eviction;
use crate::m::gpu_manager::GpuManager;
use crate::e::gpu_manager_error::GpuManagerError;
use crate::k::gpu_services::GpuServices;
use crate::l::inner_state::InnerState;
use crate::c::loaded_binding::LoadedBinding;
use crate::g::loaded_segment_types::LoadedSegmentTypes;
use crate::i::manifest::Manifest;
use crate::j::manifest_store::ManifestStore;
use crate::b::map_error::MapError;
use crate::h::mapping_store::MappingStore;
use crate::g::record::RecordRecord;
use crate::b::region_handle::RegionHandle;
use crate::c::segment::Segment;
use crate::a::segment_id::SegmentId;
use crate::c::segment_spec::SegmentSpec;
use crate::c::segment_table::SegmentTable;
use crate::c::segment_view::SegmentView;
use crate::f::segment_writer::SegmentWriter;
use crate::e::slot_assignment::SlotAssignment;
use crate::a::slot_kernel::SlotKernel;
use crate::b::slot_ref::SlotRef;
use crate::a::slot_states::SlotStates;
use crate::a::stamp::Stamp;
use crate::j::state_state::StateState;
use crate::a::structure_guard::StructureGuard;
use crate::a::structure_lock::StructureLock;
use crate::a::tier_eviction::TierEviction;
use crate::c::track_spec::TrackSpec;
use crate::d::update_queue::UpdateQueue;
use crate::a::lock::lock;
use log::error;
use log::info;
use std::clone::Clone;
use std::ops::Deref;
use std::option::Option::Some;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;
use std::sync::Arc;
use std::time::Instant;
use crate::a::tier_eviction::TierEviction::Vram;
use crate::e::gpu_manager_error::GpuManagerError::Mapping;

impl GpuManager {
    /// Makes a filled segment visible: table, mapping, manifest, eviction tracking, binds.
    pub(crate) fn publish_segment(
        &self,
        seg: LoadedSegmentTypes,
    ) -> Result<SegmentId, GpuManagerError> {
        let inner = &*self.inner;
        let _structure = inner.services.structure_lock().lock();
        let id = SegmentId(lock(&inner.state).next_id);
        let region = seg.segment.region;
        let first_slot = match inner.first_slot_of(&seg) {
            Ok(first) => first,
            Err(e) => {
                inner.abandon(&seg, true);
                return Err(e);
            }
        };
        let entry = match EntryAddress::new(
            id,
            seg.view,
            seg.device_base,
            Arc::clone(&seg.states),
            Arc::clone(&seg.assignment),
        ) {
            Ok(entry) => entry,
            Err(e) => {
                inner.abandon(&seg, true);
                return Err(Mapping(e));
            }
        };
        let precheck = inner
            .services
            .mapping_store()
            .next()
            .and_then(|mut map| map.add(entry.clone()));
        if let Err(e) = precheck {
            inner.abandon(&seg, true);
            return Err(Mapping(e));
        }
        let table_epoch = match inner.publish_table(|table| table.add(region)) {
            Ok(epoch) => epoch,
            Err(e) => {
                inner.abandon(&seg, true);
                return Err(e);
            }
        };
        let map_epoch = match inner.publish_map(|map| map.add(entry.clone())) {
            Ok(epoch) => epoch,
            Err(e) => {
                inner.rollback_table(&seg.segment);
                inner.abandon(&seg, false);
                return Err(e);
            }
        };
        let manifest = inner
            .manifest_specs(&[], Some((id, &seg.view, seg.device_base)))
            .and_then(|specs| inner.publish_manifest(&specs));
        if let Err(e) = manifest {
            match inner
                .publish_map(|map| {
                    map.remove(id);
                    Ok(())
                })
            {
                Ok(_) => inner.rollback_table(&seg.segment),
                Err(re) => {
                    error!(
                        "gpu_manager: mapping rollback failed, region kept: {re}"
                    );
                }
            }
            inner.abandon(&seg, false);
            return Err(e);
        }
        let LoadedSegmentTypes {
            segment,
            view,
            device_base,
            states,
            assignment,
            bindings,
            writer,
        } = seg;
        {
            let mut state = lock(&inner.state);
            state
                .records
                .push(RecordRecord {
                    id,
                    segment,
                    view,
                    device_base,
                    states,
                    assignment,
                    writer,
                    first_slot,
                });
            state.next_id += 1;
            state.table_version += 1;
        }
        inner
            .services
            .eviction()
            .track(
                EvictKey(id.0),
                TrackSpec {
                    tier: Vram,
                    segment: id,
                    region,
                    size: region.len(),
                    reload_cost: region.len() as f64,
                    summary: false,
                },
                Instant::now(),
            );
        let updates = inner.services.updates();
        for binding in &bindings {
            updates
                .push_bind(
                    binding.entry,
                    SlotRef {
                        segment: id,
                        slot: binding.slot,
                    },
                    binding.stamp,
                );
        }
        {
            let mut state = lock(&inner.state);
            for binding in &bindings {
                state.in_flight.remove(&binding.entry.entry);
            }
            state.first_slots.remove(&region);
        }
        info!(
            "gpu_manager: segment {} published (table epoch {table_epoch}, map epoch {map_epoch}, \
             manifest generation {})",
            id.0, inner.services.manifests().current().generation()
        );
        Ok(id)
    }
}
