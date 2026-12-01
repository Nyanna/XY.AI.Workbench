use crate::a::addr::Addr;
use crate::d::addr_layout::AddrLayout;
use crate::c::bindings::Bindings;
use crate::b::region_handle::RegionHandle;
use std::sync::RwLock;

/// Concurrent mapping slot <-> entry reference.
pub(crate) struct SlotAssignment {
    pub(crate) bindings: RwLock<Bindings>,
    pub(crate) layout: AddrLayout,
    pub(crate) region: RegionHandle,
    pub(crate) device_base: Addr,
    pub(crate) slot_count: u32,
}

#[cfg(test)]
#[path = "test/slot_assignment.rs"]
mod tests;
