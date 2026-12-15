use crate::a::model_config_error::ModelConfigError;
use crate::c::model_descriptor::ModelDescriptor;
use crate::e::model_registry::ModelRegistry;
use crate::k::planner_builder::PlannerBuilder;
use crate::a::planner_config_error::PlannerConfigError;
use crate::a::standard_expander::StandardExpander;
use crate::a::task_kind_tag::TaskKindTag;
use std::clone::Clone;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;
use std::sync::Arc;
use crate::a::planner_config_error::PlannerConfigError::InvalidModel;
use crate::a::task_kind_tag::TaskKindTag::Embedding;
use crate::a::task_kind_tag::TaskKindTag::Similarity;

impl<D, T, E, V> PlannerBuilder<D, T, E, V> {
    /// Registers a model together with the standard expanders.
    pub(crate) fn model(mut self, d: ModelDescriptor) -> Result<Self, PlannerConfigError> {
        if d.validate().is_err() || !self.registry.supports_architecture(&d.architecture)
        {
            return Err(InvalidModel(d.model_id));
        }
        let id = d.model_id.clone();
        for tag in [Embedding, Similarity] {
            self.expanders.insert((id.clone(), tag), Arc::new(StandardExpander));
        }
        self.models.insert(id, d);
        Ok(self)
    }
}
