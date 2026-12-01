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
use std::sync::Arc;
use std::time::Duration;

#[test]
fn partial_then_resume() {
    let exec = scriptedKernel(
        8,
        vec![
            Ok(LaunchOutcome::Partial { queries_done: 3, hits: 5 }),
            Ok(LaunchOutcome::Hits { hits: 2 }),
        ],
    );
    let bi = BatchInterface::new(Arc::clone(&exec));
    let id = bi.begin(specKernel(10), BatchMode::Normal).unwrap();
    let (r1, r2) = (regionKernel(0, 8), regionKernel(8, 20));
    bi.assign_ranges(id, &[r1]).unwrap();
    let event = bi.event(id).unwrap();

    assert_eq!(bi.run(id, &inputsKernel()), Ok(LaunchOutcome::Partial { queries_done: 3, hits: 5 }));
    assert_eq!(event.is_complete(), Ok(false));
    assert_eq!(bi.progress(id), Ok(3));
    assert_eq!(bi.run(id, &inputsKernel()), Err(BatchErrorKernel::NeedsRanges));

    bi.assign_ranges(id, &[r2]).unwrap();
    assert_eq!(bi.run(id, &inputsKernel()), Ok(LaunchOutcome::Hits { hits: 2 }));
    assert_eq!(event.is_complete(), Ok(true));
    assert_eq!(bi.progress(id), Ok(10));
    assert_eq!(
        exec.calls.lock().unwrap().as_slice(),
        &[
            (0, vec![8], Duration::from_millis(7)),
            (3, vec![20], Duration::from_millis(7)),
        ]
    );
    assert_eq!(
        bi.end(id).unwrap(),
        vec![UsedRange { region: r1, used: 8 }, UsedRange { region: r2, used: 8 }]
    );
}
