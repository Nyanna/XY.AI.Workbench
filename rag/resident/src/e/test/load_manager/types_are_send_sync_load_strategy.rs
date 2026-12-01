use crate::e::load_manager::LoadManager;
use crate::d::load_plan::LoadPlan;
use crate::a::load_policy::LoadPolicy;
use crate::a::uniform_geometry::UniformGeometry;
use std::marker::Send;
use std::marker::Sync;

#[test]
fn types_are_send_syncLoadStrategy() {
    fn assert_send_sync<T: Send + Sync>() {}
    assert_send_sync::<UniformGeometry>();
    assert_send_sync::<LoadPolicy>();
    assert_send_sync::<LoadPlan>();
    assert_send_sync::<LoadManager>();
}
