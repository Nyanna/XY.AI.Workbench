use crate::m::impl_communication_slot_complete::d::impl_communication_slot_run_pass::a::drained::Drained;
use crate::c::hit_producer::HitProducer;
use crate::c::queue_consumer::QueueConsumer;
use crate::c::write_producer::WriteProducer;
use crate::d::channel_fn::channel;
use std::default::Default;

#[test]
fn drain_empty_is_default() {
    let (_w, _h, mut c) = channel(2, 2);
    assert_eq!(c.drain(), Drained::default());
}
