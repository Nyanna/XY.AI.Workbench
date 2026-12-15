use crate::d::capability_config::CapabilityConfig;
use crate::a::detect_error::DetectError;
use crate::d::detected_capabilities::DetectedCapabilities;
use crate::a::device_handle::DeviceHandle;
use crate::f::gpu_backend_backend::GpuBackendBackend;
use crate::e::gpu_config::GpuConfig;
use crate::b::gpu_device_info::GpuDeviceInfo;
use crate::q::gpu_device_manager::GpuDeviceManager;
use crate::f::gpu_device_manager_config::GpuDeviceManagerConfig;
use crate::f::gpu_error::GpuError;
use crate::i::gpu_shared::GpuShared;
use crate::p::gpu_subengine::GpuSubengine;
use crate::f::detect_capabilities::detect_capabilities::detect_capabilities;
use log::warn;
use std::clone::Clone;
use std::collections::BTreeSet;
use std::iter::Iterator;
use std::ops::Deref;
use std::option::Option::None;
use std::option::Option::Some;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;
use std::sync::Arc;
use std::vec::Vec;
use crate::a::device_handle::DeviceHandle::GpuHandle;
use crate::f::gpu_error::GpuError::Backend;
use crate::f::gpu_error::GpuError::Capability;
use crate::f::gpu_error::GpuError::InvalidConfig;
use crate::f::gpu_error::GpuError::NoDevice;

impl GpuDeviceManager {
    /// Enumerates devices, retains one primary context per selected device, detects the
    /// capabilities and builds one sub-engine per device. Loads nothing, reserves no VRAM.
    pub(crate) fn new(
        backend: Arc<dyn GpuBackendBackend>,
        shared: GpuShared,
        cfg: GpuDeviceManagerConfig,
    ) -> Result<GpuDeviceManager, GpuError> {
        cfg.gpu.validate()?;
        let available = backend.devices().map_err(Backend)?;
        let explicit = cfg.devices.is_some();
        let selected: Vec<GpuDeviceInfo> = match &cfg.devices {
            Some(list) => {
                let wanted: BTreeSet<u32> = list.iter().copied().collect();
                let mut chosen = Vec::with_capacity(wanted.len());
                for ordinal in wanted {
                    let info = available
                        .iter()
                        .find(|d| d.ordinal == ordinal)
                        .ok_or_else(|| {
                            InvalidConfig(
                                format!("device {ordinal} does not exist"),
                            )
                        })?;
                    chosen.push(info.clone());
                }
                chosen
            }
            None => {
                let mut all = available;
                all.sort_by_key(|d| d.ordinal);
                all.dedup_by_key(|d| d.ordinal);
                all
            }
        };
        let mut infos = Vec::with_capacity(selected.len());
        let mut engines = Vec::with_capacity(selected.len());
        for info in selected {
            let ordinal = info.ordinal;
            if let Err(reason) = backend.retain_primary_context(ordinal) {
                if explicit {
                    return Err(Backend(reason));
                }
                warn!(
                    "gpu:{ordinal}: primary context not retained, device skipped: {reason}"
                );
                continue;
            }
            let probe = backend.probe(ordinal);
            let detected = match detect_capabilities(
                GpuHandle(ordinal),
                Some(&*probe),
                &cfg.gpu.capability,
            ) {
                Ok(detected) => detected,
                Err(e) if explicit => return Err(Capability(e)),
                Err(e) => {
                    warn!(
                        "gpu:{ordinal}: capability detection failed, device skipped: {e}"
                    );
                    continue;
                }
            };
            let engine = GpuSubengine::build(
                info.clone(),
                Arc::clone(&backend),
                shared.clone(),
                cfg.gpu.clone(),
                detected,
            )?;
            infos.push(info);
            engines.push(engine);
        }
        if engines.is_empty() {
            return Err(NoDevice);
        }
        Ok(GpuDeviceManager {
            _backend: backend,
            infos,
            engines,
        })
    }
}
