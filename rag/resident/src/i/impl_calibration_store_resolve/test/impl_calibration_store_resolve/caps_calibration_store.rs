use crate::c::capability_set::CapabilitySet;
use crate::a::name::Name;
use crate::c::batch_size_capability::batch_sizeCapability;
use crate::c::tile_size::tile_size;

pub(crate) fn capsCalibrationStore() -> CapabilitySet {
    CapabilitySet::new()
        .with(batch_sizeCapability(), "1")
        .with(batch_sizeCapability(), "8")
        .with(tile_size(), "16")
}
