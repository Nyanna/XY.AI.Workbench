use crate::b::ram_source::RamSource;
use crate::c::workload::Workload;

impl Workload {
    pub(crate) fn source(&self) -> &RamSource {
        &self.source
    }
}
