use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::a::impl_gpu_lane_resource_new::a::impl_load_meter_new::a::default_alpha::DEFAULT_ALPHA;
use crate::a::device_handle::DeviceHandle;
use crate::b::load_meter::LoadMeter;
use crate::a::resource_kind::ResourceKind;
use crate::a::state_load::StateLoad;
use std::sync::Mutex;

impl LoadMeter {
    /// `alpha` is clamped to [0.01, 1.0]; NaN becomes `DEFAULT_ALPHA`.
    pub(crate) fn with_alpha(
        kind: ResourceKind,
        device: DeviceHandle,
        capacity: usize,
        alpha: f64,
    ) -> Self {
        let alpha = if alpha.is_nan() {
            DEFAULT_ALPHA
        } else {
            alpha.clamp(MIN_ALPHA, MAX_ALPHA)
        };
        Self {
            kind,
            device,
            alpha,
            state: Mutex::new(StateLoad {
                capacity,
                throughput: 0.0,
                seeded: false,
            }),
        }
    }
}

pub(crate) const MAX_ALPHA: f64 = 1.0;

pub(crate) const MIN_ALPHA: f64 = 0.01;
