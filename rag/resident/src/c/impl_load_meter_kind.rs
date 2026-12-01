use crate::b::load_meter::LoadMeter;
use crate::a::resource_kind::ResourceKind;

impl LoadMeter {
    pub(crate) fn kind(&self) -> ResourceKind {
        self.kind
    }
}
