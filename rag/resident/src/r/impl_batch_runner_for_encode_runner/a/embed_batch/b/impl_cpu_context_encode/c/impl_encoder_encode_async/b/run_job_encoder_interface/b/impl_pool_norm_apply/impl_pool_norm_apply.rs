use crate::b::pool_norm::PoolNorm;
use crate::a::pool_norm_error::PoolNormError;
use crate::r::impl_batch_runner_for_encode_runner::a::embed_batch::b::impl_cpu_context_encode::c::impl_encoder_encode_async::b::run_job_encoder_interface::a::pool_norm_output::PoolNormOutput;
use std::result::Result::Ok;
use std::result::Result;

impl PoolNorm {
    pub(crate) fn apply(
        &self,
        hidden: &[f32],
        mask: &[u8],
        batch: usize,
        seq: usize,
    ) -> Result<PoolNormOutput, PoolNormError> {
        let mut vectors = self.pool(hidden, mask, batch, seq)?;
        let degenerate_count = self.normalize(&mut vectors)?;
        let num_vectors = vectors.len() / self.dim;
        Ok(PoolNormOutput {
            vectors,
            num_vectors,
            degenerate_count,
        })
    }
}

#[cfg(test)]
#[path = "test/impl_pool_norm_apply.rs"]
mod tests;
