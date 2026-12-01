use crate::c::affinity::Affinity;
use crate::e::resource_requirements::ResourceRequirements;
use std::option::Option;

impl ResourceRequirements {
    pub(crate) fn affinity(&self) -> Option<&Affinity> {
        self.affinity.as_ref()
    }
}
