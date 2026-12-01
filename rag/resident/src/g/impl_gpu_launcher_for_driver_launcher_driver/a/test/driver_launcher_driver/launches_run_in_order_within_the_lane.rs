use crate::d::event::Event;
use crate::b::event_error::EventError;
use crate::e::lane::Lane;
use crate::c::lane_error::LaneError;
#[cfg(test)]
use crate::g::impl_gpu_launcher_for_driver_launcher_driver::a::driver_launcher_driver::tests::rig_driver::RigDriver;
#[cfg(test)]
use crate::g::impl_gpu_launcher_for_driver_launcher_driver::a::driver_launcher_driver::tests::spin_cycles::SPIN_CYCLES;
#[cfg(test)]
use crate::g::impl_gpu_launcher_for_driver_launcher_driver::a::driver_launcher_driver::tests::expect::expect;
#[cfg(test)]
use crate::g::impl_gpu_launcher_for_driver_launcher_driver::a::driver_launcher_driver::tests::rig_driver_fn::rigDriver;
#[cfg(test)]
use crate::g::impl_gpu_launcher_for_driver_launcher_driver::a::driver_launcher_driver::tests::run_driver::runDriver;

#[test]
fn launches_run_in_order_within_the_lane() {
    let rig = rigDriver();
    runDriver(&rig, 100, SPIN_CYCLES).unwrap();
    runDriver(&rig, 500, 0).unwrap();
    rig.lane.record_event().unwrap().wait().unwrap();
    expect(&rig, 500);
}
