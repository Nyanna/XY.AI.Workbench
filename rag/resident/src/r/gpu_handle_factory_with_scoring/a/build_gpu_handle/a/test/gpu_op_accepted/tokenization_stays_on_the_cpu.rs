use crate::a::operation_kind::OperationKind;
use crate::a::resource_kind::ResourceKind;
use crate::r::gpu_handle_factory_with_scoring::a::build_gpu_handle::a::gpu_op_accepted::gpu_op_accepted;
use crate::a::operation_kind::OperationKind::Embedding;
use crate::a::operation_kind::OperationKind::L2Normalization;
use crate::a::operation_kind::OperationKind::Pooling;

#[test]
fn tokenization_stays_on_the_cpu() {
    assert!(!gpu_op_accepted(ResourceKind::Tokenizer, OperationKind::Tokenization));
    assert!(!gpu_op_accepted(ResourceKind::Normalizer, OperationKind::Tokenization));
    for op in [Embedding, Pooling, L2Normalization] {
        assert!(gpu_op_accepted(ResourceKind::Encoder, op), "{op:?}");
    }
    assert!(gpu_op_accepted(ResourceKind::Index, OperationKind::IndexWrite));
    assert!(gpu_op_accepted(ResourceKind::Scorer, OperationKind::Similarity));
    assert!(gpu_op_accepted(ResourceKind::Scorer, OperationKind::TopK));
    assert!(!gpu_op_accepted(ResourceKind::Scorer, Embedding));
}
