use crate::c::combination::Combination;
use crate::c::combination_error::CombinationError;
use crate::a::name::Name;
use crate::c::batch_size_capability::batch_sizeCapability;
#[cfg(test)]
use crate::h::impl_calibration_backend_for_measure_backend::a::impl_combination_with_seq_lens::tests::no_precision::no_precision;
use crate::e::preflight::preflight;
use crate::c::tile_size::tile_size;
use std::result::Result::Ok;

#[test]
fn preflight_ignores_other_axes() {
    let c = Combination::new()
        .with(crate::c::tile_size::tile_size(), "zzz")
        .unwrap()
        .with(crate::c::batch_size_capability::batch_sizeCapability(), "2")
        .unwrap();
    assert_eq!(preflight(& c, 6, no_precision), Ok((2, ())));
}
