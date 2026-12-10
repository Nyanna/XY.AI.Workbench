use crate::b::batch_meta::BatchMeta;
use crate::b::batch_payload::BatchPayload;
use crate::a::device_handle::DeviceHandle;
use crate::h::gpu_lane_resource::GpuLaneResource;
use crate::f::has_resource_requirements::HasResourceRequirements;
use crate::f::lane_slot::LaneSlot;
use crate::b::load_meter::LoadMeter;
use crate::b::load_report::LoadReport;
use crate::c::load_reporting::LoadReporting;
use crate::a::resource_kind::ResourceKind;
use std::iter::Iterator;
use std::marker::Send;
use std::marker::Sync;

impl<M, P> LoadReporting for GpuLaneResource<M, P>
where
    P: BatchPayload,
    M: BatchMeta + HasResourceRequirements + Send + Sync + 'static, {
    fn report(&self) -> LoadReport {
        let sum: f64 = self.slots.iter().map(|s| s.meter.throughput()).sum();
        LoadReport {
            kind: self.kind,
            device: self.device,
            capacity: self.idle_lanes(),
            throughput: if sum.is_finite() { sum.max(0.0) } else { f64::MAX },
        }
    }
}
