use crate::a::batch_key::BatchKey;
use crate::a::operation_kind::OperationKind;
use crate::h::planned_operation::PlannedOperation;
use std::option::Option::None;
use std::option::Option::Some;
use std::option::Option;

/// Batch key of the batchable encoder-side operations: same operation kind and model.
pub(crate) fn batch_key_for(op: &PlannedOperation) -> Option<BatchKey> {
    let kind = op.kind();
    if !matches!(kind, OperationKind::Tokenization | OperationKind::Embedding) {
        return None;
    }
    let model = op.resource().model()?;
    Some(BatchKey(format!("{kind:?}/{}", model.as_str())))
}

#[cfg(test)]
#[path = "test/batch_key_for.rs"]
mod tests;
