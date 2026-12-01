use crate::c::capability_set::CapabilitySet;
use crate::b::expand_error_expander::ExpandErrorExpander;
use crate::i::expander::Expander;
use crate::e::expansion_context::ExpansionContext;
use crate::b::idle_notification::IdleNotification;
use crate::c::model_descriptor::ModelDescriptor;
use crate::h::planned_operation::PlannedOperation;
use crate::a::standard_expander::StandardExpander;
use crate::g::task_spec::TaskSpec;
use crate::j::impl_expander_for_standard_expander::a::expand::expand::expand;
use std::option::Option::Some;
use std::result::Result;
use std::vec::Vec;

impl Expander for StandardExpander {
    fn expand(
        &self,
        spec: &TaskSpec,
        ctx: &ExpansionContext<'_>,
    ) -> Result<Vec<PlannedOperation>, ExpandErrorExpander> {
        crate::j::impl_expander_for_standard_expander::a::expand::expand::expand(spec, ctx.models, ctx.capabilities, Some(ctx.idle))
    }
}
