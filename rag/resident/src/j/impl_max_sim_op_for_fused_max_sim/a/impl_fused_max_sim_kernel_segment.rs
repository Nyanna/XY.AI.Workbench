use crate::f::batch_executor::BatchExecutor;
use crate::e::doc_segment::DocSegment;
use crate::h::fused_max_sim::FusedMaxSim;
use crate::c::max_sim_error::MaxSimError;
use crate::d::segment_desc::SegmentDesc;
use crate::c::segment_layout::SegmentLayout;
use crate::f::top_k_request::TopKRequest;
use std::convert::From;
use std::result::Result::Ok;
use std::result::Result;
use std::string::ToString;
use crate::c::max_sim_error::MaxSimError::Mismatch;
use crate::c::segment_layout::SegmentLayout::Fixed;
use crate::c::segment_layout::SegmentLayout::Variable;

impl<E: BatchExecutor> FusedMaxSim<E> {
    /// Descriptor handed to the kernel, first scored slot, and scored slot count.
    pub(crate) fn kernel_segment(
        req: &TopKRequest<'_>,
    ) -> Result<(SegmentDesc, usize, usize), MaxSimError> {
        let desc = req.docs.desc;
        match desc.layout {
            Fixed { stride } => {
                let len = u64::from(req.range.end - req.range.start);
                let shift = u64::from(req.range.start)
                    .checked_mul(stride)
                    .and_then(|s| desc.base.checked_add(s))
                    .ok_or_else(|| Mismatch(
                        "segment base overflow".to_string(),
                    ))?;
                let narrowed = SegmentDesc {
                    base: shift,
                    entries: len,
                    layout: desc.layout,
                };
                Ok((narrowed, 0, len as usize))
            }
            Variable { .. } => {
                Ok((desc, req.range.start as usize, desc.entries as usize))
            }
        }
    }
}
