use crate::q::impl_batch_runner_for_gpu_index_write_runner::c::impl_index_sync_pass::c::impl_communication_slot_complete::b::impl_communication_slot_run_pass::a::drained::Drained;
use crate::c::hit_producer::HitProducer;
use crate::c::queue_consumer::QueueConsumer;
use crate::c::write_producer::WriteProducer;
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::b::gpu_index_write_runner_for::a::impl_index_sync_new::a::channel_fn::channel;
use std::default::Default;

#[test]
fn drain_empty_is_default() {
    let (_w, _h, mut c) = channel(2, 2);
    assert_eq!(c.drain(), Drained::default());
}
