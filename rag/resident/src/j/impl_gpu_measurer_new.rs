use crate::d::bench_error::BenchError;
use crate::a::deviation_config::DeviationConfig;
use crate::a::device_handle::DeviceHandle;
use crate::d::event::Event;
use crate::a::gate_measurement::GateMeasurement;
use crate::h::gpu_kernels::GpuKernels;
use crate::i::gpu_measurer::GpuMeasurer;
use crate::f::gpu_rig::GpuRig;
use crate::f::gpu_state_gpu::GpuStateGpu;
use crate::b::hooks::Hooks;
use crate::e::lane::Lane;
use crate::a::measure_config::MeasureConfig;
use crate::e::measure_error::MeasureError;
use crate::a::plan::Plan;
use crate::a::reference_cache::ReferenceCache;
use crate::c::workload::Workload;
use crate::a::workload_config::WorkloadConfig;
use std::collections::HashMap;
use std::convert::TryFrom;
use std::default::Default;
use std::option::Option::None;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;
use std::string::ToString;
use std::sync::Arc;
use std::sync::Mutex;
use crate::e::measure_error::MeasureError::Capability;
use crate::e::measure_error::MeasureError::Config;

impl<const DIM: usize> GpuMeasurer<DIM> {
    pub(crate) fn new(
        workload: Workload,
        kernels: Arc<GpuKernels<DIM>>,
        rig: Arc<dyn GpuRig>,
        lane: Lane,
        cfg: MeasureConfig,
        hooks: Hooks,
    ) -> Result<Self, MeasureError> {
        if !matches!(lane.device(), DeviceHandle::GpuHandle(_)) {
            return Err(
                Capability(
                    format!("lane belongs to device {}, not to a gpu", lane.device()),
                ),
            );
        }
        if lane.stream().is_none() {
            return Err(Capability("lane has no stream".to_string()));
        }
        if workload.config().dim != DIM {
            return Err(
                Config(
                    format!(
                        "workload dimension {} differs from kernel dimension {DIM}",
                        workload.config().dim
                    ),
                ),
            );
        }
        cfg.validate_timing()?;
        DeviationConfig::new(cfg.max_deviation)
            .map_err(|e| Config(e.to_string()))?;
        let docs = u32::try_from(workload.config().docs)
            .map_err(|_| Config(
                "document count does not fit in u32".to_string(),
            ))?;
        Ok(GpuMeasurer {
            workload,
            kernels,
            rig,
            cfg,
            hooks,
            docs,
            gate: GateMeasurement::new(),
            state: Mutex::new(GpuStateGpu {
                lane,
                plans: HashMap::new(),
                warmed: false,
                in_flight: None,
            }),
            references: ReferenceCache::default(),
        })
    }
}
