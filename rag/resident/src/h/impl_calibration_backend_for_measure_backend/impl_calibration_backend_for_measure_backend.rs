use crate::d::calibration_backend::CalibrationBackend;
use crate::c::combination::Combination;
use crate::c::deviation_outcome::DeviationOutcome;
use crate::f::measure::Measure;
use crate::g::measure_backend::MeasureBackend;
use crate::e::measure_error::MeasureError;
use crate::a::probe_error::ProbeError;
use crate::a::time_probe::TimeProbe;
use crate::b::validity::Validity;
use crate::a::validity_kind::ValidityKind;
use std::clone::Clone;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;
use std::string::ToString;
use std::time::Duration;
use crate::a::probe_error::ProbeError::Failed;
use crate::a::probe_error::ProbeError::Fatal;
use crate::a::probe_error::ProbeError::Rejected;
use crate::a::probe_error::ProbeError::Unavailable;
use crate::a::time_probe::TimeProbe::Time;
use crate::c::deviation_outcome::DeviationOutcome::Incompatible;
use crate::c::deviation_outcome::DeviationOutcome::Measured;
use crate::e::measure_error::MeasureError::Capability;
use crate::e::measure_error::MeasureError::Config;

impl CalibrationBackend for MeasureBackend {
    fn deviation(&self, c: &Combination, seq_lens: &[usize]) -> Result<f64, ProbeError> {
        match self.measure.deviation(&with_lengths(c, seq_lens)) {
            Ok(Measured { deviation, .. }) => Ok(deviation),
            Ok(Incompatible { validity }) => {
                Err(
                    Rejected(
                        format!("{:?}: {}", validity.kind, validity.text),
                    ),
                )
            }
            Err(e) => Err(probe_error(e)),
        }
    }

    fn time(
        &self,
        c: &Combination,
        seq_lens: &[usize],
        _window: Duration,
        _chunk_budget: Duration,
    ) -> Result<Duration, ProbeError> {
        match self.measure.time_probe(&with_lengths(c, seq_lens)) {
            Ok(Time(ns)) if ns.is_finite() && ns >= 0.0 => {
                Duration::try_from_secs_f64(ns / NANOS_PER_SECOND)
                    .map_err(|e| Failed(e.to_string()))
            }
            Ok(Time(ns)) => {
                Err(Failed(format!("invalid time {ns}")))
            }
            Ok(TimeProbe::Interrupted) => Err(ProbeError::Interrupted),
            Err(e) => Err(probe_error(e)),
        }
    }
}

const NANOS_PER_SECOND: f64 = 1e9;

fn probe_error(error: MeasureError) -> ProbeError {
    match error {
        Capability(_) => Unavailable,
        Config(text) => Fatal(text),
        other => Failed(other.to_string()),
    }
}

fn with_lengths(c: &Combination, seq_lens: &[usize]) -> Combination {
    c.clone().with_seq_lens(seq_lens.to_vec())
}
