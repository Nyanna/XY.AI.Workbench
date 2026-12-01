use crate::m::impl_communication_slot_complete::d::impl_communication_slot_run_pass::a::drained::Drained;
use crate::b::embedding_write::EmbeddingWrite;
use crate::c::hit_producer::HitProducer;
use crate::b::push_error::PushError;
use crate::c::queue_consumer::QueueConsumer;
use crate::a::queue_error::QueueError;
use crate::c::write_producer::WriteProducer;
use crate::d::channel_fn::channel;
#[cfg(test)]
use crate::m::impl_communication_slot_complete::d::impl_communication_slot_run_pass::b::impl_queue_consumer_write_depth::tests::write_hit::writeHit;
use std::string::ToString;

#[test]
fn full_returns_item_and_keeps_queue() {
    let (mut w, _h, mut c) = channel(2, 2);
    w.push(writeHit(1)).unwrap();
    w.push(writeHit(2)).unwrap();
    let err = w.push(writeHit(3)).unwrap_err();
    assert_eq!(err, PushError { item : writeHit(3), error : QueueError::Full });
    assert_eq!(err.to_string(), "queue full");
    assert_eq!(w.depth(), 2);
    assert_eq!(c.drain().writes, vec![writeHit(1), writeHit(2)]);
}
