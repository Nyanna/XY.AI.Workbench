use crate::f::score_range::b::chunk_outcome::ChunkOutcome;
use crate::a::chunk_sizer::ChunkSizer;
use crate::a::preemption_gate::PreemptionGate;
use crate::f::score_range::a::stop_reason::StopReason;
use crate::f::score_range::a::task_class::TaskClass;
use crate::a::workspace::Workspace;
use std::cmp::PartialOrd;
use std::ops::FnMut;
use std::option::Option::None;
use std::option::Option::Some;
use std::result::Result::Ok;
use std::result::Result;
use std::time::Duration;
use std::time::Instant;
use crate::f::score_range::a::stop_reason::StopReason::Preemption;
use crate::f::score_range::a::stop_reason::StopReason::TimeBudget;

/// Runs `range` chunk by chunk; stops only at chunk boundaries.
pub(crate) fn run_chunks<E, F>(
    sizer: &mut ChunkSizer,
    range: Workspace,
    budget: Duration,
    class: TaskClass,
    gate: &PreemptionGate,
    mut run_chunk: F,
) -> Result<ChunkOutcome, E>
where
    F: FnMut(Workspace) -> Result<(), E>,
{
    let mut rest = range;
    let mut done_slots: u32 = 0;
    let started = Instant::now();
    while !rest.is_empty() {
        let (chunk, tail) = rest.split_front(sizer.next_len());
        let chunk_started = Instant::now();
        run_chunk(chunk)?;
        sizer.observe(chunk.len(), chunk_started.elapsed());
        done_slots += chunk.len();
        rest = tail;
        if rest.is_empty() {
            break;
        }
        if started.elapsed() >= budget {
            return Ok(ChunkOutcome {
                done_slots,
                rest,
                stop: Some(TimeBudget),
            });
        }
        if gate.should_preempt(class) {
            return Ok(ChunkOutcome {
                done_slots,
                rest,
                stop: Some(Preemption),
            });
        }
    }
    Ok(ChunkOutcome {
        done_slots,
        rest,
        stop: None,
    })
}
