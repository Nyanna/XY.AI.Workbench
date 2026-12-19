use crate::a::operation_kind::OperationKind;
use crate::a::resource_kind::ResourceKind;
/// Whether the CPU resource of kind `resource` executes `op`.
pub(crate) fn cpu_op_accepted(resource: ResourceKind, op: OperationKind) -> bool {
    matches!(
        (resource, op), (ResourceKind::Tokenizer | ResourceKind::Normalizer,
        OperationKind::Tokenization) | (ResourceKind::Tokenizer, OperationKind::Chunking)
        | (ResourceKind::Encoder, OperationKind::Embedding | OperationKind::Pooling |
        OperationKind::L2Normalization) | (ResourceKind::Index,
        OperationKind::IndexWrite) | (ResourceKind::Scorer, OperationKind::Similarity |
        OperationKind::TopK)
    )
}
