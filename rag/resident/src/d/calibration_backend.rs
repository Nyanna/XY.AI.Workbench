use crate::c::combination::Combination;
use crate::a::probe_error::ProbeError;
use std::marker::Send;
use std::marker::Sync;
use std::result::Result;
use std::time::Duration;

pub(crate) trait CalibrationBackend: Send + Sync {
    fn deviation(&self, c: &Combination, seq_lens: &[usize]) -> Result<f64, ProbeError>;
    fn time(
        &self,
        c: &Combination,
        seq_lens: &[usize],
        window: Duration,
        chunk_budget: Duration,
    ) -> Result<Duration, ProbeError>;
}
