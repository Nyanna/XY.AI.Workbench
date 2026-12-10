use crate::d::event::Event;
use crate::b::event_error::EventError;
use crate::e::lane::Lane;
use crate::c::lane_error::LaneError;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_nvcc_compiler_nvcc_discover::impl_nvcc_compiler_nvcc_discover::tests::rig_driver::RigDriver;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_nvcc_compiler_nvcc_discover::impl_nvcc_compiler_nvcc_discover::tests::spin_cycles::SPIN_CYCLES;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_nvcc_compiler_nvcc_discover::impl_nvcc_compiler_nvcc_discover::tests::expect::expect;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_nvcc_compiler_nvcc_discover::impl_nvcc_compiler_nvcc_discover::tests::rig_driver_fn::rigDriver;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_nvcc_compiler_nvcc_discover::impl_nvcc_compiler_nvcc_discover::tests::run_driver::runDriver;
use std::cmp::PartialOrd;
use std::ops::Mul;
use std::time::Instant;

#[test]
fn launch_does_not_wait_for_the_kernel() {
    let rig = rigDriver();
    runDriver(&rig, 1, 0).unwrap();
    rig.lane.record_event().unwrap().wait().unwrap();
    let start = Instant::now();
    runDriver(&rig, 11, SPIN_CYCLES).unwrap();
    let launch_time = start.elapsed();
    rig.lane.record_event().unwrap().wait().unwrap();
    let total_time = start.elapsed();
    assert!(
        launch_time * 4 < total_time, "launch {launch_time:?}, total {total_time:?}"
    );
    expect(&rig, 11);
}
