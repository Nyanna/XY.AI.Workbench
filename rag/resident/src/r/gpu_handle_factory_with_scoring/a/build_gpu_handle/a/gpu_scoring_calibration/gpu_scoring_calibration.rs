use crate::c::calibration_config::CalibrationConfig;
use crate::e::calibration_record::CalibrationRecord;
use crate::e::calibration_request::CalibrationRequest;
use crate::c::capability_set::CapabilitySet;
use crate::a::compute_capability::ComputeCapability;
use crate::i::dense_measure::DenseMeasure;
use crate::a::device_handle::DeviceHandle;
use crate::a::fingerprint::Fingerprint;
use crate::e::gpu_config::GpuConfig;
use crate::b::gpu_device_info::GpuDeviceInfo;
use crate::g::gpu_lane_factory::GpuLaneFactory;
use crate::h::gpu_score_calibration::GpuScoreCalibration;
use crate::i::gpu_shared::GpuShared;
use crate::p::gpu_subengine::GpuSubengine;
use crate::h::gpu_workspace::GpuWorkspace;
use crate::a::kernel_dense_dot::KERNEL_DENSE_DOT;
use crate::g::kernel_register::KernelRegister;
use crate::e::lane::Lane;
use crate::b::lane_config::LaneConfig;
use crate::f::lane_factory::LaneFactory;
use crate::g::measure_backend::MeasureBackend;
use crate::c::model_descriptor::ModelDescriptor;
use crate::b::persist_error::PersistError;
use crate::a::resource::RESOURCE;
use crate::a::rows_gpu::ROWSGpu;
use crate::g::resource_calibration::ResourceCalibration;
use crate::h::calibrate_record::calibrate_record::calibrate_record;
use crate::d::lane_config_fn::lane_config;
use crate::d::model_revision::model_revision;
use crate::d::supports_dense_profile::supports_dense_profile;
use crate::a::lane_kind::LaneKind::Query;
use cudarc::driver::result::device::get;
use cudarc::driver::result::device::get_uuid;
use cudarc::driver::sys::cuDriverGetVersion;
use cudarc::driver::sys::cudaError_enum as CUresult;
use std::boxed::Box;
use std::clone::Clone;
use std::cmp::PartialEq;
use std::default::Default;
use std::ops::Deref;
use std::option::Option::None;
use std::option::Option::Some;
use std::path::PathBuf;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;
use std::string::String;
use std::string::ToString;
use std::sync::Arc;
use std::time::Duration;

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

pub(crate) const MAX_DEVIATIONGpu: f64 = 0.00001;
