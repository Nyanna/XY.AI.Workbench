use crate::c::capability_set::CapabilitySet;
use crate::d::requirements::Requirements;
use crate::e::resource_requirements::ResourceRequirements;

impl ResourceRequirements {
    pub(crate) fn capabilities(&self) -> &Requirements {
        &self.capabilities
    }
}
