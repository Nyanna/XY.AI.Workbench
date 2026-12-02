use crate::a::operation_kind::OperationKind;

/// Every operation kind, in declaration order.
pub(crate) const OPERATION_KINDS: [OperationKind; 9] = [
    OperationKind::Tokenization,
    OperationKind::Embedding,
    OperationKind::Pooling,
    OperationKind::L2Normalization,
    OperationKind::Similarity,
    OperationKind::TopK,
    OperationKind::IndexWrite,
    OperationKind::Inference,
    OperationKind::DeviceToRam,
];
