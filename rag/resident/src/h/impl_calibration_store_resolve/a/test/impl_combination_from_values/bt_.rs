use crate::c::combination::Combination;
use crate::c::combination_error::CombinationError;
use crate::a::name::Name;
use crate::b::value_capability::ValueCapability;
use crate::c::batch_size_capability::batch_sizeCapability;
use crate::c::tile_size::tile_size;

pub(crate) fn bt(batch: &str, tile: &str) -> Combination {
    Combination::new()
        .with(crate::c::batch_size_capability::batch_sizeCapability(), ValueCapability::new(batch))
        .unwrap()
        .with(crate::c::tile_size::tile_size(), ValueCapability::new(tile))
        .unwrap()
}
