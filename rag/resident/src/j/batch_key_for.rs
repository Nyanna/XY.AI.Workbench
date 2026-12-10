use crate::a::batch_key::BatchKey;
use crate::a::model_id::ModelId;
use crate::a::operation_kind::OperationKind;
use crate::h::planned_operation::PlannedOperation;
use crate::e::resource_requirements::ResourceRequirements;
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
