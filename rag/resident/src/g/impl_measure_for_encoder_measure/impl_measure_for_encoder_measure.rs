use crate::a::batch::Batch;
use crate::c::combination::Combination;
use crate::a::d_type_d::DTypeD;
use crate::c::deviation_outcome::DeviationOutcome;
use crate::b::encoder_measure::EncoderMeasure;
use crate::f::measure::Measure;
use crate::e::measure_error::MeasureError;
use crate::a::time_probe::TimeProbe;
use crate::b::validity::Validity;
use crate::g::impl_measure_for_encoder_measure::a::encoder_dtype::encoder_dtype;
use crate::c::deviation_outcome::DeviationOutcome::Incompatible;
use crate::c::deviation_outcome::DeviationOutcome::Measured;
use crate::e::measure_error::MeasureError::Compute;
use crate::a::time_probe::TimeProbe::Time;
use crate::a::validity_kind::ValidityKind::ExecutionFailed;
use crate::a::validity_kind::ValidityKind::NonFinite;
use crate::a::validity_kind::ValidityKind::Valid;
use std::convert::From;
use std::convert::Into;
use std::iter::Iterator;
use std::marker::Send;
use std::marker::Sync;
use std::ops::Fn;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;
use std::string::String;
use std::time::Instant;
use std::vec::Vec;

impl<F> Measure for EncoderMeasure<F>
where
    F: Fn(DTypeD, &Batch) -> Result<Vec<Vec<f32>>, String> + Send + Sync, {
    fn deviation(&self, combo: &Combination) -> Result<DeviationOutcome, MeasureError> {
        let dtype = encoder_dtype(combo)?;
        let mut deviation = 0.0f64;
        for (batch, reference) in self.fixtures.iter().zip(&self.reference) {
            let actual = match (self.execute)(dtype, batch) {
                Ok(actual) => actual,
                Err(text) => {
                    return Ok(Incompatible {
                        validity: Validity {
                            kind: ExecutionFailed,
                            text,
                        },
                    });
                }
            };
            if actual.len() != batch.rows || reference.len() != batch.rows
                || actual.iter().chain(reference).any(|row| row.len() != self.dimension)
            {
                return Err(
                    Compute(
                        "encoder calibration output shape does not match the model"
                            .into(),
                    ),
                );
            }
            for (row, want) in actual.iter().zip(reference) {
                let error = row
                    .iter()
                    .zip(want)
                    .map(|(&actual, &want)| {
                        (f64::from(actual) - f64::from(want)).powi(2)
                    })
                    .sum::<f64>()
                    .sqrt();
                if !error.is_finite() {
                    return Ok(Incompatible {
                        validity: Validity {
                            kind: NonFinite,
                            text: "non-finite encoder output".into(),
                        },
                    });
                }
                deviation = deviation.max(error);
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
        let dtype = encoder_dtype(combo)?;
        let start = Instant::now();
        for batch in &self.fixtures {
            (self.execute)(dtype, batch).map_err(Compute)?;
        }
        Ok(Time(start.elapsed().as_secs_f64() * 1e9))
    }
}
