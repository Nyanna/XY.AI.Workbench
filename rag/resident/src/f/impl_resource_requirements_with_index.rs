use crate::a::index_id::IndexId;
use crate::e::resource_requirements::ResourceRequirements;
use std::option::Option::Some;

impl ResourceRequirements {
    pub(crate) fn with_index(mut self, index: IndexId) -> Self {
        self.index = Some(index);
        self
    }
}
