use crate::c::combination::Combination;
use crate::c::combination_error::CombinationError;
use crate::a::name::Name;
#[cfg(test)]
use crate::h::impl_calibration_store_resolve::impl_calibration_store_resolve::tests::cfg_calibration::cfgCalibration;

pub(crate) fn comb(pairs: &[(&str, &str)]) -> Combination {
    Combination::from_values(cfgCalibration(pairs)).unwrap()
}
