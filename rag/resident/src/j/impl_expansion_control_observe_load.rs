use crate::h::expansion_control::ExpansionControl;
use crate::f::idle_notice::IdleNotice;
use crate::b::load_report::LoadReport;
use crate::a::resource_kind::ResourceKind;

impl ExpansionControl {
    pub(crate) fn observe_load(&self, report: &LoadReport) {
        if report.capacity == 0 {
            self.lock().remove(&report.kind);
        }
    }
}
