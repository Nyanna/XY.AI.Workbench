use crate::a::resource_kind::ResourceKind;
use crate::e::resource_requirements::ResourceRequirements;

impl ResourceRequirements {
    pub(crate) fn kind(&self) -> ResourceKind {
        self.kind
    }
}
