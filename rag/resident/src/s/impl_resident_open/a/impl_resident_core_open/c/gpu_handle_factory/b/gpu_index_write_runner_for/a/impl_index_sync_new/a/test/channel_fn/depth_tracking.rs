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
