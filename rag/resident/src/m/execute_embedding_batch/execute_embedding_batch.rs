use crate::f::allocator::Allocator;
use crate::a::arena_kind::ArenaKind;
use crate::b::batch_error_kernel::BatchErrorKernel;
use crate::f::batch_executor::BatchExecutor;
use crate::a::batch_id::BatchId;
use crate::m::execute_embedding_batch::a::batch_input::BatchInput;
use crate::c::batch_inputs::BatchInputs;
use crate::g::batch_interface::BatchInterface;
use crate::m::execute_embedding_batch::a::batch_success::BatchSuccess;
use crate::m::execute_embedding_batch::a::exec_config::ExecConfig;
use crate::e::exec_error::ExecError;
use crate::a::generation::Generation;
use crate::a::launch_outcome::LaunchOutcome;
use crate::b::region_error::RegionError;
use crate::b::region_handle::RegionHandle;
use crate::c::segment::Segment;
use crate::g::segment_arena::SegmentArena;
use crate::d::segment_arena_error::SegmentArenaError;
use crate::m::execute_embedding_batch::a::step_progress::StepProgress;
use crate::c::used_range::UsedRange;
use crate::c::write_result::WriteResult;
use crate::m::execute_embedding_batch::a::release_all::release_all;
use std::borrow::Borrow;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;
use std::vec::Vec;
use crate::a::launch_outcome::LaunchOutcome::Hits;
use crate::a::launch_outcome::LaunchOutcome::Partial;
use crate::b::region_error::RegionError::Overflow;
use crate::e::exec_error::ExecError::Arena;
use crate::e::exec_error::ExecError::ArenaExhausted;
use crate::e::exec_error::ExecError::Batch;
use crate::e::exec_error::ExecError::InvalidConfig;
use crate::e::exec_error::ExecError::Progress;
use crate::e::exec_error::ExecError::ProgressOutOfRange;
use crate::e::exec_error::ExecError::Region;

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

pub(crate) fn run_steps<E, A>(
    batch: &BatchInterface<E>,
    arena: &SegmentArena<A>,
    progress: &dyn StepProgress,
    id: BatchId,
    input: BatchInput,
    config: &ExecConfig,
    segments: &mut Vec<Segment>,
) -> Result<(u32, u64), ExecError>
where
    E: BatchExecutor,
    A: Borrow<Allocator>,
{
    if config.range_len == 0 || config.max_ranges == 0 {
        return Err(InvalidConfig);
    }
    let mut partials: u32 = 0;
    let mut current = input.region;
    loop {
        if segments.len() >= config.max_ranges {
            return Err(ArenaExhausted {
                max_ranges: config.max_ranges,
            });
        }
        let seg = arena.allocate(config.range_len).map_err(Arena)?;
        segments.push(seg);
        let handle = RegionHandle::new(
                seg.region.arena(),
                seg.offset,
                seg.len,
                seg.region.generation(),
            )
            .map_err(Region)?;
        batch.assign_ranges(id, &[handle]).map_err(Batch)?;
        let inputs = BatchInputs {
            regions: vec![current],
        };
        match batch.run(id, &inputs).map_err(Batch)? {
            Hits { hits } => return Ok((partials, hits)),
            Partial { .. } => {
                partials = partials.saturating_add(1);
                let processed = progress
                    .write_result(handle)
                    .map_err(Progress)?
                    .valid_len();
                if processed > current.len() {
                    return Err(ProgressOutOfRange {
                        processed,
                        input_len: current.len(),
                    });
                }
                let offset = current
                    .offset()
                    .checked_add(processed)
                    .ok_or(Region(Overflow))?;
                current = RegionHandle::new(
                        current.arena(),
                        offset,
                        current.len() - processed,
                        current.generation(),
                    )
                    .map_err(Region)?;
            }
        }
    }
}
