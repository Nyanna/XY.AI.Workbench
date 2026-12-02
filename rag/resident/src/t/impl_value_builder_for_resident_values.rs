use crate::b::batch_info::BatchInfo;
use crate::b::task_context::TaskContext;
use crate::f::step_output::StepOutput;
use crate::g::chain_input::ChainInput;
use crate::g::operation_node::OperationNode;
use crate::g::task_spec::TaskSpec;
use crate::h::planned_step::PlannedStep;
use crate::i::plan_step::PlanStep;
use crate::i::step_payload::StepPayload;
use crate::j::value_builder::ValueBuilder;
use crate::k::step_sink::StepSink;
use crate::l::engine_step::EngineStep;
use crate::t::batch_info_for::batch_info_for;
use crate::t::resident_engine_types::ResidentTaskHandle;
use crate::t::resident_task::ResidentTask;
use crate::t::resident_task_error::ResidentTaskError;
use crate::t::resident_values::ResidentValues;
use std::clone::Clone;
use std::iter::IntoIterator;
use std::iter::Iterator;
use std::option::Option::Some;
use std::option::Option;
use std::sync::Arc;
use std::vec::Vec;

impl ValueBuilder<
    ResidentTask,
    StepOutput,
    ResidentTaskError,
    EngineStep<ResidentTask, ResidentTaskError>,
> for ResidentValues {
    fn build(
        &self,
        task: &ResidentTaskHandle,
        data: ResidentTask,
        _spec: &TaskSpec,
        steps: &[PlanStep],
    ) -> (EngineStep<ResidentTask, ResidentTaskError>, Option<BatchInfo>) {
        let head = &steps[0];
        let id = head.meta.task_id;
        let context = TaskContext::new(id, head.meta.priority, 1);
        let (mut input, write_plan) = data.into_parts();
        if let Some(request) = write_plan {
            self.plans.insert(id, task, request);
        }
        let batch = batch_info_for(&head.planned, &input);
        let mut nodes = Vec::with_capacity(steps.len());
        for step in steps {
            let node = OperationNode::new(
                id,
                step.planned.clone(),
                input,
                step.meta.materialize,
                task.clone(),
            );
            input = ChainInput::Upstream(node.output_handle());
            nodes.push(node);
        }
        let mut nodes = nodes.into_iter();
        let first = nodes.next().expect("the planner never builds an empty chain");
        let rest = nodes
            .zip(&steps[1..])
            .map(|(node, step)| PlannedStep {
                placement: step.meta.clone(),
                node,
            })
            .collect();
        let sink: Arc<StepSink<ResidentTask, ResidentTaskError>> = Arc::new(self.late.clone());
        let step = EngineStep {
            step: StepPayload::new(first, context, rest),
            sink,
        };
        (step, batch)
    }
}

#[cfg(test)]
#[path = "test/impl_value_builder_for_resident_values.rs"]
mod tests;
