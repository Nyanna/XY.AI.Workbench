use crate::a::clock::Clock;
use crate::e::cpu_measurer::CpuMeasurer;
use crate::b::hooks::Hooks;
use crate::e::measure_error::MeasureError;
use std::mem::drop;
use std::result::Result::Ok;
use std::result::Result;
use crate::e::measure_error::MeasureError::Compute;

impl CpuMeasurer {
    /// Duration of one scan in ns, taken from the clock.
    pub(crate) fn timed_pass(&self, n: usize) -> Result<f64, MeasureError> {
        let begin = self.hooks.clock.now_ns();
        let scores = self.scan(n).map_err(Compute)?;
        let end = self.hooks.clock.now_ns();
        drop(scores);
        Ok(end.saturating_sub(begin) as f64)
    }
}
