use crate::g::chain_input::ChainInput;
use crate::f::chain_kind::ChainKind;
use crate::i::start_chain::b::chain_start::ChainStart;
use crate::i::impl_collector_chain_collect::a::collected_result::CollectedResult;
use crate::h::collector_chain::CollectorChain;
use crate::a::data_shape::DataShape;
use crate::a::entry_id::EntryId;
use crate::d::ram_data::RamData;
use crate::b::result_error_chain::ResultErrorChain;
use crate::f::step_output::StepOutput;
use crate::f::task::Task;
#[cfg(test)]
use crate::s::impl_batch_runner_for_gpu_encode_runner::a::impl_operation_node_materialize::tests::test_op_chain::TestOpChain;
#[cfg(test)]
use crate::s::impl_batch_runner_for_gpu_encode_runner::a::impl_operation_node_materialize::tests::embedding_kind::embedding_kind;
#[cfg(test)]
use crate::s::impl_batch_runner_for_gpu_encode_runner::a::impl_operation_node_materialize::tests::ram::ram;
#[cfg(test)]
use crate::s::impl_batch_runner_for_gpu_encode_runner::a::impl_operation_node_materialize::tests::start::start;
#[cfg(test)]
use crate::s::impl_batch_runner_for_gpu_encode_runner::a::impl_operation_node_materialize::tests::store_chain::storeChain;
use std::result::Result::Err;
use std::vec::Vec;

#[test]
fn embedding_rejects_other_shapes() {
    let (chain, _, _, _) = start(embedding_kind(&["a"]), 1);
    storeChain(&chain, ram(RamData::HitList(Vec::new())));
    assert_eq!(
        chain.collector.collect(), Err(ResultErrorChain::KindMismatch { task_kind :
        "embedding", found : DataShape::HitList })
    );
}
