use crate::d::calibration_backend::CalibrationBackend;
use crate::c::combination::Combination;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_notification_topology_new::impl_notification_topology_new::tests::probe_backend::ProbeBackend;
use crate::a::probe_error::ProbeError;
use std::result::Result::Ok;
use std::result::Result;
use std::time::Duration;

impl CalibrationBackend for ProbeBackend {
    fn deviation(
        &self,
        _c: &Combination,
        _seq_lens: &[usize],
    ) -> Result<f64, ProbeError> {
        self.note();
        Ok(0.0)
    }

    fn time(
        &self,
        _c: &Combination,
        _seq_lens: &[usize],
        _window: Duration,
        _chunk_budget: Duration,
    ) -> Result<Duration, ProbeError> {
        self.note();
        Ok(Duration::from_micros(100))
    }
}
