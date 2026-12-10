use crate::q::impl_batch_runner_for_gpu_index_write_runner::c::impl_index_sync_pass::c::impl_communication_slot_complete::b::impl_communication_slot_run_pass::a::drained::Drained;
use crate::b::embedding_write::EmbeddingWrite;
use crate::c::hit_producer::HitProducer;
use crate::b::push_error::PushError;
use crate::c::queue_consumer::QueueConsumer;
use crate::a::queue_error::QueueError;
use crate::c::write_producer::WriteProducer;
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::b::gpu_index_write_runner_for::a::impl_index_sync_new::a::channel_fn::channel;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::b::gpu_index_write_runner_for::a::impl_index_sync_new::a::channel_fn::tests::write_hit::writeHit;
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
