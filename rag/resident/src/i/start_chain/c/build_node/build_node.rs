use crate::g::chain_input::ChainInput;
use crate::i::start_chain::a::chain_node::ChainNode;
use crate::i::start_chain::b::chain_plan::ChainPlan;
use crate::b::has_operation_kind::HasOperationKind;
use crate::f::has_resource_requirements::HasResourceRequirements;
use crate::g::operation_node::OperationNode;
use crate::f::step_output::StepOutput;
use crate::f::task::Task;
use crate::b::task_context::TaskContext;
use crate::a::task_id::TaskId;
use crate::i::start_chain::c::build_node::make_handler::make_handler;
use std::clone::Clone;
use std::marker::Send;
use std::marker::Sync;
use std::ops::Fn;
use std::option::Option::Some;
use std::option::Option;
use std::sync::Arc;

pub(crate) fn build_node<O, D, E>(
    plan: &Arc<ChainPlan<O, E>>,
    index: usize,
    input: ChainInput,
    task: Task<D, StepOutput, E>,
) -> Option<ChainNode<O, D, E>>
where
    O: HasResourceRequirements + HasOperationKind + Send + Sync + 'static,
    D: Send + 'static,
    E: Send + Sync + 'static,
{
    let factory = plan.steps.get(index)?;
    let operation = factory(&input, &plan.context);
    let materialize = index + 1 == plan.steps.len();
    let node = OperationNode::new(
        plan.context.id(),
        operation,
        input,
        materialize,
        task,
    );
    Some(node.with_continuation(make_handler(plan.clone(), index)))
}
