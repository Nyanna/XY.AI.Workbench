use crate::d::capability_config::CapabilityConfig;
use crate::c::capability_set::CapabilitySet;
use crate::a::compute_capability::ComputeCapability;
use crate::a::cpu_features::CpuFeatures;
use crate::a::detect_error::DetectError;
use crate::d::detected_capabilities::DetectedCapabilities;
use crate::a::device_handle::DeviceHandle;
use crate::a::device_kind::DeviceKind;
use crate::b::gpu_probe::GpuProbe;
use crate::a::name::Name;
use crate::c::batch_size_capability::batch_sizeCapability;
use crate::f::detect_capabilities::a::builtin_catalog::builtin_catalog;
use crate::f::detect_capabilities::a::cpu_capabilities::cpu_capabilities::cpu_capabilities;
#[cfg(target_arch = "x86_64")]
use crate::b::detect_cpu_features_capability::detect_cpu_featuresCapability;
use crate::f::detect_capabilities::a::gpu_capabilities::gpu_capabilities;
use crate::f::detect_capabilities::a::has_tensor_cores::has_tensor_cores;
use crate::a::logical_cores::logical_cores;
use crate::f::detect_capabilities::a::reduce_to_kernels::reduce_to_kernels;
use crate::c::tile_size::tile_size;
use log::info;
use log::warn;
use std::clone::Clone;
use std::convert::From;
use std::iter::Iterator;
use std::option::Option::None;
use std::option::Option::Some;
use std::option::Option;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;
use crate::a::detect_error::DetectError::NoDeviceContext;
use crate::a::detect_error::DetectError::NoGpuSupport;
use crate::a::detect_error::DetectError::UnsupportedDevice;
use crate::a::device_kind::DeviceKind::CpuKind;
use crate::a::device_kind::DeviceKind::GpuKind;

pub(crate) fn detect_capabilities(
    device: DeviceHandle,
    gpu: Option<&dyn GpuProbe>,
    cfg: &CapabilityConfig,
) -> Result<DetectedCapabilities, DetectError> {
    let kind = device.kind();
    let (mut caps, subengine) = match kind {
        CpuKind => (cpu_capabilities(detect_cpu_featuresCapability(), logical_cores()), "cpu"),
        GpuKind => (detect_gpu(gpu)?, "gpu"),
        #[allow(unreachable_patterns)]
        other => return Err(UnsupportedDevice(format!("{other:?}"))),
    };

    let max_seq_len = add_numeric_axes(&mut caps, cfg);

    let caps = match &cfg.kernels {
        Some(kernels) => reduce_to_kernels(caps, kernels, subengine),
        None => reduce_to_kernels(caps, &builtin_catalog(kind), subengine),
    };

    info!(
        "capabilities subengine={} axes={} values={}",
        subengine,
        caps.axes().count(),
        caps.iter().count()
    );
    Ok(DetectedCapabilities {
        capabilities: caps,
        max_seq_len,
    })
}

pub(crate) const DEFAULT_BATCH_SIZES: [u32; 3] = [1, 8, 32];

pub(crate) const DEFAULT_MAX_SEQ_LEN: u32 = 512;

pub(crate) const DEFAULT_TILE_SIZES: [u32; 6] = [16, 32, 64, 128, 256, 512];

pub(crate) fn add_axis(caps: &mut CapabilitySet, axis: Name, vals: impl Iterator<Item = u32>) {
    let mut added = false;
    for v in vals {
        caps.add(axis.clone(), Name::from_number(u64::from(v)));
        added = true;
    }
    if !added {
        warn!("axis {axis} not created: no valid values");
    }
}

pub(crate) fn add_numeric_axes(caps: &mut CapabilitySet, cfg: &CapabilityConfig) -> u32 {
    let max_seq_len = cfg.max_seq_len.unwrap_or(DEFAULT_MAX_SEQ_LEN);
    let batch_sizes = cfg.batch_sizes.as_deref().unwrap_or(&DEFAULT_BATCH_SIZES);
    let tile_sizes = cfg.tile_sizes.as_deref().unwrap_or(&DEFAULT_TILE_SIZES);

    let batches = batch_sizes.iter().copied().filter(|&b| {
        let keep = b > 0;
        if !keep {
            warn!("batch_size value dropped: {b} must be > 0");
        }
        keep
    });
    add_axis(caps, batch_sizeCapability(), batches);

    let tiles = tile_sizes.iter().copied().filter(|&t| {
        let keep = t > 0 && t <= max_seq_len;
        if !keep {
            warn!("tile_size value dropped: {t} not in 1..={max_seq_len}");
        }
        keep
    });
    add_axis(caps, tile_size(), tiles);
    max_seq_len
}

pub(crate) fn detect_gpu(gpu: Option<&dyn GpuProbe>) -> Result<CapabilitySet, DetectError> {
    let probe = gpu.ok_or(NoGpuSupport)?;
    let cc = probe
        .compute_capability()
        .ok_or(NoDeviceContext)?;
    let name = probe.device_name();
    info!(
        "tensor cores: {} cc={}.{} name={}",
        if has_tensor_cores(cc, name.as_deref()) {
            "yes"
        } else {
            "no"
        },
        cc.major,
        cc.minor,
        name.as_deref().unwrap_or("unknown")
    );
    Ok(gpu_capabilities(cc))
}
