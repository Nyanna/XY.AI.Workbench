use crate::a::planner_config_error::PlannerConfigError::UnknownDefaultModel;
use crate::c::model_descriptor::ModelDescriptor;
use crate::k::planner_builder::PlannerBuilder;
use crate::a::planner_config_error::PlannerConfigError;
use std::option::Option::Some;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;
use std::string::ToString;

impl<D, T, E, V> PlannerBuilder<D, T, E, V> {
    pub(crate) fn default_model(mut self, model_id: &str) -> Result<Self, PlannerConfigError> {
        if !self.models.contains_key(model_id) {
            return Err(UnknownDefaultModel(model_id.to_string()));
        }
        self.default_model = Some(model_id.to_string());
        Ok(self)
    }
}
