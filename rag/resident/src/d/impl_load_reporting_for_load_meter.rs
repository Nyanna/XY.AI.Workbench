use crate::a::device_handle::DeviceHandle;
use crate::b::load_meter::LoadMeter;
use crate::b::load_report::LoadReport;
use crate::c::load_reporting::LoadReporting;
use crate::a::resource_kind::ResourceKind;
use crate::a::state_load::StateLoad;

impl LoadReporting for LoadMeter {
    fn report(&self) -> LoadReport {
        let state = self.lock();
        LoadReport {
            kind: self.kind,
            device: self.device,
            capacity: state.capacity,
            throughput: state.throughput,
        }
    }
}
