use crate::b::batch_info::BatchInfo;
use crate::g::chain_input::ChainInput;
use crate::l::engine_step::EngineStep;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::impl_engine_builder_start::tests::engine_values::EngineValues;
use crate::l::late_sink::LateSink;
use crate::h::op_meta::OpMeta;
use crate::g::operation_node::OperationNode;
use crate::a::output_handle::OutputHandle;
use crate::i::plan_step::PlanStep;
use crate::h::planned_operation::PlannedOperation;
use crate::h::planned_step::PlannedStep;
use crate::d::ram_data::RamData;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::impl_engine_builder_start::tests::step_engine::StepEngine;
use crate::f::step_output::StepOutput;
use crate::i::step_payload::StepPayload;
use crate::k::step_sink::StepSink;
use crate::f::task::Task;
use crate::b::task_context::TaskContext;
use crate::a::task_id::TaskId;
use crate::g::task_spec::TaskSpec;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::impl_engine_builder_start::tests::test_task_engine::TestTaskEngine;
use crate::j::value_builder::ValueBuilder;
use std::clone::Clone;
use std::iter::IntoIterator;
use std::iter::Iterator;
use std::ops::Index;
use std::option::Option::None;
use std::option::Option::Some;
use std::option::Option;
use std::string::String;
use std::string::ToString;
use std::sync::Arc;
use std::vec::Vec;
use crate::d::ram_data::RamData::TextList;
use crate::f::step_output::StepOutput::Ram;
use crate::g::chain_input::ChainInput::Data;
use crate::g::chain_input::ChainInput::Upstream;

impl ValueBuilder<TaskSpec, StepOutput, String, StepEngine> for EngineValues {
    fn build(
        &self,
        task: &TestTaskEngine,
        _data: TaskSpec,
        _spec: &TaskSpec,
        steps: &[PlanStep],
    ) -> (StepEngine, Option<BatchInfo>) {
        let id = steps[0].meta.task_id;
        let context = TaskContext::new(id, steps[0].meta.priority, 1);
        let mut next_input = Some(
            Data(
                Ram(TextList(vec!["text".to_string(),])),
            ),
        );
        let mut nodes = Vec::new();
        for step in steps {
            let input = next_input.take().unwrap();
            let node = OperationNode::new(
                id,
                step.planned.clone(),
                input,
                step.meta.materialize,
                task.clone(),
            );
            next_input = Some(Upstream(node.output_handle()));
            nodes.push(node);
        }
        let mut nodes = nodes.into_iter();
        let first = nodes.next().unwrap();
        let rest = nodes
            .zip(&steps[1..])
            .map(|(node, step)| PlannedStep {
                placement: step.meta.clone(),
                node,
            })
            .collect();
        let sink: Arc<StepSink<TaskSpec, String>> = Arc::new(self.late.clone());
        let step = EngineStep {
            step: StepPayload::new(first, context, rest),
            sink,
        };
        (step, None)
    }
}
