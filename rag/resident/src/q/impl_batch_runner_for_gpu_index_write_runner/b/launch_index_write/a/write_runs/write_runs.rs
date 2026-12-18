use crate::a::addr::Addr;
use crate::a::centroid_id::CentroidId;
use crate::a::d_type_d::DTypeD;
use crate::a::driver_write_launcher::DriverWriteLauncher;
use crate::b::entry_ref::EntryRef;
use crate::p::gpu_index_write_runner::GpuIndexWriteRunner;
use crate::e::gpu_write_ticket::GpuWriteTicket;
use crate::d::index::Index;
use crate::g::index_store::IndexStore;
use crate::g::kernel_register::KernelRegister;
use crate::h::kernel_slot::KernelSlot;
use crate::e::lane::Lane;
use crate::a::lib_tensor::LibTensor;
use crate::a::normalization::Normalization;
use crate::d::output_error::OutputError;
use crate::b::pool_norm::PoolNorm;
use crate::c::reservation::Reservation;
use crate::g::reserved_placement::ReservedPlacement;
use crate::a::slot_kernel::SlotKernel;
use crate::q::impl_batch_runner_for_gpu_index_write_runner::b::launch_index_write::a::write_runs::a::write_embeddings_gpu::write_embeddings_gpu;
use crate::a::pooling::Pooling::Mean;
use std::clone::Clone;
use std::iter::Iterator;
use std::ops::Range;
use std::option::Option::None;
use std::option::Option::Some;
use std::option::Option;
use std::result::Result::Ok;
use std::result::Result;
use std::string::String;
use std::string::ToString;
use std::vec::Vec;
pub(crate) fn write_runs(
    runner: &GpuIndexWriteRunner,
    lane: &Lane,
    view: &LibTensor,
    slots: &[KernelSlot],
    dim: usize,
) -> Result<Vec<GpuWriteTicket>, String> {
    let norm = PoolNorm {
        pooling: Mean,
        normalization: Normalization::None,
        dim,
    };
    let dtype = runner.store.dtype();
    let mut tickets = Vec::new();
    for run in kernel_runs(slots) {
        let rows = narrow_rows(view, run.clone())?;
        let target = run_reservation(&slots[run])
            .ok_or_else(|| "empty kernel run".to_string())?;
        let ticket = write_embeddings_gpu(
                &runner.kernels,
                &DriverWriteLauncher,
                lane,
                &rows,
                &norm,
                dtype,
                &target,
            )
            .map_err(|e| format!("write kernel: {e:?}"))?;
        tickets.push(ticket);
    }
    Ok(tickets)
}
/// Maximal ranges of consecutive slots whose device addresses follow each other, so that one
/// kernel launch can write each range.
pub(crate) fn kernel_runs(slots: &[KernelSlot]) -> Vec<Range<usize>> {
    let mut runs: Vec<Range<usize>> = Vec::new();
    for (i, slot) in slots.iter().enumerate() {
        let follows = i > 0
            && {
                let previous = &slots[i - 1].placement.reservation;
                let len = previous.target.end - previous.target.start;
                previous.addr.0 + len == slot.placement.reservation.addr.0
            };
        match runs.last_mut() {
            Some(run) if follows => run.end = i + 1,
            _ => runs.push(i..i + 1),
        }
    }
    runs
}
/// View of the rows `rows` of a `[n, dim]` tensor; shares the storage.
pub(crate) fn narrow_rows(
    tensor: &LibTensor,
    rows: Range<usize>,
) -> Result<LibTensor, String> {
    let view = tensor
        .tensor
        .narrow(0, rows.start, rows.end - rows.start)
        .map_err(|e| e.to_string())?;
    Ok(LibTensor {
        tensor: view,
        borrowed: tensor.borrowed,
    })
}
/// Write target spanning a run of address-consecutive kernel slots; `None` for an empty run.
pub(crate) fn run_reservation(run: &[KernelSlot]) -> Option<Reservation> {
    let (Some(first), Some(last)) = (run.first(), run.last()) else {
        return None;
    };
    let first = &first.placement.reservation;
    Some(Reservation {
        slot: first.slot,
        entry: first.entry,
        tokens: run.len() as u32,
        centroid: None,
        addr: first.addr,
        target: first.target.start..last.placement.reservation.target.end,
        writer_id: first.writer_id,
    })
}
