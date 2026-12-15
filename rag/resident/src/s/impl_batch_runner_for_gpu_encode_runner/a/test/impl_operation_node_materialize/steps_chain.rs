use crate::g::chain_input::ChainInput;
use crate::s::impl_batch_runner_for_gpu_encode_runner::a::impl_operation_node_materialize::tests::log_chain::LogChain;
use crate::i::start_chain::a::step_factory::StepFactory;
use crate::b::task_context::TaskContext;
use crate::s::impl_batch_runner_for_gpu_encode_runner::a::impl_operation_node_materialize::tests::test_op_chain::TestOpChain;
use std::clone::Clone;
use std::iter::Iterator;
use std::string::String;
use std::sync::Arc;
use std::sync::atomic::AtomicUsize;
use std::sync::atomic::Ordering;
use std::vec::Vec;
use std::sync::atomic::Ordering::SeqCst;

pub(crate) fn stepsChain(
    count: usize,
    log: &LogChain,
    built: &Arc<AtomicUsize>,
) -> Vec<StepFactory<TestOpChain, String>> {
    (0..count)
        .map(|index| {
            let log = log.clone();
            let built = built.clone();
            let factory: StepFactory<TestOpChain, String> = Arc::new(move |input, _ctx| {
                built.fetch_add(1, SeqCst);
                log.lock().unwrap().push((index, input.clone()));
                TestOpChain::new(index)
            });
            factory
        })
        .collect()
}
