use crate::b::batch_error_kernel::BatchErrorKernel;
use crate::a::batch_id::BatchId;
use crate::c::batch_inputs::BatchInputs;
use crate::g::batch_interface::BatchInterface;
use crate::b::batch_mode::BatchMode;
use crate::e::batch_spec::BatchSpec;
use crate::d::event::Event;
use crate::b::event_error::EventError;
use crate::a::launch_outcome::LaunchOutcome;
use crate::b::region_handle::RegionHandle;
#[cfg(test)]
use crate::j::impl_max_sim_op_for_fused_max_sim::a::impl_fused_max_sim_run_batch::a::impl_batch_interface_begin::tests::script_kernel::ScriptKernel;
use crate::c::used_range::UsedRange;
#[cfg(test)]
use crate::j::impl_max_sim_op_for_fused_max_sim::a::impl_fused_max_sim_run_batch::a::impl_batch_interface_begin::tests::inputs_kernel::inputsKernel;
#[cfg(test)]
use crate::j::impl_max_sim_op_for_fused_max_sim::a::impl_fused_max_sim_run_batch::a::impl_batch_interface_begin::tests::region_kernel::regionKernel;
#[cfg(test)]
use crate::j::impl_max_sim_op_for_fused_max_sim::a::impl_fused_max_sim_run_batch::a::impl_batch_interface_begin::tests::scripted_kernel::scriptedKernel;
#[cfg(test)]
use crate::j::impl_max_sim_op_for_fused_max_sim::a::impl_fused_max_sim_run_batch::a::impl_batch_interface_begin::tests::spec_kernel::specKernel;
use std::clone::Clone;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::string::ToString;
use std::sync::Arc;

#[test]
fn executor_error_keeps_state() {
    let exec = scriptedKernel(4, vec![Err("boom".to_string())]);
    let bi = BatchInterface::new(Arc::clone(&exec));
    let id = bi.begin(specKernel(2), BatchMode::Normal).unwrap();
    let r = regionKernel(0, 16);
    bi.assign_ranges(id, &[r]).unwrap();
    let event = bi.event(id).unwrap();

    assert_eq!(bi.run(id, &inputsKernel()), Err(BatchErrorKernel::Executor("boom".to_string())));
    assert_eq!(event.is_complete(), Ok(false));
    assert_eq!(bi.progress(id), Ok(0));
    assert_eq!(bi.end(id).unwrap(), vec![UsedRange { region: r, used: 0 }]);
}
