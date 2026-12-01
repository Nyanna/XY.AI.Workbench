use crate::m::impl_communication_slot_complete::d::impl_communication_slot_run_pass::a::drained::Drained;
use crate::b::embedding_write::EmbeddingWrite;
use crate::c::hit_producer::HitProducer;
use crate::b::kernel_hit::KernelHit;
use crate::b::push_error::PushError;
use crate::c::queue_consumer::QueueConsumer;
use crate::c::write_producer::WriteProducer;
use crate::d::channel_fn::channel;
#[cfg(test)]
use crate::m::impl_communication_slot_complete::d::impl_communication_slot_run_pass::b::impl_queue_consumer_write_depth::tests::hit_hit::hitHit;
#[cfg(test)]
use crate::m::impl_communication_slot_complete::d::impl_communication_slot_run_pass::b::impl_queue_consumer_write_depth::tests::write_hit::writeHit;
use std::mem::drop;

#[test]
fn endpoints_survive_peer_drop() {
    let (mut w, h, mut c) = channel(2, 2);
    w.push(writeHit(7)).unwrap();
    drop(w);
    drop(h);
    assert_eq!(c.drain().writes, vec![writeHit(7)]);
    let (mut w, mut h, c) = channel(2, 2);
    drop(c);
    assert!(w.push(writeHit(1)).is_ok());
    assert!(h.push(hitHit(1)).is_ok());
}
