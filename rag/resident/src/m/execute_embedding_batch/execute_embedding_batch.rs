use crate::f::allocator::Allocator;
use crate::b::batch_error_kernel::BatchErrorKernel;
use crate::f::batch_executor::BatchExecutor;
use crate::a::batch_id::BatchId;
use crate::m::execute_embedding_batch::a::batch_input::BatchInput;
use crate::g::batch_interface::BatchInterface;
use crate::m::execute_embedding_batch::a::batch_success::BatchSuccess;
use crate::m::execute_embedding_batch::a::exec_config::ExecConfig;
use crate::e::exec_error::ExecError;
use crate::c::segment::Segment;
use crate::g::segment_arena::SegmentArena;
use crate::m::execute_embedding_batch::a::step_progress::StepProgress;
use crate::c::used_range::UsedRange;
use crate::m::execute_embedding_batch::a::release_all::release_all;
use crate::m::execute_embedding_batch::b::run_steps::run_steps::run_steps;
use crate::e::exec_error::ExecError::Batch;
use std::borrow::Borrow;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;
use std::vec::Vec;

/// Runs an already begun batch to its hits. Always ends the batch; on error all
/// reserved segments are released, on success they belong to the caller.
pub(crate) fn execute_embedding_batch<E, A>(
    batch: &BatchInterface<E>,
    arena: &SegmentArena<A>,
    progress: &dyn StepProgress,
    id: BatchId,
    input: BatchInput,
    config: &ExecConfig,
) -> Result<BatchSuccess, ExecError>
where
    E: BatchExecutor,
    A: Borrow<Allocator>,
{
    let mut segments: Vec<Segment> = Vec::new();
    let steps = run_steps(batch, arena, progress, id, input, config, &mut segments);
    let ended = batch.end(id);
    match (steps, ended) {
        (Ok((partials, hits)), Ok(ranges)) => {
            Ok(BatchSuccess {
                ranges,
                regions: segments,
                partials,
                hits,
            })
        }
        (Ok(_), Err(e)) => {
            release_all(arena, &segments);
            Err(Batch(e))
        }
        (Err(e), _) => {
            release_all(arena, &segments);
            Err(e)
        }
    }
}
