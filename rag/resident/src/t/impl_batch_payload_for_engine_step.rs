use crate::a::batch_key::BatchKey;
use crate::a::operation_kind::OperationKind;
use crate::b::batch_payload::BatchPayload;
use crate::d::ram_data::RamData;
use crate::f::step_output::StepOutput;
use crate::l::engine_step::EngineStep;
use crate::t::batch_key_for::batch_key_for;
use crate::t::resident_task::ResidentTask;
use crate::t::resident_task_error::ResidentTaskError;
use crate::t::step_input::step_input;
use std::option::Option::Some;
use std::option::Option;
use std::vec::Vec;

/// Rows are the token sequences of Embedding steps, consistent with `batch_info_for`.
impl BatchPayload for EngineStep<ResidentTask, ResidentTaskError> {
    fn batch_key(&self) -> Option<BatchKey> {
        batch_key_for(&self.step.node.operation)
    }

    fn sequences(&self) -> &[Vec<u32>] {
        if self.step.node.operation.kind() != OperationKind::Embedding {
            return &[];
        }
        match step_input(&self.step.node.input) {
            Some(StepOutput::Ram(RamData::TokenSequences(sequences))) => sequences,
            _ => &[],
        }
    }
}

#[cfg(test)]
#[path = "test/impl_batch_payload_for_engine_step.rs"]
mod tests;
