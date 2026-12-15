use crate::k::planner_builder::PlannerBuilder;
use crate::a::planner_config_error::PlannerConfigError;
use crate::f::subengine::Subengine;
use std::cmp::PartialEq;
use std::iter::Iterator;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;
use std::sync::Arc;
use crate::a::planner_config_error::PlannerConfigError::DuplicateSubengine;

impl<D, T, E, V> PlannerBuilder<D, T, E, V> {
    pub(crate) fn subengine(
        mut self,
        s: Arc<dyn Subengine>,
    ) -> Result<Self, PlannerConfigError> {
        let name = s.name();
        if self.engines.iter().any(|(n, _)| *n == name) {
            return Err(DuplicateSubengine(name));
        }
        self.engines.push((name, s));
        Ok(self)
    }
}

#[cfg(test)]
#[path = "test/impl_planner_builder_subengine.rs"]
mod tests;
