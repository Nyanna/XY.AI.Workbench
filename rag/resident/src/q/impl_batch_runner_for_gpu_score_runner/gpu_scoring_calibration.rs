use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use cudarc::driver::{result as driver, sys};
use crate::a::d_type::DTypeD;
use crate::a::fingerprint::Fingerprint;
use crate::a::kernel_dense_dot::KERNEL_DENSE_DOT;
use crate::a::kernel_params::KernelParams;
use crate::a::lane_kind::LaneKind;
use crate::a::lock::lock;
use crate::a::time_probe::TimeProbe;
use crate::a::validity_kind::ValidityKind;
use crate::b::region_handle::RegionHandle;
use crate::b::validity::Validity;
use crate::c::calibration_config::CalibrationConfig;
use crate::c::capability_set::CapabilitySet;
use crate::c::combination::Combination;
use crate::c::deviation_outcome::DeviationOutcome;
use crate::c::model_descriptor::ModelDescriptor;
use crate::c::precision_profile::PrecisionProfile;
use crate::d::lane_config_fn::lane_config;
use crate::e::lane::Lane;
use crate::e::measure_error::MeasureError;
use crate::f::lane_factory::LaneFactory;
use crate::f::measure::Measure;
use crate::g::kernel_register::KernelRegister;
use crate::g::measure_backend::MeasureBackend;
use crate::h::gpu_workspace::GpuWorkspace;
use crate::h::impl_calibration_store_resolve::a::calibration_request::CalibrationRequest;
use crate::h::impl_calibration_store_resolve::c::impl_calibration_store_request_calibration::a::calibrate_record::calibrate_record::calibrate_record;
use crate::h::resource_calibration::{model_revision, ResourceCalibration};
use crate::p::gpu_score_runner::GpuScoreCalibration;
use crate::p::gpu_subengine::GpuSubengine;
use crate::q::impl_batch_runner_for_gpu_score_runner::a::impl_gpu_manager_sync_to_vram::a::segment_entry::SegmentEntry;
use crate::q::impl_batch_runner_for_gpu_score_runner::a::impl_gpu_manager_sync_to_vram::b::encode_segment_table::encode_segment_table::encode_segment_table;
use crate::q::impl_batch_runner_for_gpu_score_runner::impl_batch_runner_for_gpu_score_runner::dense_dot_for_dim;
use std::sync::atomic::{AtomicBool, Ordering};
use crate::a::lane_kind::LaneKind::Query;
use crate::a::time_probe::TimeProbe::Time;
use crate::a::validity_kind::ValidityKind::NonFinite;
use crate::a::validity_kind::ValidityKind::Valid;
use crate::c::deviation_outcome::DeviationOutcome::Incompatible;
use crate::c::deviation_outcome::DeviationOutcome::Measured;
use crate::e::measure_error::MeasureError::Rig;
use cudarc::driver::result::device::get;
use cudarc::driver::result::device::get_uuid;
use cudarc::driver::sys::CUresult;
use cudarc::driver::sys::cuDriverGetVersion;
use half::f16;
use std::sync::atomic::Ordering::Relaxed;
const ROWSGpu: usize = 64;
const MAX_DEVIATIONGpu: f64 = 0.00001;
const RESOURCE: &str = "dense_dot_f16_f32";
pub(crate) fn gpu_scoring_calibration(
    directory: PathBuf,
    sub: Arc<GpuSubengine>,
    model: Arc<ModelDescriptor>,
    workspace: Arc<GpuWorkspace>,
) -> Result<GpuScoreCalibration, String> {
    let info = &sub.info;
    let device = get(info.ordinal as i32)
        .map_err(|error| format!("CUDA device: {error:?}"))?;
    let uuid = get_uuid(device)
        .map_err(|error| format!("CUDA device UUID: {error:?}"))?;
    let mut version = 0;
    let status = unsafe { cuDriverGetVersion(&mut version) };
    if status != CUresult::CUDA_SUCCESS {
        return Err(format!("CUDA driver version: {status:?}"));
    }
    let mut fingerprint = Fingerprint::detect(
        "gpu",
        &model.model_id,
        env!("CARGO_PKG_VERSION"),
        None,
    );
    fingerprint.subengine = format!("gpu-{}", info.ordinal);
    fingerprint.gpu_name = info.name.clone();
    fingerprint.compute_capability = format!(
        "{}.{}", info.compute_capability.major, info.compute_capability.minor
    );
    fingerprint.driver_version = version.to_string();
    fingerprint.execution = format!(
        "resident-dense-v1;{:?};{KERNEL_DENSE_DOT};f16-f32;dim={};max_seq={};rows={ROWSGpu};error={MAX_DEVIATIONGpu}",
        uuid.bytes, model.dimension, model.max_seq_len,
    );
    fingerprint.model_revision = model_revision(&model)?;
    let cache = ResourceCalibration::new(
        directory,
        fingerprint,
        true,
        supports_dense_profile,
    );
    let measure = Box::new(move |fingerprint: &Fingerprint| {
        let lane = sub
            .lanes
            .create(
                &lane_config(Query, sub.device(), sub.cfg.lane_workspace_bytes),
            )?;
        let measure = DenseMeasure::new(
            lane,
            Arc::clone(&sub.shared.kernels),
            Arc::clone(&workspace),
            model.dimension,
        )?;
        let mut capabilities = CapabilitySet::new();
        capabilities.add("kernel", RESOURCE);
        let config = CalibrationConfig {
            max_deviation: MAX_DEVIATIONGpu,
            full_product: true,
            max_attempts: 5,
            max_duration: Some(Duration::from_secs(2)),
            total_budget: Some(Duration::from_secs(6)),
            ..CalibrationConfig::default()
        };
        calibrate_record(
                &CalibrationRequest {
                    fingerprint: fingerprint.clone(),
                    model: (*model).clone(),
                    capabilities,
                    backend: Arc::new(MeasureBackend::new(Arc::new(measure))),
                    config,
                },
            )
            .map_err(|error| format!("GPU dense scoring calibration: {error}"))
    });
    Ok(GpuScoreCalibration {
        cache,
        measure,
    })
}
pub(crate) fn supports_dense_profile(profile: &PrecisionProfile) -> bool {
    profile.config.len() == 1
        && profile
            .config
            .iter()
            .any(|(axis, value)| {
                axis.as_str() == "kernel" && value.as_str() == RESOURCE
            })
}
struct DenseMeasure {
    lane: Mutex<Lane>,
    kernels: Arc<KernelRegister>,
    workspace: Arc<GpuWorkspace>,
    region: RegionHandle,
    params: KernelParams,
    expected: [f32; ROWSGpu],
    offsets: [usize; 2],
    dim: usize,
    in_flight: AtomicBool,
}
impl DenseMeasure {
    fn new(
        lane: Lane,
        kernels: Arc<KernelRegister>,
        workspace: Arc<GpuWorkspace>,
        dim: usize,
    ) -> Result<Self, String> {
        let slots = 64;
        let query = slots + ROWSGpu * 4;
        let output = query + dim * 4;
        let counters = (output + ROWSGpu * 4 + 7) & !7;
        let rows = counters + 16;
        let len = rows + ROWSGpu * dim * 2;
        let region = workspace.allocate_bytes(len)?;
        let base = workspace.base + region.offset();
        let table = encode_segment_table(
            &[
                SegmentEntry {
                    base: base + rows as u64,
                    lens_addr: 0,
                    stride_bytes: (dim * 2) as u64,
                    first_slot: 0,
                    slot_count: ROWSGpu as u32,
                    pad_len: 1,
                    _reserved: 0,
                },
            ],
        );
        let mut bytes = vec![0; len];
        bytes[..table.len()].copy_from_slice(&table);
        let mut expected = [0.0; ROWSGpu];
        for (r, score) in expected.iter_mut().enumerate() {
            let at = slots + r * 4;
            bytes[at..at + 4].copy_from_slice(&(r as u32).to_le_bytes());
            let mut reference = 0.0f64;
            for i in 0..dim {
                let q = (((i * 13 + 19) % 97) as f32 - 48.0)
                    / (97.0 * (dim as f32).sqrt());
                let at = query + i * 4;
                bytes[at..at + 4].copy_from_slice(&q.to_le_bytes());
                let value = (((i * 17 + r * 23) % 127) as f32 - 63.0)
                    / (127.0 * (dim as f32).sqrt());
                let h = f16::from_f32(value);
                let at = rows + (r * dim + i) * 2;
                bytes[at..at + 2].copy_from_slice(&h.to_bits().to_le_bytes());
                reference += f64::from(q) * f64::from(h.to_f32());
            }
            *score = reference as f32;
        }
        if let Err(error) = workspace.region.write(region.offset() as usize, &bytes) {
            workspace.release(region);
            return Err(format!("uploading CUDA calibration fixture: {error}"));
        }
        let params = KernelParams {
            slots_addr: base + slots as u64,
            segments_addr: base,
            query_addr: base + query as u64,
            out_addr: base + output as u64,
            completed_addr: base + counters as u64 + 8,
            block_ctr_addr: base + counters as u64,
            ring_cap: ROWSGpu as u32,
            head: 0,
            tail: ROWSGpu as u32,
            segment_count: 1,
            query_len: 1,
            _reserved: 0,
        };
        Ok(Self {
            lane: Mutex::new(lane),
            kernels,
            workspace,
            region,
            params,
            expected,
            offsets: [output, counters],
            dim,
            in_flight: AtomicBool::new(false),
        })
    }
    fn launch(&self) -> Result<f64, MeasureError> {
        self.workspace
            .region
            .write(self.region.offset() as usize + self.offsets[1], &[0; 16])
            .map_err(|error| Rig(error.to_string()))?;
        let mut lane = lock(&self.lane);
        self.in_flight.store(true, Relaxed);
        let started = Instant::now();
        dense_dot_for_dim(self.dim, &self.kernels, &mut lane, DTypeD::F16, &self.params)
            .map_err(Rig)?
            .wait()
            .map_err(|error| Rig(format!("{error:?}")))?;
        self.in_flight.store(false, Relaxed);
        Ok(started.elapsed().as_secs_f64() * 1e9)
    }
}
impl Drop for DenseMeasure {
    fn drop(&mut self) {
        if !self.in_flight.load(Relaxed) {
            self.workspace.release(self.region.clone());
        }
    }
}
impl Measure for DenseMeasure {
    fn deviation(&self, _: &Combination) -> Result<DeviationOutcome, MeasureError> {
        self.launch()?;
        let mut bytes = [0; ROWSGpu * 4];
        self.workspace
            .region
            .read(self.region.offset() as usize + self.offsets[0], &mut bytes)
            .map_err(|error| Rig(error.to_string()))?;
        let mut deviation = 0.0f64;
        for (raw, expected) in bytes.chunks_exact(4).zip(self.expected) {
            let score = f32::from_le_bytes([raw[0], raw[1], raw[2], raw[3]]);
            if !score.is_finite() {
                return Ok(Incompatible {
                    validity: Validity {
                        kind: NonFinite,
                        text: "non-finite dense dot score".to_string(),
                    },
                });
            }
            deviation = deviation.max(f64::from((score - expected).abs()));
        }
        Ok(Measured {
            deviation,
            validity: Validity {
                kind: Valid,
                text: String::new(),
            },
        })
    }
    fn time_probe(&self, _: &Combination) -> Result<TimeProbe, MeasureError> {
        self.launch().map(Time)
    }
}
