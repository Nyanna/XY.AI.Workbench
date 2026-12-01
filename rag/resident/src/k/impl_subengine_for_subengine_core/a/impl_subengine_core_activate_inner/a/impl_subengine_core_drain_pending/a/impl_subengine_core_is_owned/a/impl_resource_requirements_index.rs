use crate::a::index_id::IndexId;
use crate::e::resource_requirements::ResourceRequirements;
use std::option::Option;

impl ResourceRequirements {
    pub(crate) fn index(&self) -> Option<&IndexId> {
        self.index.as_ref()
    }
}
