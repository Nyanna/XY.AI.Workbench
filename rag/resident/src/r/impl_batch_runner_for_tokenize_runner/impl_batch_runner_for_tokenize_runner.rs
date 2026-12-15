use crate::f::batch_runner::BatchRunner;
use crate::g::chain_input::ChainInput;
use crate::k::cpu_context::CpuContext;
use crate::j::cpu_subengine::CpuSubengine;
use crate::l::engine_step::EngineStep;
use crate::b::event_error::EventError;
use crate::b::exec_batch::ExecBatch;
use crate::e::lane::Lane;
use crate::a::launch::Launch;
use crate::a::model_id::ModelId;
use crate::h::op_meta::OpMeta;
use crate::e::operation_config::OperationConfig;
use crate::g::operation_descriptor::OperationDescriptor;
use crate::a::operation_kind::OperationKind;
use crate::g::operation_node::OperationNode;
use crate::f::operation_params::OperationParams;
use crate::h::planned_operation::PlannedOperation;
use crate::d::ram_data::RamData;
use crate::m::resident_step::ResidentStep;
use crate::c::resident_task::ResidentTask;
use crate::b::resident_task_error::ResidentTaskError;
use crate::e::resource_requirements::ResourceRequirements;
use crate::n::step_closer::StepCloser;
use crate::f::step_output::StepOutput;
use crate::i::step_payload::StepPayload;
use crate::o::tokenize_runner::TokenizeRunner;
use crate::c::cpu_op_error::cpu_op_error;
use crate::h::step_input::step_input;
use crate::r::impl_batch_runner_for_tokenize_runner::a::tokenize_texts::tokenize_texts::tokenize_texts;
use std::cmp::PartialEq;
use std::option::Option::Some;
use std::result::Result::Err;
use std::result::Result;
use std::string::ToString;
use crate::a::launch::Launch::Finished;
use crate::a::operation_kind::OperationKind::Tokenization;
use crate::b::resident_task_error::ResidentTaskError::Contract;
use crate::d::ram_data::RamData::TextList;
use crate::d::ram_data::RamData::TokenSequences;
use crate::f::step_output::StepOutput::Ram;
use std::mem::take;

impl BatchRunner<ResidentStep> for TokenizeRunner {
    fn collect(
        &self,
        _lane: &mut Lane,
        _batch: ExecBatch<ResidentStep>,
        _result: Result<(), EventError>,
    ) {
    }

    fn run(&self, lane: &mut Lane, batch: &mut ExecBatch<ResidentStep>) -> Launch {
        let steps = take(&mut batch.tasks);
        let ctx = CpuContext::new(&self.sub, lane);
        self.closer.run_each(steps, |step| tokenize_step(&ctx, step));
        Finished
    }
}

/// Tokenization: `TextList` to `TokenSequences`.
fn tokenize_step(
    ctx: &CpuContext<'_>,
    step: &ResidentStep,
) -> Result<RamData, ResidentTaskError> {
    let op = &step.step.node.operation;
    let kind = op.kind();
    if kind != Tokenization {
        return Err(cpu_op_error(kind, "the tokenizer resource only runs Tokenization"));
    }
    let model = op.descriptor.params.requirements.model.as_ref().ok_or_else(|| {
        Contract("Tokenization step without a model".to_string())
    })?;
    let Some(Ram(TextList(texts))) = step_input(&step.step.node.input) else {
        return Err(Contract("Tokenization expects a text list".to_string()));
    };
    let prefix = op.config.prefix.as_deref().unwrap_or("");
    tokenize_texts(ctx, model, texts, prefix, op.config.max_seq_len)
        .map(TokenSequences)
        .map_err(|reason| cpu_op_error(kind, reason))
}
