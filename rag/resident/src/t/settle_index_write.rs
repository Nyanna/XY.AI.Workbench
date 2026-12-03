use crate::a::entry_id::EntryId;
use crate::t::gpu_index_write_runner::GpuIndexWriteRunner;
use crate::t::pending_index_write::PendingIndexWrite;
use crate::t::resident_task_error::ResidentTaskError;
use std::iter::IntoIterator;
use std::iter::Iterator;
use std::mem::drop;
use std::option::Option::None;
use std::option::Option::Some;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;
use std::vec::Vec;

/// Completes the kernel writes of an IndexWrite whose event completed: the slots become valid
/// and published, the writes are announced for synchronization into the index store and the
/// input region is released. Returns the written entries in write-plan order.
pub(crate) fn settle_index_write(
    runner: &GpuIndexWriteRunner,
    pending: PendingIndexWrite,
) -> Result<Vec<EntryId>, ResidentTaskError> {
    let PendingIndexWrite { entries, metas, slots, input, tickets } = pending;
    let outcome = match tickets.last() {
        None => Ok(entries),
        Some(ticket) => {
            let settled = runner.memory.ops.settle_kernel_slots(slots, &ticket.event);
            let mut writes = Vec::with_capacity(settled.len());
            let mut failures = Vec::new();
            for ((entry, settled), meta) in settled.into_iter().zip(metas) {
                match settled {
                    Ok(write) => writes.push((write, meta)),
                    Err(e) => failures.push(format!("entry {}: {e}", entry.0)),
                }
            }
            match runner.sync.announce(writes) {
                Err(e) => Err(ResidentTaskError::Index(e)),
                Ok(()) if failures.is_empty() => Ok(entries),
                Ok(()) => Err(ResidentTaskError::Index(failures.join("; "))),
            }
        }
    };
    drop(tickets);
    runner.workspace.release(input);
    outcome
}
