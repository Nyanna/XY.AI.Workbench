use crate::a::addr::Addr;
use crate::m::gpu_manager::GpuManager;
use crate::e::gpu_manager_error::GpuManagerError;
use crate::k::gpu_services::GpuServices;
use crate::l::inner_state::InnerState;
use crate::e::lane::Lane;
use crate::g::record::RecordRecord;
use crate::q::impl_batch_runner_for_gpu_score_runner::a::impl_gpu_manager_sync_to_vram::a::segment_entry::SegmentEntry;
use crate::c::segment_view::SegmentView;
use crate::a::slot_class::SlotClass;
use crate::j::state_state::StateState;
use crate::a::vram_table::VramTable;
use crate::q::impl_batch_runner_for_gpu_score_runner::a::impl_gpu_manager_sync_to_vram::b::encode_segment_table::encode_segment_table::encode_segment_table;
use crate::a::lock::lock;
use std::convert::From;
use std::iter::Iterator;
use std::ops::Deref;
use std::ops::DerefMut;
use std::option::Option::Some;
use std::result::Result::Ok;
use std::result::Result;
use std::vec::Vec;
use crate::e::gpu_manager_error::GpuManagerError::VramSync;

impl GpuManager {
    /// Writes the segment table if the published records changed since the last sync.
    /// The caller syncs on a lane before it starts work on that lane.
    pub(crate) fn sync_to_vram(&self, lane: &mut Lane) -> Result<VramTable, GpuManagerError> {
        let inner = &*self.inner;
        let mut cache = lock(&inner.sync);
        let (version, entries) = {
            let state = lock(&inner.state);
            let entries: Vec<SegmentEntry> = state
                .records
                .iter()
                .map(|r| SegmentEntry {
                    base: r.device_base.0,
                    lens_addr: 0,
                    stride_bytes: u64::from(r.view.slot_bytes()),
                    first_slot: r.first_slot,
                    slot_count: r.view.slot_count(),
                    pad_len: r.view.class().max_tokens(),
                    _reserved: 0,
                })
                .collect();
            (state.table_version, entries)
        };
        if let Some(table) = *cache {
            if table.version == version {
                return Ok(table);
            }
        }
        let table = if entries.is_empty() {
            VramTable {
                segments_addr: 0,
                segment_count: 0,
                version,
            }
        } else {
            let bytes = encode_segment_table(&entries);
            let segments_addr = inner
                .services
                .write_kernel_table(lane, &bytes)
                .map_err(VramSync)?;
            VramTable {
                segments_addr,
                segment_count: entries.len() as u32,
                version,
            }
        };
        *cache = Some(table);
        Ok(table)
    }
}
