use crate::b::doc_source::DocSource;
use crate::a::hit_topk::HitTopk;
use crate::c::max_sim_error::MaxSimError;
use crate::a::segment_id::SegmentId;
use crate::a::slot_kernel::SlotKernel;
use crate::b::top_k::TopK;
use crate::f::top_k_request::TopKRequest;
use std::iter::IntoIterator;
use std::iter::Iterator;
use std::ops::FnMut;
use std::option::Option::Some;
use std::result::Result::Ok;
use std::result::Result;
use std::vec::Vec;

pub(crate) fn collect_top_k(
    req: &TopKRequest<'_>,
    mut score_of: impl FnMut(u32) -> Result<Vec<f32>, MaxSimError>,
) -> Result<Vec<Vec<HitTopk>>, MaxSimError> {
    let mut tops: Vec<TopK> = req.queries.iter().map(|_| TopK::new(req.k)).collect();
    for i in 0..(req.range.end - req.range.start) {
        let slot = req.range.start + i;
        let Some(offset) = req.src.slot_offset(req.segment, SlotKernel(slot)) else {
            continue;
        };
        let scores = score_of(i)?;
        for (top, score) in tops.iter_mut().zip(scores) {
            top.push(offset, score);
        }
    }
    Ok(tops.into_iter().map(TopK::into_sorted_vec).collect())
}
