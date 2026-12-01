#[cfg(test)]
use crate::f::impl_fmt_display_for_event::a::impl_event_device::tests::fake_stream_device::FakeStreamDevice;
use crate::b::stream_backend::StreamBackend;

#[test]
fn streams_hide_their_type_unless_the_binding_opts_in() {
    assert!(FakeStreamDevice { fail : false } .as_any().is_none());
}
