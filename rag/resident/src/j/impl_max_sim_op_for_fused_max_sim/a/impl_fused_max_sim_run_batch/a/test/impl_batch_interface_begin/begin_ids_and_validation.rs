use crate::b::batch_error_kernel::BatchErrorKernel;
use crate::a::batch_id::BatchId;
use crate::g::batch_interface::BatchInterface;
use crate::b::batch_mode::BatchMode;
use crate::e::batch_spec::BatchSpec;
use crate::a::launch_outcome::LaunchOutcome;
#[cfg(test)]
use crate::j::impl_max_sim_op_for_fused_max_sim::a::impl_fused_max_sim_run_batch::a::impl_batch_interface_begin::tests::script_kernel::ScriptKernel;
#[cfg(test)]
use crate::j::impl_max_sim_op_for_fused_max_sim::a::impl_fused_max_sim_run_batch::a::impl_batch_interface_begin::tests::scripted_kernel::scriptedKernel;
#[cfg(test)]
use crate::j::impl_max_sim_op_for_fused_max_sim::a::impl_fused_max_sim_run_batch::a::impl_batch_interface_begin::tests::spec_kernel::specKernel;
use std::cmp::PartialOrd;
use std::result::Result::Err;

#[test]
fn begin_ids_and_validation() {
    let bi = BatchInterface::new(scriptedKernel(0, vec![]));
    assert!(matches!(bi.begin(specKernel(0), BatchMode::Normal), Err(BatchErrorKernel::InvalidSpec(_))));
    let a = bi.begin(specKernel(1), BatchMode::Normal).unwrap();
    let b = bi.begin(specKernel(1), BatchMode::Normal).unwrap();
    assert!(a < b);
}
