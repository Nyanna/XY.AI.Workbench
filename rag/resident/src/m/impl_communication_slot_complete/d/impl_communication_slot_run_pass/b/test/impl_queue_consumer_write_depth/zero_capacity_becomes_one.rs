use crate::b::embedding_write::EmbeddingWrite;
use crate::c::hit_producer::HitProducer;
use crate::b::push_error::PushError;
use crate::c::queue_consumer::QueueConsumer;
use crate::c::write_producer::WriteProducer;
use crate::d::channel_fn::channel;
#[cfg(test)]
use crate::m::impl_communication_slot_complete::d::impl_communication_slot_run_pass::b::impl_queue_consumer_write_depth::tests::write_hit::writeHit;

#[test]
fn zero_capacity_becomes_one() {
    let (mut w, h, _c) = channel(0, 0);
    assert_eq!(w.capacity(), 1);
    assert_eq!(h.capacity(), 1);
    assert!(w.push(writeHit(1)).is_ok());
    assert!(w.push(writeHit(2)).is_err());
}
