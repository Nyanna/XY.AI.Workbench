use crate::a::model_id::ModelId;
use crate::e::resource_requirements::ResourceRequirements;
use std::option::Option;

impl ResourceRequirements {
    pub(crate) fn model(&self) -> Option<&ModelId> {
        self.model.as_ref()
    }
}
