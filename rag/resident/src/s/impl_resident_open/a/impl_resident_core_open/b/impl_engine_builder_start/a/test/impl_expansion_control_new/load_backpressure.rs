use crate::a::device_handle::DeviceHandle;
use crate::b::load_report::LoadReport;
use crate::a::resource_kind::ResourceKind;
use crate::a::device_handle::DeviceHandle::CpuHandle;

pub(crate) fn loadBackpressure(kind: ResourceKind, capacity: usize) -> LoadReport {
    LoadReport {
        kind,
        device: CpuHandle,
        capacity,
        throughput: 0.0,
    }
}
