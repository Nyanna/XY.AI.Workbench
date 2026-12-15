use crate::g::chain_input::ChainInput;
use crate::f::chain_kind::ChainKind;
use crate::i::start_chain::b::chain_start::ChainStart;
use crate::i::impl_collector_chain_collect::a::collected_result::CollectedResult;
use crate::h::collector_chain::CollectorChain;
use crate::a::entry_id::EntryId;
use crate::b::hit_result::HitResult;
use crate::d::ram_data::RamData;
use crate::b::result_error_chain::ResultErrorChain;
use crate::f::step_output::StepOutput;
use crate::f::task::Task;
use crate::c::task_result::TaskResult;
use crate::s::impl_batch_runner_for_gpu_encode_runner::a::impl_operation_node_materialize::tests::test_op_chain::TestOpChain;
use crate::s::impl_batch_runner_for_gpu_encode_runner::a::impl_operation_node_materialize::tests::ram::ram;
use crate::s::impl_batch_runner_for_gpu_encode_runner::a::impl_operation_node_materialize::tests::similarity_kind::similarity_kind;
use crate::s::impl_batch_runner_for_gpu_encode_runner::a::impl_operation_node_materialize::tests::start::start;
use crate::s::impl_batch_runner_for_gpu_encode_runner::a::impl_operation_node_materialize::tests::store_chain::storeChain;
use std::result::Result::Ok;
use crate::c::task_result::TaskResult::Hits;
use crate::d::ram_data::RamData::HitList;

#[test]
fn similarity_hit_list_becomes_hits() {
    let (chain, _, _, _) = start(similarity_kind(vec![vec![1.0]], 5), 1);
    storeChain(&chain, ram(HitList(vec![(EntryId(7), 0.9), (EntryId(3), 0.1)])));
    let expected = Hits(
        vec![
            HitResult { id : EntryId(7), score : 0.9, stale : false }, HitResult { id : EntryId(3),
            score : 0.1, stale : false },
        ],
    );
    assert_eq!(chain.collector.collect(), Ok(CollectedResult::Task(expected)));
}
