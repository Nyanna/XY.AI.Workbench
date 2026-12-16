use crate::e::measure_error::MeasureError;
use crate::a::probe_error::ProbeError;
use crate::e::measure_error::MeasureError::Capability;
use crate::e::measure_error::MeasureError::Config;
use crate::a::probe_error::ProbeError::Failed;
use crate::a::probe_error::ProbeError::Fatal;
use crate::a::probe_error::ProbeError::Unavailable;
use std::string::ToString;

pub(crate) fn probe_error(error: MeasureError) -> ProbeError {
    match error {
        Capability(_) => Unavailable,
        Config(text) => Fatal(text),
        other => Failed(other.to_string()),
    }
}
