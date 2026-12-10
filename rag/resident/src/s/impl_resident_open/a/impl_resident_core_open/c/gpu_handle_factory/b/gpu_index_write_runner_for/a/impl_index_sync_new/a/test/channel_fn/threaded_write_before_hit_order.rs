use crate::q::impl_batch_runner_for_gpu_index_write_runner::c::impl_index_sync_pass::c::impl_communication_slot_complete::b::impl_communication_slot_run_pass::a::drained::Drained;
use crate::b::embedding_write::EmbeddingWrite;
use crate::c::hit_producer::HitProducer;
use crate::b::kernel_hit::KernelHit;
use crate::b::push_error::PushError;
use crate::c::queue_consumer::QueueConsumer;
use crate::c::write_producer::WriteProducer;
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::b::gpu_index_write_runner_for::a::impl_index_sync_new::a::channel_fn::channel;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::b::gpu_index_write_runner_for::a::impl_index_sync_new::a::channel_fn::tests::hit_hit::hitHit;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::b::gpu_index_write_runner_for::a::impl_index_sync_new::a::channel_fn::tests::write_hit::writeHit;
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
