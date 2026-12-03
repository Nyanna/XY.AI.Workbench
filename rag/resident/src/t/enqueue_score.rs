use crate::a::d_type::DType;
use crate::a::kernel_params::KernelParams;
use crate::b::region_handle::RegionHandle;
use crate::d::event::Event;
use crate::e::lane::Lane;
use crate::a::vram_table::VramTable;
use crate::t::dense_dot_for_dim::dense_dot_for_dim;
use crate::t::gpu_score_runner::GpuScoreRunner;
use crate::t::resident_ring::RingEntry;
use crate::t::score_layout::ScoreLayout;
/// A scoring launch that was put on the lane.
pub(crate) struct EnqueuedScore {
    pub(crate) region: RegionHandle,
    pub(crate) scores_at: usize,
    pub(crate) event: Event,
}
/// Writes the slot ring and the query into a workspace region and launches `dense_dot` over the
/// ring on `lane`. The region is released again if anything fails.
pub(crate) fn enqueue_score(
    runner: &GpuScoreRunner,
    lane: &mut Lane,
    query: &[f32],
    ring: &[RingEntry],
    table: VramTable,
    dtype: DType,
) -> Result<EnqueuedScore, String> {
    let workspace = &runner.workspace;
    let widest = ScoreLayout::new(ring.len(), query.len(), 0);
    let region = workspace.allocate_bytes(widest.len + 16)?;
    let launched: Result<EnqueuedScore, String> = (|| {
        let at = workspace.base + region.offset();
        let layout = ScoreLayout::new(ring.len(), query.len(), at);
        let mut bytes = vec![0u8; layout.len];
        for (i, item) in ring.iter().enumerate() {
            let start = layout.slots + i * 4;
            bytes[start..start + 4].copy_from_slice(&item.slot.to_le_bytes());
        }
        for (i, value) in query.iter().enumerate() {
            let start = layout.query + i * 4;
            bytes[start..start + 4].copy_from_slice(&value.to_le_bytes());
        }
        workspace
            .region
            .write(region.offset() as usize, &bytes)
            .map_err(|e| format!("workspace write: {e}"))?;
        let address = |offset: usize| at + offset as u64;
        let count = u32::try_from(ring.len())
            .map_err(|_| format!("{} slots exceed the scoring ring", ring.len()))?;
        let params = KernelParams {
            slots_addr: address(layout.slots),
            segments_addr: table.segments_addr,
            query_addr: address(layout.query),
            out_addr: address(layout.scores),
            completed_addr: address(layout.counters + 8),
            block_ctr_addr: address(layout.counters),
            ring_cap: count,
            head: 0,
            tail: count,
            segment_count: table.segment_count,
            query_len: 1,
            _reserved: 0,
        };
        let event = dense_dot_for_dim(
            query.len(),
            &runner.kernels,
            lane,
            dtype,
            &params,
        )?;
        Ok(EnqueuedScore {
            region,
            scores_at: region.offset() as usize + layout.scores,
            event,
        })
    })();
    if launched.is_err() {
        workspace.release(region);
    }
    launched
}
