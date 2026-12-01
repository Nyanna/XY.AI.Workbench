use crate::b::has_operation_kind::HasOperationKind;
use crate::a::operation_kind::OperationKind;
#[cfg(test)]
use crate::m::impl_vram_manager_stage_weights::b::impl_weight_file_copy_to_arena::a::impl_layout_contiguous::tests::test_op_chain::TestOpChain;

impl HasOperationKind for TestOpChain {
    fn operation_kind(&self) -> OperationKind {
        OperationKind::Embedding
    }
}
