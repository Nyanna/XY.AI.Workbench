use crate::i::start_chain::a::chain_node::ChainNode;
#[cfg(test)]
use crate::m::impl_vram_manager_stage_weights::b::impl_weight_file_copy_to_arena::a::impl_layout_contiguous::tests::test_op_chain::TestOpChain;
use std::string::String;

pub(crate) type NodeChain = ChainNode<TestOpChain, String, String>;
