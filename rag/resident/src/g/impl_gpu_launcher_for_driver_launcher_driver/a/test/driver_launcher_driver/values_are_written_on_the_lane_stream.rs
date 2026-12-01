use crate::d::event::Event;
use crate::b::event_error::EventError;
use crate::e::lane::Lane;
use crate::c::lane_error::LaneError;
#[cfg(test)]
use crate::g::impl_gpu_launcher_for_driver_launcher_driver::a::driver_launcher_driver::tests::rig_driver::RigDriver;
#[cfg(test)]
use crate::g::impl_gpu_launcher_for_driver_launcher_driver::a::driver_launcher_driver::tests::expect::expect;
#[cfg(test)]
use crate::g::impl_gpu_launcher_for_driver_launcher_driver::a::driver_launcher_driver::tests::rig_driver_fn::rigDriver;
#[cfg(test)]
use crate::g::impl_gpu_launcher_for_driver_launcher_driver::a::driver_launcher_driver::tests::run_driver::runDriver;

#[test]
fn values_are_written_on_the_lane_stream() {
    let rig = rigDriver();
    runDriver(&rig, 7, 0).unwrap();
    rig.lane.record_event().unwrap().wait().unwrap();
    expect(&rig, 7);
}
