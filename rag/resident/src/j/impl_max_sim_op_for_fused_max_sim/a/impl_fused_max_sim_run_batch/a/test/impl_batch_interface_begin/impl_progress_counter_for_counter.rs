use crate::j::impl_max_sim_op_for_fused_max_sim::a::impl_fused_max_sim_run_batch::a::impl_batch_interface_begin::tests::counter::Counter;
use crate::a::progress_counter::ProgressCounter;
use std::sync::atomic::Ordering;
use std::sync::atomic::Ordering::SeqCst;

impl ProgressCounter for Counter {
    fn load(&self) -> u64 {
        self.0.load(SeqCst)
    }
}
