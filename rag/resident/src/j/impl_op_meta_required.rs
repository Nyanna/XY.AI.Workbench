use crate::c::capability_set::CapabilitySet;
use crate::h::op_meta::OpMeta;
use crate::d::requirements::Requirements;
use crate::e::resource_requirements::ResourceRequirements;

impl OpMeta {
    pub(crate) fn required(&self) -> &Requirements {
        self.resource().capabilities()
    }
}
