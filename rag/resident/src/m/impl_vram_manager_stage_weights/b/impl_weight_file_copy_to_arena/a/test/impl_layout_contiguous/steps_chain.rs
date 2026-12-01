use crate::g::chain_input::ChainInput;
#[cfg(test)]
use crate::m::impl_vram_manager_stage_weights::b::impl_weight_file_copy_to_arena::a::impl_layout_contiguous::tests::log_chain::LogChain;
use crate::i::start_chain::a::step_factory::StepFactory;
use crate::b::task_context::TaskContext;
#[cfg(test)]
use crate::m::impl_vram_manager_stage_weights::b::impl_weight_file_copy_to_arena::a::impl_layout_contiguous::tests::test_op_chain::TestOpChain;
use std::clone::Clone;
use std::iter::Iterator;
use std::string::String;
use std::sync::Arc;
use std::sync::atomic::AtomicUsize;
use std::sync::atomic::Ordering;
use std::vec::Vec;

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
                built.fetch_add(1, Ordering::SeqCst);
                log.lock().unwrap().push((index, input.clone()));
                TestOpChain::new(index)
            });
            factory
        })
        .collect()
}
