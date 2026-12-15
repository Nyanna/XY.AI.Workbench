use crate::a::model_id::ModelId;
use crate::e::resource_requirements::ResourceRequirements;
use std::option::Option::Some;

impl ResourceRequirements {
    pub(crate) fn with_model(mut self, model: ModelId) -> Self {
        self.model = Some(model);
        self
    }
}

#[cfg(test)]
#[path = "test/impl_resource_requirements_with_model.rs"]
mod tests;
