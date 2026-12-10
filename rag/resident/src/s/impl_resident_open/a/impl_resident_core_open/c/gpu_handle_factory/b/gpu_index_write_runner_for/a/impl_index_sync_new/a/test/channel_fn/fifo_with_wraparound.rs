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
