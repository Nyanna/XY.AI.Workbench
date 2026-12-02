use crate::a::operation_kind::OperationKind;
use crate::t::op_class::OpClass;

/// Public class of an operation kind.
pub(crate) fn op_class_for(kind: OperationKind) -> OpClass {
    match kind {
        OperationKind::Tokenization => OpClass::Tokenization,
        OperationKind::Embedding => OpClass::Embedding,
        OperationKind::Pooling => OpClass::Pooling,
        OperationKind::L2Normalization => OpClass::L2Normalization,
        OperationKind::Similarity => OpClass::Similarity,
        OperationKind::TopK => OpClass::TopK,
        OperationKind::IndexWrite => OpClass::IndexWrite,
        OperationKind::Inference => OpClass::Inference,
        OperationKind::DeviceToRam => OpClass::DeviceToRam,
    }
}
