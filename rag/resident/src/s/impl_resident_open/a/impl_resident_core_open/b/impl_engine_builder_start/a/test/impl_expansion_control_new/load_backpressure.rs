use crate::a::device_handle::DeviceHandle;
use crate::b::load_report::LoadReport;
use crate::a::resource_kind::ResourceKind;
use crate::a::device_handle::DeviceHandle::Cpu;

pub(crate) fn loadBackpressure(kind: ResourceKind, capacity: usize) -> LoadReport {
    LoadReport {
        kind,
        device: Cpu,
        capacity,
        throughput: 0.0,
    }
}
