use crate::c::capability_set::CapabilitySet;
use crate::a::name::Name;
use crate::e::resource_requirements::ResourceRequirements;
use std::clone::Clone;

impl ResourceRequirements {
    pub(crate) fn with_capabilities(mut self, caps: CapabilitySet) -> Self {
        for (axis, value) in caps.iter() {
            self.capabilities.add(axis.clone(), value.clone());
        }
        self
    }
}
