use crate::f::impl_lane_record_event::impl_lane_record_event::tests::fake_stream_device::FakeStreamDevice;
use crate::b::stream_backend::StreamBackend;

#[test]
fn streams_hide_their_type_unless_the_binding_opts_in() {
    assert!(FakeStreamDevice { fail : false } .as_any().is_none());
}
