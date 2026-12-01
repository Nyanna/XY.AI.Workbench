use crate::e::gpu_write_ticket::GpuWriteTicket;
use crate::d::output_error::OutputError;
use crate::f::write_embeddings::a::write_report::WriteReport;
#[cfg(test)]
use crate::f::write_embeddings::a::write_report::tests::assert_static_embedding::assert_staticEmbedding;

#[test]
fn error_types_are_send_sync_static() {
    assert_staticEmbedding::<OutputError>();
    assert_staticEmbedding::<WriteReport>();
    assert_staticEmbedding::<GpuWriteTicket>();
}
