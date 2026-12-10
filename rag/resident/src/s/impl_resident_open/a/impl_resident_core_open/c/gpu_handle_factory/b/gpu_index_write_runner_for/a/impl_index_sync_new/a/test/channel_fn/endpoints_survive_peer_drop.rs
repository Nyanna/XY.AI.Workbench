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
