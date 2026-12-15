use crate::a::operation_kind::OperationKind;
use crate::a::operation_kind::OperationKind::DeviceToRam;
use crate::a::operation_kind::OperationKind::Embedding;
use crate::a::operation_kind::OperationKind::IndexWrite;
use crate::a::operation_kind::OperationKind::Inference;
use crate::a::operation_kind::OperationKind::L2Normalization;
use crate::a::operation_kind::OperationKind::Pooling;
use crate::a::operation_kind::OperationKind::Similarity;
use crate::a::operation_kind::OperationKind::Tokenization;
use crate::a::operation_kind::OperationKind::TopK;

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
