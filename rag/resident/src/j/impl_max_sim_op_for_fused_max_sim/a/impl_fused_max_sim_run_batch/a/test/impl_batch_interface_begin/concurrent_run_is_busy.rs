use crate::b::batch_error_kernel::BatchErrorKernel;
use crate::a::batch_id::BatchId;
use crate::c::batch_inputs::BatchInputs;
use crate::g::batch_interface::BatchInterface;
use crate::b::batch_mode::BatchMode;
use crate::e::batch_spec::BatchSpec;
use crate::d::event::Event;
use crate::b::event_error::EventError;
#[cfg(test)]
use crate::j::impl_max_sim_op_for_fused_max_sim::a::impl_fused_max_sim_run_batch::a::impl_batch_interface_begin::tests::gate_kernel::GateKernel;
use crate::a::launch_outcome::LaunchOutcome;
use crate::b::region_handle::RegionHandle;
use crate::c::used_range::UsedRange;
#[cfg(test)]
use crate::j::impl_max_sim_op_for_fused_max_sim::a::impl_fused_max_sim_run_batch::a::impl_batch_interface_begin::tests::inputs_kernel::inputsKernel;
#[cfg(test)]
use crate::j::impl_max_sim_op_for_fused_max_sim::a::impl_fused_max_sim_run_batch::a::impl_batch_interface_begin::tests::region_kernel::regionKernel;
#[cfg(test)]
use crate::j::impl_max_sim_op_for_fused_max_sim::a::impl_fused_max_sim_run_batch::a::impl_batch_interface_begin::tests::spec_kernel::specKernel;
use std::clone::Clone;
use std::ops::Deref;
use std::ops::DerefMut;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::sync::Arc;
use std::sync::Condvar;
use std::sync::Mutex;

#[test]
fn concurrent_run_is_busy() {
    let gate = Arc::new(GateKernel {
        entered: (Mutex::new(false), Condvar::new()),
        release: (Mutex::new(false), Condvar::new()),
    });
    let bi = Arc::new(BatchInterface::new(Arc::clone(&gate)));
    let id = bi.begin(specKernel(2), BatchMode::Normal).unwrap();
    let other = bi.begin(specKernel(2), BatchMode::Normal).unwrap();
    bi.assign_ranges(id, &[regionKernel(0, 8)]).unwrap();

    let worker = {
        let bi = Arc::clone(&bi);
        std::thread::spawn(move || bi.run(id, &inputsKernel()))
    };
    {
        let mut entered = gate.entered.0.lock().unwrap();
        while !*entered {
            entered = gate.entered.1.wait(entered).unwrap();
        }
    }

    assert_eq!(bi.run(id, &inputsKernel()), Err(BatchErrorKernel::Busy));
    assert_eq!(bi.assign_ranges(id, &[regionKernel(8, 8)]), Err(BatchErrorKernel::Busy));
    assert_eq!(bi.end(id), Err(BatchErrorKernel::Busy));
    assert_eq!(bi.progress(id), Ok(0));
    assert_eq!(bi.event(id).unwrap().is_complete(), Ok(false));
    assert_eq!(bi.progress(other), Ok(0));
    assert!(bi.end(other).is_ok());

    *gate.release.0.lock().unwrap() = true;
    gate.release.1.notify_all();
    assert_eq!(worker.join().unwrap(), Ok(LaunchOutcome::Hits { hits: 1 }));
    assert_eq!(bi.progress(id), Ok(2));
    assert_eq!(bi.end(id).unwrap().len(), 1);
}
