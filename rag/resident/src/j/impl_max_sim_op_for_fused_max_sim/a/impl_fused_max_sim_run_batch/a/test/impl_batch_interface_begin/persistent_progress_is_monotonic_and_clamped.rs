use crate::b::batch_error_kernel::BatchErrorKernel;
use crate::a::batch_id::BatchId;
use crate::g::batch_interface::BatchInterface;
use crate::b::batch_mode::BatchMode;
use crate::e::batch_spec::BatchSpec;
#[cfg(test)]
use crate::j::impl_max_sim_op_for_fused_max_sim::a::impl_fused_max_sim_run_batch::a::impl_batch_interface_begin::tests::counter::Counter;
use crate::d::event::Event;
use crate::a::launch_outcome::LaunchOutcome;
#[cfg(test)]
use crate::j::impl_max_sim_op_for_fused_max_sim::a::impl_fused_max_sim_run_batch::a::impl_batch_interface_begin::tests::script_kernel::ScriptKernel;
#[cfg(test)]
use crate::j::impl_max_sim_op_for_fused_max_sim::a::impl_fused_max_sim_run_batch::a::impl_batch_interface_begin::tests::scripted_kernel::scriptedKernel;
#[cfg(test)]
use crate::j::impl_max_sim_op_for_fused_max_sim::a::impl_fused_max_sim_run_batch::a::impl_batch_interface_begin::tests::spec_kernel::specKernel;
use std::clone::Clone;
use std::default::Default;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::sync::Arc;
use std::sync::atomic::Ordering;

#[test]
fn persistent_progress_is_monotonic_and_clamped() {
    let bi = BatchInterface::new(scriptedKernel(0, vec![]));
    let counter = Arc::new(Counter::default());
    let id = bi
        .begin(specKernel(10), BatchMode::Persistent { counter: counter.clone() })
        .unwrap();
    assert!(matches!(bi.event(id), Err(BatchErrorKernel::InvalidSpec(_))));
    assert_eq!(bi.progress(id), Ok(0));
    counter.0.store(5, Ordering::SeqCst);
    assert_eq!(bi.progress(id), Ok(5));
    counter.0.store(2, Ordering::SeqCst);
    assert_eq!(bi.progress(id), Ok(5));
    counter.0.store(100, Ordering::SeqCst);
    assert_eq!(bi.progress(id), Ok(10));
}
