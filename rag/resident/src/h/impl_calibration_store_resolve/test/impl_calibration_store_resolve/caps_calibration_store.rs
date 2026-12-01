use crate::c::capability_set::CapabilitySet;
use crate::a::name::Name;
use crate::c::batch_size_capability::batch_sizeCapability;
use crate::c::tile_size::tile_size;

pub(crate) fn capsCalibrationStore() -> CapabilitySet {
    CapabilitySet::new()
        .with(crate::c::batch_size_capability::batch_sizeCapability(), "1")
        .with(crate::c::batch_size_capability::batch_sizeCapability(), "8")
        .with(crate::c::tile_size::tile_size(), "16")
}
