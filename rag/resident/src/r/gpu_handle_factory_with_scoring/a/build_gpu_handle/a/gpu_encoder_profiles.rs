use crate::a::fingerprint::Fingerprint;
use crate::c::model_descriptor::ModelDescriptor;
use crate::h::encoder_profiles::EncoderProfiles;
use crate::p::gpu_subengine::GpuSubengine;
use cudarc::driver::result::device::{get, get_uuid};
use cudarc::driver::sys::cuDriverGetVersion;
use cudarc::driver::sys::cudaError_enum::CUDA_SUCCESS;
use std::path::PathBuf;
use std::sync::Arc;

pub(crate) fn gpu_encoder_profiles(directory: PathBuf, sub: &GpuSubengine, model: Arc<ModelDescriptor>, fp16: bool) -> Result<EncoderProfiles, String> {
    let info = &sub.info;
    let device = get(info.ordinal as i32).map_err(|error| format!("CUDA device: {error:?}"))?;
    let uuid = get_uuid(device).map_err(|error| format!("CUDA device UUID: {error:?}"))?;
    let mut driver = 0;
    let status = unsafe { cuDriverGetVersion(&mut driver) };
    if status != CUDA_SUCCESS { return Err(format!("CUDA driver version: {status:?}")); }
    let mut fp = Fingerprint::detect("gpu", &model.model_id, env!("CARGO_PKG_VERSION"), None);
    fp.subengine = format!("gpu-{}", info.ordinal);
    fp.gpu_name = info.name.clone();
    fp.compute_capability = format!("{}.{}", info.compute_capability.major, info.compute_capability.minor);
    fp.driver_version = driver.to_string();
    fp.execution = format!("cuda-candle-fused-pool;{:?}", uuid.bytes);
    EncoderProfiles::new(directory, fp, model, fp16)
}
