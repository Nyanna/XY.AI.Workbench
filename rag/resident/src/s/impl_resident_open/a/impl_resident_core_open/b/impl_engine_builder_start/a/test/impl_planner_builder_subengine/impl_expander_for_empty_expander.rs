#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_planner_builder_subengine::tests::empty_expander::EmptyExpander;
use crate::b::expand_error_expander::ExpandErrorExpander;
use crate::i::expander::Expander;
use crate::e::expansion_context::ExpansionContext;
use crate::h::planned_operation::PlannedOperation;
use crate::g::task_spec::TaskSpec;
use std::result::Result::Ok;
use std::result::Result;
use std::vec::Vec;

impl Expander for EmptyExpander {
    fn expand(
        &self,
        _spec: &TaskSpec,
        _ctx: &ExpansionContext<'_>,
    ) -> Result<Vec<PlannedOperation>, ExpandErrorExpander> {
        Ok(Vec::new())
    }
}
