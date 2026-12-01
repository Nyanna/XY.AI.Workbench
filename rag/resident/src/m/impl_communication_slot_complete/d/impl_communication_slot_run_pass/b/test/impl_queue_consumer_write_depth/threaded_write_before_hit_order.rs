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

#[test]
fn threaded_write_before_hit_order() {
    let (mut w, mut h, mut c) = channel(8, 8);
    const N: u64 = 20_000;
    let wt = std::thread::spawn(move || {
        for i in 0..N {
            while w.push(writeHit(i)).is_err() {
                std::thread::yield_now();
            }
            while h.push(hitHit(i)).is_err() {
                std::thread::yield_now();
            }
        }
    });
    let mut seen_writes = 0u64;
    let mut seen_hits = 0u64;
    while seen_hits < N {
        let d = c.drain();
        for (i, x) in d.writes.iter().enumerate() {
            assert_eq!(* x, writeHit(seen_writes + i as u64));
        }
        seen_writes += d.writes.len() as u64;
        for (i, x) in d.hits.iter().enumerate() {
            assert_eq!(* x, hitHit(seen_hits + i as u64));
        }
        seen_hits += d.hits.len() as u64;
        assert!(seen_writes >= seen_hits);
    }
    wt.join().unwrap();
}
