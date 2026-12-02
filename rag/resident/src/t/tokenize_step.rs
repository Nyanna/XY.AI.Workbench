use crate::a::operation_kind::OperationKind;
use crate::d::ram_data::RamData;
use crate::f::step_output::StepOutput;
use crate::k::cpu_context::CpuContext;
use crate::t::cpu_op_error::cpu_op_error;
use crate::t::resident_engine_types::ResidentStep;
use crate::t::resident_task_error::ResidentTaskError;
use crate::t::step_input::step_input;
use crate::t::tokenize_texts::tokenize_texts;
use std::option::Option::Some;
use std::result::Result::Err;
use std::result::Result;
use std::string::ToString;

/// Tokenization: `TextList` to `TokenSequences`.
pub(crate) fn tokenize_step(
    ctx: &CpuContext<'_>,
    step: &ResidentStep,
) -> Result<RamData, ResidentTaskError> {
    let op = &step.step.node.operation;
    let kind = op.kind();
    if kind != OperationKind::Tokenization {
        return Err(cpu_op_error(kind, "the tokenizer resource only runs Tokenization"));
    }
    let model = op.descriptor.params.requirements.model.as_ref().ok_or_else(|| {
        ResidentTaskError::Contract("Tokenization step without a model".to_string())
    })?;
    let Some(StepOutput::Ram(RamData::TextList(texts))) = step_input(&step.step.node.input) else {
        return Err(ResidentTaskError::Contract("Tokenization expects a text list".to_string()));
    };
    let prefix = op.config.prefix.as_deref().unwrap_or("");
    tokenize_texts(ctx, model, texts, prefix, op.config.max_seq_len)
        .map(RamData::TokenSequences)
        .map_err(|reason| cpu_op_error(kind, reason))
}
