use std::hint::black_box;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::{Duration, Instant};
use crate::a::cpu_score_kernel::CpuScoreKernel;
use crate::a::d_type::DTypeD;
use crate::a::dot_cpu::dotCpu;
use crate::a::fingerprint::Fingerprint;
use crate::a::precision::Precision;
use crate::a::profile_selector::ProfileSelector;
use crate::a::time_probe::TimeProbe;
use crate::a::validity_kind::ValidityKind;
use crate::b::validity::Validity;
use crate::c::calibration_config::CalibrationConfig;
use crate::c::capability_set::CapabilitySet;
use crate::c::combination::Combination;
use crate::c::deviation_outcome::DeviationOutcome;
use crate::c::model_descriptor::ModelDescriptor;
use crate::c::precision_profile::PrecisionProfile;
use crate::d::cpu_kernel_register::CpuKernelRegister;
use crate::e::measure_error::MeasureError;
use crate::f::measure::Measure;
use crate::g::measure_backend::MeasureBackend;
use crate::h::impl_calibration_store_resolve::a::calibration_request::CalibrationRequest;
use crate::h::impl_calibration_store_resolve::c::impl_calibration_store_request_calibration::a::calibrate_record::calibrate_record::calibrate_record;
use crate::h::resource_calibration::{
    model_revision, CalibrationStatus, ResourceCalibration,
};
use crate::a::time_probe::TimeProbe::Time;
use crate::a::validity_kind::ValidityKind::NonFinite;
use crate::a::validity_kind::ValidityKind::Valid;
use crate::c::deviation_outcome::DeviationOutcome::Incompatible;
use crate::c::deviation_outcome::DeviationOutcome::Measured;
use crate::e::measure_error::MeasureError::Config;
use half::f16;
use std::array::from_fn;
use std::fs::read_to_string;
const KERNEL: &str = "kernel";
const FP32: &str = "resident_cosine_f32";
const COMPENSATED: &str = "resident_cosine_f32_compensated";
const MAX_DEVIATIONCpu: f64 = 0.00001;
const ROWSCpu: usize = 64;
pub(crate) struct CpuScoringCalibration {
    state: ResourceCalibration,
    kernels: Arc<CpuKernelRegister>,
    model: Arc<ModelDescriptor>,
    selector: ProfileSelector,
}
pub(crate) struct CpuScoringDispatch {
    pub(crate) kernel: Arc<dyn CpuScoreKernel>,
    pub(crate) name: &'static str,
    pub(crate) position: Precision,
    pub(crate) status: CalibrationStatus,
    pub(crate) eligible: usize,
}
impl CpuScoringCalibration {
    pub(crate) fn new(
        directory: PathBuf,
        model: Arc<ModelDescriptor>,
        kernels: Arc<CpuKernelRegister>,
    ) -> Result<Self, String> {
        let mut fp = Fingerprint::detect(
            "cpu",
            &model.model_id,
            env!("CARGO_PKG_VERSION"),
            None,
        );
        let cpu = read_to_string("/proc/cpuinfo")
            .ok()
            .and_then(|text| {
                text.lines()
                    .find(|line| line.starts_with("model name"))
                    .map(str::to_owned)
            })
            .ok_or_else(|| {
                "cannot identify the CPU for scoring calibration".to_string()
            })?;
        fp.execution = format!(
            "resident-cosine-v1;{cpu};dim={};max_seq={};layout={:?};rows={ROWSCpu};error={MAX_DEVIATIONCpu}",
            model.dimension, model.max_seq_len, model.storage_dtype,
        );
        fp.model_revision = model_revision(&model)?;
        for (name, wide) in [(FP32, false), (COMPENSATED, true)] {
            kernels
                .register(name, DTypeD::F32, Arc::new(CosineKernel { wide }))
                .map_err(|error| format!("registering {name}: {error:?}"))?;
        }
        let state = ResourceCalibration::new(
            directory,
            fp,
            true,
            |p| kernel_name(p).is_some(),
        );
        Ok(Self {
            state,
            kernels,
            model,
            selector: ProfileSelector::new(),
        })
    }
    pub(crate) fn activate(&self) -> Result<(), String> {
        self.state
            .activate(|fingerprint| {
                let mut capabilities = CapabilitySet::new();
                capabilities.add(KERNEL, FP32);
                capabilities.add(KERNEL, COMPENSATED);
                let measure = CpuScoringMeasure::new(
                    self.model.dimension,
                    &self.kernels,
                )?;
                let config = CalibrationConfig {
                    max_deviation: MAX_DEVIATIONCpu,
                    full_product: true,
                    time_window: Duration::from_millis(2),
                    max_attempts: 5,
                    max_duration: Some(Duration::from_millis(100)),
                    total_budget: Some(Duration::from_millis(500)),
                    ..CalibrationConfig::default()
                };
                let request = CalibrationRequest {
                    fingerprint: fingerprint.clone(),
                    model: (*self.model).clone(),
                    capabilities,
                    backend: Arc::new(MeasureBackend::new(Arc::new(measure))),
                    config,
                };
                calibrate_record(&request)
                    .map_err(|error| format!("CPU cosine calibration: {error}"))
            })?;
        Ok(())
    }
    pub(crate) fn select(&self, wish: Precision) -> Result<CpuScoringDispatch, String> {
        let active = self.state.ready()?;
        let profile = self
            .selector
            .select(wish, &active.record.profiles)
            .map_err(|error| format!("CPU cosine profile: {error:?}"))?;
        let name = kernel_name(profile)
            .ok_or_else(|| "unknown calibrated CPU kernel".to_string())?;
        let kernel = self
            .kernels
            .request_at(name, DTypeD::F32, Instant::now())
            .map_err(|error| {
                format!("loading calibrated CPU kernel {name}: {error:?}")
            })?;
        Ok(CpuScoringDispatch {
            kernel,
            name,
            position: profile.position,
            status: active.status,
            eligible: active.record.profiles.len(),
        })
    }
    pub(crate) fn supports_layout(&self, dimension: usize, dtype: DTypeD) -> bool {
        self.model.dimension == dimension && self.model.storage_dtype == dtype
    }
}
fn kernel_name(profile: &PrecisionProfile) -> Option<&'static str> {
    if profile.config.len() != 1 {
        return None;
    }
    let name = profile
        .config
        .iter()
        .find(|(axis, _)| axis.as_str() == KERNEL)?
        .1
        .as_str();
    [FP32, COMPENSATED].into_iter().find(|candidate| *candidate == name)
}
struct CosineKernel {
    wide: bool,
}
impl CpuScoreKernel for CosineKernel {
    fn score(&self, query: &[f32], rows: &[f32], dim: usize, out: &mut [f32]) {
        for (row, slot) in rows.chunks_exact(dim).zip(out) {
            *slot = if self.wide {
                let norm = (
                    dot_compensated(query, query).sqrt(),
                    dot_compensated(row, row).sqrt(),
                );
                if norm.0 == 0.0 || norm.1 == 0.0 {
                    0.0
                } else {
                    dot_compensated(query, row) / (norm.0 * norm.1)
                }
            } else {
                let norm = (dotCpu(query, query).sqrt(), dotCpu(row, row).sqrt());
                if norm.0 == 0.0 || norm.1 == 0.0 {
                    0.0
                } else {
                    dotCpu(query, row) / (norm.0 * norm.1)
                }
            };
        }
    }
}
fn dot_compensated(a: &[f32], b: &[f32]) -> f32 {
    let mut sum = 0.0;
    let mut correction = 0.0;
    for (&x, &y) in a.iter().zip(b) {
        let partial = x * y - correction;
        let next = sum + partial;
        correction = (next - sum) - partial;
        sum = next;
    }
    sum
}
fn cosine_wide(query: &[f32], row: &[f32]) -> f32 {
    let (mut dot, mut q2, mut r2) = (0.0f64, 0.0f64, 0.0f64);
    for (&q, &r) in query.iter().zip(row) {
        let (q, r) = (f64::from(q), f64::from(r));
        dot += q * r;
        q2 += q * q;
        r2 += r * r;
    }
    if q2 == 0.0 || r2 == 0.0 { 0.0 } else { (dot / (q2.sqrt() * r2.sqrt())) as f32 }
}
struct CpuScoringMeasure {
    kernels: [Arc<dyn CpuScoreKernel>; 2],
    queries: [Vec<f32>; 3],
    rows: Vec<f32>,
}
impl CpuScoringMeasure {
    fn new(dim: usize, registry: &CpuKernelRegister) -> Result<Self, String> {
        let now = Instant::now();
        let load = |name| {
            registry
                .request_at(name, DTypeD::F32, now)
                .map_err(|error| format!("loading {name} for calibration: {error:?}"))
        };
        let queries = from_fn(|q| {
            (0..dim)
                .map(|i| (((i * (11 + q * 2) + q) % 97) as f32 - 48.0) / 97.0)
                .collect()
        });
        let rows = (0..dim * ROWSCpu)
            .map(|i| {
                let value = (((i * 17 + i / dim * 23) % 127) as f32 - 63.0) / 127.0;
                f16::from_f32(value).to_f32()
            })
            .collect();
        Ok(Self {
            kernels: [load(FP32)?, load(COMPENSATED)?],
            queries,
            rows,
        })
    }
    fn kernel(&self, combo: &Combination) -> Result<&dyn CpuScoreKernel, MeasureError> {
        match combo.values.get(KERNEL).map(|name| name.as_str()) {
            Some(FP32) => Ok(self.kernels[0].as_ref()),
            Some(COMPENSATED) => Ok(self.kernels[1].as_ref()),
            _ => {
                Err(Config("unsupported CPU scoring resource".to_string()))
            }
        }
    }
}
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
#[cfg(test)]
#[path = "test/cpu_scoring_calibration.rs"]
mod tests;
