#[cfg(test)]
use crate::g::impl_workload_reference_top_k::a::impl_workspace_new::tests::boom::Boom;
use crate::b::query_batch::QueryBatch;
#[cfg(test)]
use crate::g::impl_workload_reference_top_k::a::impl_workspace_new::tests::ramp::Ramp;
use crate::a::segment_id::SegmentId;
use crate::f::score_range::a::tile_scorer::TileScorer;
use crate::a::workspace::Workspace;
use std::cmp::PartialEq;
use std::option::Option::Some;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;
use std::vec::Vec;

impl TileScorer for Ramp {
    type Error = Boom;

    fn score_tile(
        &self,
        _batch: &QueryBatch,
        _segment: SegmentId,
        tile: Workspace,
    ) -> Result<Vec<f32>, Boom> {
        if self.fail_at == Some(tile.start()) {
            return Err(Boom);
        }
        let mut out = Vec::new();
        for q in 0..self.queries {
            for i in 0..tile.len() {
                out.push((tile.start() + i) as f32 + q as f32 * 0.5);
            }
        }
        Ok(out)
    }
}
