use crate::c::combination::Combination;
use crate::g::run_calibration::run_calibration::tests::mock_backend_calibration::MockBackendCalibration;
use crate::g::run_calibration::run_calibration::tests::bt_::bt;

pub(crate) fn backendCalibration() -> MockBackendCalibration {
    MockBackendCalibration::new(vec![(bt("1", "16"), 0.01, 200), (bt("8", "16"), 0.01, 100),])
}
