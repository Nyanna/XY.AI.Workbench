use crate::a::batch_id::BatchId;
use crate::c::batch_inputs::BatchInputs;
use crate::e::batch_spec::BatchSpec;
use crate::a::launch_outcome::LaunchOutcome;
use crate::c::range_cursor::RangeCursor;
use std::marker::Send;
use std::marker::Sync;
use std::result::Result;
use std::string::String;

/// Implemented by the backend; runs the kernel synchronously until completion or partial result.
pub(crate) trait BatchExecutor: Send + Sync {
    /// `queries_done` is the number of already completed queries (resume after partial).
    /// Embeddings are written only through `ranges`, in assignment order.
    fn launch(
        &self,
        id: BatchId,
        spec: &BatchSpec,
        inputs: &BatchInputs,
        queries_done: u32,
        ranges: &mut [RangeCursor],
    ) -> Result<LaunchOutcome, String>;
}
