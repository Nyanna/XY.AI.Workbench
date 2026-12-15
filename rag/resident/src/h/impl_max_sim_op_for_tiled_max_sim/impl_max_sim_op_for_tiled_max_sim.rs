use crate::a::adapter_error::AdapterError;
use crate::a::d_type_d::DTypeD;
use crate::e::doc_segment::DocSegment;
use crate::b::geometry_max::GeometryMax;
use crate::a::hit_topk::HitTopk;
use crate::a::lib_tensor::LibTensor;
use crate::c::max_sim_error::MaxSimError;
use crate::g::max_sim_op::MaxSimOp;
use crate::h::impl_max_sim_op_for_tiled_max_sim::a::prepared_query::PreparedQuery;
use crate::b::tile_ops::TileOps;
use crate::c::tiled_max_sim::TiledMaxSim;
use crate::f::top_k_request::TopKRequest;
use crate::g::collect_top_k::collect_top_k;
use crate::g::empty_result::empty_result;
use crate::g::validate_max::validateMax;
use std::collections::HashMap;
use std::option::Option::None;
use std::option::Option::Some;
use std::result::Result::Ok;
use std::result::Result;
use std::vec::Vec;

impl MaxSimOp for TiledMaxSim {
    fn top_k(&self, req: &TopKRequest<'_>) -> Result<Vec<Vec<HitTopk>>, MaxSimError> {
        let geometry = validateMax(req, self.precision)?;
        if empty_result(req) {
            return Ok(vec![Vec::new(); req.queries.len()]);
        }
        let mut prepared = Vec::with_capacity(req.queries.len());
        for q in req.queries {
            let tokens = q.len() / req.dim;
            let tensor = if tokens == 0 {
                None
            } else {
                Some(self.ops.upload(q, tokens, req.dim, self.precision)?)
            };
            prepared.push(PreparedQuery { tokens, tensor });
        }
        let mut full_masks = HashMap::new();
        collect_top_k(
            req,
            |i| {
                let (row_start, rows) = geometry.rows(req.range.start + i);
                self.entry_scores(
                    req.docs.tokens,
                    &prepared,
                    row_start,
                    rows,
                    &mut full_masks,
                )
            },
        )
    }
}
