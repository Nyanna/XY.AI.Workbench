use crate::b::pool_norm::PoolNorm;
use crate::a::pool_norm_error::PoolNormError;
use crate::r::impl_batch_runner_for_encode_runner::a::embed_batch::b::impl_cpu_context_encode::c::impl_encoder_encode_async::b::run_job_encoder_interface::a::pool_norm_output::PoolNormOutput;
use std::marker::Send;
use std::marker::Sync;

#[test]
fn pooling_types_are_send_sync() {
    fn check<T: Send + Sync>() {}
    check::<PoolNorm>();
    check::<PoolNormOutput>();
    check::<PoolNormError>();
}
