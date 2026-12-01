use crate::b::expand_error_expander::ExpandErrorExpander;
use crate::e::expansion_context::ExpansionContext;
use crate::h::planned_operation::PlannedOperation;
use crate::g::task_spec::TaskSpec;
use std::marker::Send;
use std::marker::Sync;
use std::result::Result;
use std::vec::Vec;

/// Decomposition for one (model, task kind). Pure.
pub(crate) trait Expander: Send + Sync {
    fn expand(
        &self,
        spec: &TaskSpec,
        ctx: &ExpansionContext<'_>,
    ) -> Result<Vec<PlannedOperation>, ExpandErrorExpander>;
}
