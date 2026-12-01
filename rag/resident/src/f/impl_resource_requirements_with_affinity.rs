use crate::c::affinity::Affinity;
use crate::e::resource_requirements::ResourceRequirements;
use std::option::Option::Some;

impl ResourceRequirements {
    pub(crate) fn with_affinity(mut self, affinity: Affinity) -> Self {
        self.affinity = Some(affinity);
        self
    }
}
