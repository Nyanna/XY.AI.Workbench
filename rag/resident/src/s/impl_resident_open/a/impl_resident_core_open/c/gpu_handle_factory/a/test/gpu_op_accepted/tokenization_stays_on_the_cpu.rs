use crate::a::operation_kind::OperationKind;
use crate::a::resource_kind::ResourceKind;
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_op_accepted::gpu_op_accepted;

#[test]
fn tokenization_stays_on_the_cpu() {
    assert!(!gpu_op_accepted(ResourceKind::Tokenizer, OperationKind::Tokenization));
    assert!(!gpu_op_accepted(ResourceKind::Normalizer, OperationKind::Tokenization));
    for op in [OperationKind::Embedding, OperationKind::Pooling, OperationKind::L2Normalization] {
        assert!(gpu_op_accepted(ResourceKind::Encoder, op), "{op:?}");
    }
    assert!(gpu_op_accepted(ResourceKind::Index, OperationKind::IndexWrite));
    assert!(gpu_op_accepted(ResourceKind::Scorer, OperationKind::Similarity));
    assert!(gpu_op_accepted(ResourceKind::Scorer, OperationKind::TopK));
    assert!(!gpu_op_accepted(ResourceKind::Scorer, OperationKind::Embedding));
}
