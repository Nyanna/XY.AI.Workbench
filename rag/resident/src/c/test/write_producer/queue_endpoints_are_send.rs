use crate::c::hit_producer::HitProducer;
use crate::c::queue_consumer::QueueConsumer;
use crate::c::write_producer::WriteProducer;
use std::marker::Send;

#[test]
fn queue_endpoints_are_send() {
    fn check<T: Send>() {}
    check::<WriteProducer>();
    check::<HitProducer>();
    check::<QueueConsumer>();
}
