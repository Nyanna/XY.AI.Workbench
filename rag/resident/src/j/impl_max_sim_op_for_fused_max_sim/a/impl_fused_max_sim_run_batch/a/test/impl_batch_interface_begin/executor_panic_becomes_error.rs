use crate::b::batch_error_kernel::BatchErrorKernel;
use crate::a::batch_id::BatchId;
use crate::c::batch_inputs::BatchInputs;
use crate::g::batch_interface::BatchInterface;
use crate::b::batch_mode::BatchMode;
use crate::e::batch_spec::BatchSpec;
use crate::a::launch_outcome::LaunchOutcome;
#[cfg(test)]
use crate::j::impl_max_sim_op_for_fused_max_sim::a::impl_fused_max_sim_run_batch::a::impl_batch_interface_begin::tests::panic_exec::PanicExec;
use crate::b::region_handle::RegionHandle;
use crate::c::used_range::UsedRange;
#[cfg(test)]
use crate::j::impl_max_sim_op_for_fused_max_sim::a::impl_fused_max_sim_run_batch::a::impl_batch_interface_begin::tests::inputs_kernel::inputsKernel;
#[cfg(test)]
use crate::j::impl_max_sim_op_for_fused_max_sim::a::impl_fused_max_sim_run_batch::a::impl_batch_interface_begin::tests::region_kernel::regionKernel;
#[cfg(test)]
use crate::j::impl_max_sim_op_for_fused_max_sim::a::impl_fused_max_sim_run_batch::a::impl_batch_interface_begin::tests::spec_kernel::specKernel;
use std::result::Result::Err;

#[test]
fn executor_panic_becomes_error() {
    let bi = BatchInterface::new(PanicExec);
    let id = bi.begin(specKernel(2), BatchMode::Normal).unwrap();
    bi.assign_ranges(id, &[regionKernel(0, 16)]).unwrap();
    assert!(matches!(bi.run(id, &inputsKernel()), Err(BatchErrorKernel::Executor(_))));
    assert!(matches!(bi.run(id, &inputsKernel()), Err(BatchErrorKernel::Executor(_))));
    assert!(bi.end(id).is_ok());
}
