use crate::g::address_map::AddressMap;
use crate::f::entry_address::EntryAddress;
use crate::e::gpu_manager_error::GpuManagerError;
use crate::l::inner_state::InnerState;
use crate::b::map_error::MapError;
use crate::b::region_handle::RegionHandle;
use crate::c::segment_table::SegmentTable;
use log::error;
use std::clone::Clone;
use std::result::Result::Err;

impl InnerState {
    /// Puts a segment back into table and, if it was removed there, into the map.
    pub(crate) fn restore(&self, entry: &EntryAddress, region: RegionHandle, map_removed: bool) {
        if let Err(e) = self.publish_table(|table| table.add(region)) {
            log::error!("gpu_manager: table restore failed: {e}");
        }
        if map_removed {
            if let Err(e) = self.publish_map(|map| map.add(entry.clone())) {
                log::error!("gpu_manager: mapping restore failed: {e}");
            }
        }
    }
}
