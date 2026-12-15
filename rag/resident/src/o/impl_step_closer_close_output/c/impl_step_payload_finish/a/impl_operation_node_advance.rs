use crate::o::impl_step_closer_close_output::a::advance_error::AdvanceError;
use crate::b::complete_error::CompleteError;
use crate::b::has_operation_kind::HasOperationKind;
use crate::f::has_resource_requirements::HasResourceRequirements;
use crate::g::operation_node::OperationNode;
use crate::f::task::Task;
use std::clone::Clone;
use std::ops::Fn;
use std::option::Option::Some;
use std::result::Result::Ok;
use std::result::Result;
use std::vec::Vec;
use crate::o::impl_step_closer_close_output::a::advance_error::AdvanceError::Complete;
use crate::o::impl_step_closer_close_output::a::advance_error::AdvanceError::OutputNotSet;

impl<O, I, T: Clone, D, E> OperationNode<O, I, T, D, E> {
    /// Returns the follow-up nodes. Without follow-ups the task is completed with the output if
    /// this node ends the chain; otherwise the task is left untouched.
    pub(crate) fn advance(&self) -> Result<Vec<Self>, AdvanceError> {
        let output = self.output.get().ok_or(OutputNotSet)?;
        if let Some(handler) = &self.continuation {
            let next = handler(output, &self.task);
            if !next.is_empty() {
                return Ok(next);
            }
        }
        if self.ends_chain {
            self.task.complete(Ok(output.clone())).map_err(Complete)?;
        }
        Ok(Vec::new())
    }
}
