use crate::b::batch_error_kernel::BatchErrorKernel;
use crate::a::batch_id::BatchId;
use crate::c::batch_inputs::BatchInputs;
use crate::g::batch_interface::BatchInterface;
use crate::b::batch_mode::BatchMode;
use crate::e::batch_spec::BatchSpec;
use crate::a::launch_outcome::LaunchOutcome;
#[cfg(test)]
use crate::j::impl_max_sim_op_for_fused_max_sim::a::impl_fused_max_sim_run_batch::a::impl_batch_interface_begin::tests::script_kernel::ScriptKernel;
#[cfg(test)]
use crate::j::impl_max_sim_op_for_fused_max_sim::a::impl_fused_max_sim_run_batch::a::impl_batch_interface_begin::tests::inputs_kernel::inputsKernel;
#[cfg(test)]
use crate::j::impl_max_sim_op_for_fused_max_sim::a::impl_fused_max_sim_run_batch::a::impl_batch_interface_begin::tests::scripted_kernel::scriptedKernel;
#[cfg(test)]
use crate::j::impl_max_sim_op_for_fused_max_sim::a::impl_fused_max_sim_run_batch::a::impl_batch_interface_begin::tests::spec_kernel::specKernel;
use std::clone::Clone;
use std::result::Result::Err;
use std::sync::Arc;

#[test]
fn run_without_ranges_needs_ranges() {
    let exec = scriptedKernel(0, vec![]);
    let bi = BatchInterface::new(Arc::clone(&exec));
    let id = bi.begin(specKernel(2), BatchMode::Normal).unwrap();
    assert_eq!(bi.run(id, &inputsKernel()), Err(BatchErrorKernel::NeedsRanges));
    assert!(exec.calls.lock().unwrap().is_empty());
}
