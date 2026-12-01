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
use std::iter::Iterator;
use std::vec::Vec;

#[test]
fn fifo_with_wraparound() {
    let (mut w, mut h, mut c) = channel(3, 3);
    let mut next = 0;
    for round in 0..10 {
        for _ in 0..3 {
            w.push(writeHit(next)).unwrap();
            h.push(hitHit(next)).unwrap();
            next += 1;
        }
        let d = c.drain();
        let base = round * 3;
        assert_eq!(d.writes, (base..base + 3).map(writeHit).collect::< Vec < _ >> ());
        assert_eq!(d.hits, (base..base + 3).map(hitHit).collect::< Vec < _ >> ());
    }
}
