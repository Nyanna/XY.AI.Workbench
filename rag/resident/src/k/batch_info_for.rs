use crate::b::batch_info::BatchInfo;
use crate::a::batch_key::BatchKey;
use crate::g::chain_input::ChainInput;
use crate::a::operation_kind::OperationKind;
use crate::a::output_handle::OutputHandle;
use crate::h::planned_operation::PlannedOperation;
use crate::d::ram_data::RamData;
use crate::f::step_output::StepOutput;
use crate::j::batch_key_for::batch_key_for;
use std::iter::Iterator;
use std::option::Option::None;
use std::option::Option::Some;
use std::option::Option;
use std::vec::Vec;
use crate::a::operation_kind::OperationKind::Embedding;
use crate::a::operation_kind::OperationKind::Tokenization;
use crate::d::ram_data::RamData::TextList;
use crate::d::ram_data::RamData::TokenSequences;
use crate::f::step_output::StepOutput::Ram;
use crate::g::chain_input::ChainInput::Data;
use crate::g::chain_input::ChainInput::TextPair;
use crate::g::chain_input::ChainInput::Upstream;

/// Batch information of a step from its input. Tokenization rows are texts measured in
/// characters (no tokens exist yet); Embedding rows are token sequences measured in tokens.
/// `None` if the step is not batchable or its upstream output is not available.
pub(crate) fn batch_info_for(op: &PlannedOperation, input: &ChainInput) -> Option<BatchInfo> {
    let key = batch_key_for(op)?;
    let output = match input {
        Data(output) => output,
        Upstream(handle) => handle.get()?,
        TextPair(..) => return None,
    };
    let seq_lengths = match (op.kind(), output) {
        (Tokenization, Ram(TextList(texts))) => {
            texts.iter().map(|t| t.chars().count()).collect()
        }
        (Embedding, Ram(TokenSequences(seqs))) => {
            seqs.iter().map(Vec::len).collect()
        }
        _ => return None,
    };
    Some(BatchInfo { key, seq_lengths })
}
