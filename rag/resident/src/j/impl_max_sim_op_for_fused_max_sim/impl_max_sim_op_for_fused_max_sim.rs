use crate::f::batch_executor::BatchExecutor;
use crate::e::batch_spec::BatchSpec;
use crate::a::d_type_d::DTypeD;
use crate::c::fused_io::FusedIo;
use crate::h::fused_max_sim::FusedMaxSim;
use crate::b::geometry_max::GeometryMax;
use crate::a::hit_topk::HitTopk;
use crate::c::max_sim_error::MaxSimError;
use crate::g::max_sim_op::MaxSimOp;
use crate::b::region_handle::RegionHandle;
use crate::d::segment_desc::SegmentDesc;
use crate::f::top_k_request::TopKRequest;
use crate::g::collect_top_k::collect_top_k;
use crate::g::empty_result::empty_result;
use crate::g::validate_max::validateMax;
use std::convert::TryFrom;
use std::iter::Iterator;
use std::ops::Index;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;
use std::string::ToString;
use std::vec::Vec;

impl<E: BatchExecutor> MaxSimOp for FusedMaxSim<E> {
    fn top_k(&self, req: &TopKRequest<'_>) -> Result<Vec<Vec<HitTopk>>, MaxSimError> {
        validateMax(req, self.precision)?;
        if empty_result(req) {
            return Ok(vec![Vec::new(); req.queries.len()]);
        }
        let query_count = u32::try_from(req.queries.len())
            .map_err(|_| MaxSimError::Launch("too many queries".to_string()))?;
        let (desc, skip, slots) = Self::kernel_segment(req)?;
        let f32_count = req
            .queries
            .len()
            .checked_mul(slots)
            .ok_or_else(|| MaxSimError::Launch("score count overflow".to_string()))?;
        let score_bytes = (f32_count as u64)
            .checked_mul(4)
            .ok_or_else(|| MaxSimError::Launch("score size overflow".to_string()))?;
        let queries_region = self
            .io
            .upload_queries(req.queries, req.dim, self.precision)
            .map_err(MaxSimError::Launch)?;
        let scores_region = match self.io.alloc_scores(score_bytes) {
            Ok(r) => r,
            Err(e) => {
                self.io.release(queries_region);
                return Err(MaxSimError::Launch(e));
            }
        };
        let spec = BatchSpec {
            segments: vec![desc],
            query_count,
            params: self.params,
            time_budget: self.time_budget,
        };
        let scores = self.run_batch(spec, queries_region, scores_region, f32_count);
        self.io.release(queries_region);
        self.io.release(scores_region);
        let scores = scores?;
        collect_top_k(
            req,
            |i| {
                let column = skip + i as usize;
                Ok((0..req.queries.len()).map(|q| scores[q * slots + column]).collect())
            },
        )
    }
}
