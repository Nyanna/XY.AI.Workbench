use crate::b::batch_error_kernel::BatchErrorKernel;
use crate::a::batch_id::BatchId;
use crate::c::batch_inputs::BatchInputs;
use crate::g::batch_interface::BatchInterface;
use crate::b::batch_mode::BatchMode;
use crate::e::batch_spec::BatchSpec;
use crate::j::impl_max_sim_op_for_fused_max_sim::a::impl_fused_max_sim_run_batch::a::impl_batch_interface_begin::tests::counter::Counter;
use crate::a::launch_outcome::LaunchOutcome;
use crate::b::region_handle::RegionHandle;
use crate::j::impl_max_sim_op_for_fused_max_sim::a::impl_fused_max_sim_run_batch::a::impl_batch_interface_begin::tests::script_kernel::ScriptKernel;
use crate::j::impl_max_sim_op_for_fused_max_sim::a::impl_fused_max_sim_run_batch::a::impl_batch_interface_begin::tests::inputs_kernel::inputsKernel;
use crate::j::impl_max_sim_op_for_fused_max_sim::a::impl_fused_max_sim_run_batch::a::impl_batch_interface_begin::tests::region_kernel::regionKernel;
use crate::j::impl_max_sim_op_for_fused_max_sim::a::impl_fused_max_sim_run_batch::a::impl_batch_interface_begin::tests::scripted_kernel::scriptedKernel;
use crate::j::impl_max_sim_op_for_fused_max_sim::a::impl_fused_max_sim_run_batch::a::impl_batch_interface_begin::tests::spec_kernel::specKernel;
use std::clone::Clone;
use std::default::Default;
use std::result::Result::Ok;
use std::sync::Arc;
use crate::b::batch_mode::BatchMode::Persistent;

#[test]
fn persistent_run_finishes_without_event() {
    let exec = scriptedKernel(1, vec![Ok(LaunchOutcome::Hits { hits: 1 })]);
    let bi = BatchInterface::new(Arc::clone(&exec));
    let counter = Arc::new(Counter::default());
    let id = bi.begin(specKernel(4), Persistent { counter }).unwrap();
    bi.assign_ranges(id, &[regionKernel(0, 4)]).unwrap();
    assert_eq!(bi.run(id, &inputsKernel()), Ok(LaunchOutcome::Hits { hits: 1 }));
    assert_eq!(bi.progress(id), Ok(4));
}
