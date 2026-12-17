use crate::c::combination::Combination;
use crate::a::cpu_score_kernel::CpuScoreKernel;
use crate::b::cpu_scoring_measure::CpuScoringMeasure;
use crate::c::deviation_outcome::DeviationOutcome;
use crate::f::measure::Measure;
use crate::e::measure_error::MeasureError;
use crate::a::time_probe::TimeProbe;
use crate::b::validity::Validity;
use crate::g::impl_measure_for_cpu_scoring_measure::a::cosine_wide::cosine_wide;
use crate::c::deviation_outcome::DeviationOutcome::Incompatible;
use crate::c::deviation_outcome::DeviationOutcome::Measured;
use crate::a::time_probe::TimeProbe::Time;
use crate::a::validity_kind::ValidityKind::NonFinite;
use crate::a::validity_kind::ValidityKind::Valid;
use std::cmp::PartialOrd;
use std::convert::From;
use std::hint::black_box;
use std::iter::Iterator;
use std::result::Result::Ok;
use std::result::Result;
use std::string::String;
use std::string::ToString;
use std::time::Duration;
use std::time::Instant;
use crate::b::score_cpu_row::score_cpu_row;
impl Measure for CpuScoringMeasure {
    fn deviation(&self, combo: &Combination) -> Result<DeviationOutcome, MeasureError> {
        let kernel = self.kernel(combo)?;
        let mut deviation = 0.0f64;
        for query in &self.queries {
            for row in self.rows.chunks_exact(query.len()) {
                let value = score_cpu_row(kernel, query, row);
                if !value.is_finite() {
                    return Ok(Incompatible {
                        validity: Validity {
                            kind: NonFinite,
                            text: "non-finite cosine score".to_string(),
                        },
                    });
                }
                deviation = deviation
                    .max(f64::from((value - cosine_wide(query, row)).abs()));
            }
        }
        Ok(Measured {
            deviation,
            validity: Validity {
                kind: Valid,
                text: String::new(),
            },
        })
    }
    fn time_probe(&self, combo: &Combination) -> Result<TimeProbe, MeasureError> {
        let kernel = self.kernel(combo)?;
        let started = Instant::now();
        let mut count = 0;
        while count < 128 && (count < 3 || started.elapsed() < Duration::from_millis(2))
        {
            let query = &self.queries[count % self.queries.len()];
            for row in self.rows.chunks_exact(query.len()) {
                black_box(score_cpu_row(kernel, query, row));
            }
            count += 1;
        }
        Ok(Time(started.elapsed().as_secs_f64() * 1e9 / count as f64))
    }
}
