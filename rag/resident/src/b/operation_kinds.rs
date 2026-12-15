use crate::a::operation_kind::OperationKind;

/// Every operation kind, in declaration order.
pub(crate) const OPERATION_KINDS: [OperationKind; 9] = [
    Tokenization,
    Embedding,
    Pooling,
    L2Normalization,
    Similarity,
    TopK,
    IndexWrite,
    Inference,
    DeviceToRam,
];
