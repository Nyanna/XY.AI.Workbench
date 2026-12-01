use crate::c::combination::Combination;
#[cfg(test)]
use crate::h::impl_calibration_store_resolve::a::impl_combination_from_values::tests::mock_backend_calibration::MockBackendCalibration;
use std::iter::IntoIterator;
use std::iter::Iterator;
use std::option::Option::None;
use std::vec::Vec;

impl MockBackendCalibration {
    pub(crate) fn new(entries: Vec<(Combination, f64, u64)>) -> Self {
        MockBackendCalibration {
            table: entries.into_iter().map(|(c, d, t)| (c, (d, t))).collect(),
            fatal_on: None,
            unavailable_time: false,
        }
    }
}
