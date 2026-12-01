use crate::b::load_meter::LoadMeter;
use crate::b::load_report::LoadReport;
use std::marker::Send;
use std::marker::Sync;

#[test]
fn types_are_send_syncLoad() {
    fn assert_send_sync<T: Send + Sync + 'static>() {}
    assert_send_sync::<LoadMeter>();
    assert_send_sync::<LoadReport>();
}
