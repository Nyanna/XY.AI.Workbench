use crate::b::batch_error_kernel::BatchErrorKernel;
use crate::a::batch_id::BatchId;
use crate::g::batch_interface::BatchInterface;
use crate::b::batch_mode::BatchMode;
use crate::e::batch_spec::BatchSpec;
use crate::a::launch_outcome::LaunchOutcome;
use crate::b::region_handle::RegionHandle;
#[cfg(test)]
use crate::j::impl_max_sim_op_for_fused_max_sim::a::impl_fused_max_sim_run_batch::a::impl_batch_interface_begin::tests::script_kernel::ScriptKernel;
use crate::c::used_range::UsedRange;
#[cfg(test)]
use crate::j::impl_max_sim_op_for_fused_max_sim::a::impl_fused_max_sim_run_batch::a::impl_batch_interface_begin::tests::region_kernel::regionKernel;
#[cfg(test)]
use crate::j::impl_max_sim_op_for_fused_max_sim::a::impl_fused_max_sim_run_batch::a::impl_batch_interface_begin::tests::scripted_kernel::scriptedKernel;
#[cfg(test)]
use crate::j::impl_max_sim_op_for_fused_max_sim::a::impl_fused_max_sim_run_batch::a::impl_batch_interface_begin::tests::spec_kernel::specKernel;

#[test]
fn end_without_finishing_reports_unused() {
    let bi = BatchInterface::new(scriptedKernel(0, vec![]));
    let id = bi.begin(specKernel(2), BatchMode::Normal).unwrap();
    let (r1, r2) = (regionKernel(0, 4), regionKernel(4, 4));
    bi.assign_ranges(id, &[r1, r2]).unwrap();
    assert_eq!(
        bi.end(id).unwrap(),
        vec![UsedRange { region: r1, used: 0 }, UsedRange { region: r2, used: 0 }]
    );
}
