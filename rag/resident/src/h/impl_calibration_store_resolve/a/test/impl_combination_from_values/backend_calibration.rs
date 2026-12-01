use crate::c::combination::Combination;
#[cfg(test)]
use crate::h::impl_calibration_store_resolve::a::impl_combination_from_values::tests::mock_backend_calibration::MockBackendCalibration;
#[cfg(test)]
use crate::h::impl_calibration_store_resolve::a::impl_combination_from_values::tests::bt_::bt;

pub(crate) fn backendCalibration() -> MockBackendCalibration {
    MockBackendCalibration::new(vec![(bt("1", "16"), 0.01, 200), (bt("8", "16"), 0.01, 100),])
}
