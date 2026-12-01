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

#[test]
fn depth_tracking() {
    let (mut w, mut h, mut c) = channel(4, 4);
    w.push(writeHit(1)).unwrap();
    h.push(hitHit(1)).unwrap();
    assert_eq!((w.depth(), h.depth()), (1, 1));
    assert_eq!((c.write_depth(), c.hit_depth()), (1, 1));
    c.drain();
    assert_eq!((c.write_depth(), c.hit_depth()), (0, 0));
}
