use crate::a::batch::Batch;
use crate::a::calibration_status::CalibrationStatus;
use crate::a::fingerprint::Fingerprint;
use crate::a::precision::Precision;
use crate::a::profile_selector::ProfileSelector;
use crate::a::validity_kind::ValidityKind::{ExecutionFailed, NonFinite, Valid};
use crate::b::validity::Validity;
use crate::c::calibration_config::CalibrationConfig;
use crate::c::combination::Combination;
use crate::c::deviation_outcome::DeviationOutcome;
use crate::c::deviation_outcome::DeviationOutcome::{Incompatible, Measured};
use crate::c::precision_profile::PrecisionProfile;
use crate::d::model_revision::model_revision;
use crate::e::calibration_request::CalibrationRequest;
use crate::e::measure_error::MeasureError;
use crate::e::measure_error::MeasureError::{Compute, Config};
use crate::f::measure::Measure;
use crate::g::resource_calibration::ResourceCalibration;
use crate::h::calibrate_record::calibrate_record::calibrate_record;
use crate::g::measure_backend::MeasureBackend;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::{Duration, Instant};
use crate::a::d_type_d::DTypeD;
use crate::a::d_type_d::DTypeD::{F16, F32};
use crate::c::capability_set::CapabilitySet;
use crate::c::model_descriptor::ModelDescriptor;
use crate::a::time_probe::TimeProbe;
use crate::a::time_probe::TimeProbe::Time;
const AXIS: &str = "encoder_compute";
const MAX_DEVIATION: f64 = 0.02;
const FIXTURE_SHAPES: [(usize, usize); 2] = [(1, 8), (4, 24)];
pub(crate) struct EncoderProfiles {
    pub(crate) cache: ResourceCalibration,
    pub(crate) model: Arc<ModelDescriptor>,
    fp16: bool,
    selector: ProfileSelector,
}
impl EncoderProfiles {
    pub(crate) fn new(
        directory: PathBuf,
        mut fingerprint: Fingerprint,
        model: Arc<ModelDescriptor>,
        fp16: bool,
    ) -> Result<Self, String> {
        fingerprint.model_revision = model_revision(&model)?;
        let identity = fingerprint.execution;
        fingerprint.execution = format!(
            "resident-encoder-v1;{identity};fp16={fp16};dim={};max_seq={};pool={:?};norm={:?};storage={:?};shapes={FIXTURE_SHAPES:?};l2={MAX_DEVIATION}",
            model.dimension, model.max_seq_len, model.pooling, model.normalization, model
            .storage_dtype,
        );
        let supports: fn(&PrecisionProfile) -> bool = if fp16 {
            supports_gpu_encoder
        } else {
            supports_fp32_encoder
        };
        Ok(Self {
            cache: ResourceCalibration::new(directory, fingerprint, false, supports),
            model,
            fp16,
            selector: ProfileSelector::new(),
        })
    }
    pub(crate) fn activate<F>(&self, execute: F) -> Result<(), String>
    where
        F: Fn(DTypeD, &Batch) -> Result<Vec<Vec<f32>>, String> + Send + Sync + 'static,
    {
        self.cache
            .activate(|fingerprint| {
                let mut capabilities = CapabilitySet::new();
                capabilities.add(AXIS, "f32");
                if self.fp16 {
                    capabilities.add(AXIS, "f16");
                }
                let fixtures: Vec<_> = FIXTURE_SHAPES
                    .into_iter()
                    .map(|(rows, seq_len)| {
                        let seq_len = seq_len.min(self.model.max_seq_len);
                        Batch {
                            rows,
                            seq_len,
                            input_ids: (0..rows * seq_len)
                                .map(|i| (16 + i % 97) as u32)
                                .collect(),
                            attention_mask: (0..rows * seq_len)
                                .map(|i| u32::from(
                                    i % seq_len < seq_len.saturating_sub(i / seq_len),
                                ))
                                .collect(),
                            positions: (0..rows as u32).collect(),
                        }
                    })
                    .collect();
                let reference = fixtures
                    .iter()
                    .map(|batch| execute(F32, batch))
                    .collect::<Result<Vec<_>, _>>()?;
                let measure = EncoderMeasure {
                    execute,
                    fixtures,
                    reference,
                    dimension: self.model.dimension,
                };
                calibrate_record(
                        &CalibrationRequest {
                            fingerprint: fingerprint.clone(),
                            model: (*self.model).clone(),
                            capabilities,
                            backend: Arc::new(MeasureBackend::new(Arc::new(measure))),
                            config: CalibrationConfig {
                                max_deviation: MAX_DEVIATION,
                                full_product: true,
                                max_attempts: 4,
                                max_duration: Some(Duration::from_secs(3)),
                                total_budget: Some(Duration::from_secs(12)),
                                ..CalibrationConfig::default()
                            },
                        },
                    )
                    .map_err(|error| format!("encoder calibration: {error}"))
            })?;
        Ok(())
    }
    pub(crate) fn select(
        &self,
        wish: Precision,
    ) -> Result<(DTypeD, Precision, CalibrationStatus, usize), String> {
        let active = self.cache.ready()?;
        let profiles = &active.record.profiles;
        let profile = self
            .selector
            .select(wish, profiles)
            .map_err(|e| format!("encoder profile: {e:?}"))?;
        let dtype = if supports_fp32_encoder(profile) {
            F32
        } else if self.fp16 && supports_gpu_encoder(profile) {
            F16
        } else {
            return Err("the measured encoder configuration is not registered".into());
        };
        Ok((dtype, profile.position, active.status, profiles.len()))
    }
}
fn supports_fp32_encoder(profile: &PrecisionProfile) -> bool {
    profile.config.len() == 1
        && profile
            .config
            .iter()
            .any(|(axis, value)| axis.as_str() == AXIS && value.as_str() == "f32")
}
fn supports_gpu_encoder(profile: &PrecisionProfile) -> bool {
    supports_fp32_encoder(profile)
        || (profile.config.len() == 1
            && profile
                .config
                .iter()
                .any(|(axis, value)| axis.as_str() == AXIS && value.as_str() == "f16"))
}
struct EncoderMeasure<F> {
    execute: F,
    fixtures: Vec<Batch>,
    reference: Vec<Vec<Vec<f32>>>,
    dimension: usize,
}
impl<F> Measure for EncoderMeasure<F>
where
    F: Fn(DTypeD, &Batch) -> Result<Vec<Vec<f32>>, String> + Send + Sync,
{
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
fn encoder_dtype(combo: &Combination) -> Result<DTypeD, MeasureError> {
    match combo
        .values()
        .iter()
        .find(|(axis, _)| axis.as_str() == AXIS)
        .map(|(_, value)| value.as_str())
    {
        Some("f32") => Ok(F32),
        Some("f16") => Ok(F16),
        _ => Err(Config("unknown encoder compute dtype".into())),
    }
}
#[cfg(test)]
#[path = "test/encoder_profiles.rs"]
mod tests;
