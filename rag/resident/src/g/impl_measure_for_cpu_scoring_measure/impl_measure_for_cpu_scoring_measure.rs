use crate::a::time_probe::TimeProbe::Time;
use crate::a::validity_kind::ValidityKind::NonFinite;
use crate::a::validity_kind::ValidityKind::Valid;
use crate::c::deviation_outcome::DeviationOutcome::Incompatible;
use crate::c::deviation_outcome::DeviationOutcome::Measured;
use crate::c::combination::Combination;
use crate::a::cpu_score_kernel::CpuScoreKernel;
use crate::b::cpu_scoring_measure::CpuScoringMeasure;
use crate::c::deviation_outcome::DeviationOutcome;
use crate::f::measure::Measure;
use crate::e::measure_error::MeasureError;
use crate::a::rows_cpu::ROWSCpu;
use crate::a::time_probe::TimeProbe;
use crate::b::validity::Validity;
use crate::g::impl_measure_for_cpu_scoring_measure::a::cosine_wide::cosine_wide;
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

impl Measure for CpuScoringMeasure {
    fn deviation(&self, combo: &Combination) -> Result<DeviationOutcome, MeasureError> {
        let kernel = self.kernel(combo)?;
        let mut out = [0.0; ROWSCpu];
        let mut deviation = 0.0f64;
        for query in &self.queries {
            kernel.score(query, &self.rows, query.len(), &mut out);
            for (row, value) in self.rows.chunks_exact(query.len()).zip(out) {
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
        let mut out = [0.0; ROWSCpu];
        let started = Instant::now();
        let mut count = 0;
        while count < 128 && (count < 3 || started.elapsed() < Duration::from_millis(2))
        {
            let query = &self.queries[count % self.queries.len()];
            kernel.score(query, &self.rows, query.len(), black_box(&mut out));
            black_box(&out);
            count += 1;
        }
        Ok(Time(started.elapsed().as_secs_f64() * 1e9 / count as f64))
    }
}
