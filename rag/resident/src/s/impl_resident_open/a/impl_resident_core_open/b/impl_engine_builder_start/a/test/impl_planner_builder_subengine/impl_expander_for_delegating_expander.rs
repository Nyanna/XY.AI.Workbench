#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_planner_builder_subengine::tests::delegating_expander::DelegatingExpander;
use crate::b::expand_error_expander::ExpandErrorExpander;
use crate::i::expander::Expander;
use crate::e::expansion_context::ExpansionContext;
use crate::h::planned_operation::PlannedOperation;
use crate::a::standard_expander::StandardExpander;
use crate::g::task_spec::TaskSpec;
use crate::m::impl_task_planner_for_planner::a::impl_planner_plan_task::a::requested_model::requested_model;
use std::result::Result;
use std::vec::Vec;

impl Expander for DelegatingExpander {
    fn expand(
        &self,
        spec: &TaskSpec,
        ctx: &ExpansionContext<'_>,
    ) -> Result<Vec<PlannedOperation>, ExpandErrorExpander> {
        self.seen_models.lock().unwrap().push(requested_model(spec));
        StandardExpander.expand(spec, ctx)
    }
}
