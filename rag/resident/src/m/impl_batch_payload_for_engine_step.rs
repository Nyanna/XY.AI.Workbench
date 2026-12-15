use crate::a::batch_key::BatchKey;
use crate::b::batch_payload::BatchPayload;
use crate::g::chain_input::ChainInput;
use crate::l::engine_step::EngineStep;
use crate::h::op_meta::OpMeta;
use crate::a::operation_kind::OperationKind;
use crate::g::operation_node::OperationNode;
use crate::h::planned_operation::PlannedOperation;
use crate::d::ram_data::RamData;
use crate::c::resident_task::ResidentTask;
use crate::b::resident_task_error::ResidentTaskError;
use crate::f::step_output::StepOutput;
use crate::i::step_payload::StepPayload;
use crate::j::batch_key_for::batch_key_for;
use crate::h::step_input::step_input;
use std::cmp::PartialEq;
use std::option::Option::Some;
use std::option::Option;
use std::vec::Vec;
use crate::a::operation_kind::OperationKind::Embedding;
use crate::d::ram_data::RamData::TokenSequences;
use crate::f::step_output::StepOutput::Ram;

/// Rows are the token sequences of Embedding steps, consistent with `batch_info_for`.
impl BatchPayload for EngineStep<ResidentTask, ResidentTaskError> {
    fn batch_key(&self) -> Option<BatchKey> {
        batch_key_for(&self.step.node.operation)
    }

    fn sequences(&self) -> &[Vec<u32>] {
        if self.step.node.operation.kind() != Embedding {
            return &[];
        }
        match step_input(&self.step.node.input) {
            Some(Ram(TokenSequences(sequences))) => sequences,
            _ => &[],
        }
    }
}
