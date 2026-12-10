use crate::b::embedding_write::EmbeddingWrite;
use crate::c::hit_producer::HitProducer;
use crate::b::push_error::PushError;
use crate::c::queue_consumer::QueueConsumer;
use crate::c::write_producer::WriteProducer;
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::b::gpu_index_write_runner_for::a::impl_index_sync_new::a::channel_fn::channel;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::b::gpu_index_write_runner_for::a::impl_index_sync_new::a::channel_fn::tests::write_hit::writeHit;

#[test]
fn zero_capacity_becomes_one() {
    let (mut w, h, _c) = channel(0, 0);
    assert_eq!(w.capacity(), 1);
    assert_eq!(h.capacity(), 1);
    assert!(w.push(writeHit(1)).is_ok());
    assert!(w.push(writeHit(2)).is_err());
}
