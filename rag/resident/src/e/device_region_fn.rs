use crate::a::arena_kind::ArenaKind;
use crate::c::device_region::DeviceRegion;
use crate::d::device_regions::DeviceRegions;
use crate::a::lock::lock;
use std::result::Result;
use std::string::String;
use std::sync::Arc;
use std::sync::Weak;

pub(crate) fn device_region(
    regions: &DeviceRegions,
    ordinal: u32,
    kind: ArenaKind,
) -> Result<Arc<DeviceRegion>, String> {
    lock(regions)
        .get(&(ordinal, kind))
        .and_then(Weak::upgrade)
        .ok_or_else(|| format!("the {kind:?} arena of device {ordinal} is not reserved"))
}
