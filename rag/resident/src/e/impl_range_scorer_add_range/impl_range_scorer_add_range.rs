use crate::b::doc_source::DocSource;
use crate::c::range_scorer::RangeScorer;
use crate::a::segment_id::SegmentId;
use crate::a::slot_kernel::SlotKernel;
use crate::b::source_error_query::SourceErrorQuery;
use crate::b::top_k::TopK;
use crate::c::top_k_error::TopKError;
use crate::a::workspace::Workspace;
use crate::c::check_slot_range::check_slot_range;
use std::iter::Iterator;
use std::option::Option::Some;
use std::option::Option;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;
use std::vec::Vec;
use crate::c::top_k_error::TopKError::ScoreLen;

impl RangeScorer {
    /// `scores` is query-major: the score of query `q` for slot `ws.start() + i`
    /// is `scores[q * ws.len() + i]`.
    pub(crate) fn add_range(
        &mut self,
        src: &dyn DocSource,
        segment: SegmentId,
        ws: Workspace,
        scores: &[f32],
    ) -> Result<(), TopKError> {
        check_slot_range(src, segment, ws.range())?;
        let width = ws.len() as usize;
        let expected = self
            .tops
            .len()
            .checked_mul(width)
            .ok_or(ScoreLen {
                expected: usize::MAX,
                got: scores.len(),
            })?;
        if scores.len() != expected {
            return Err(ScoreLen {
                expected,
                got: scores.len(),
            });
        }
        if width == 0 || self.k == 0 {
            return Ok(());
        }

        let offsets: Vec<Option<u64>> = (0..ws.len())
            .map(|i| src.slot_offset(segment, SlotKernel(ws.start() + i)))
            .collect();
        for (top, row) in self.tops.iter_mut().zip(scores.chunks_exact(width)) {
            let mut local = TopK::new(self.k);
            for (offset, &score) in offsets.iter().zip(row) {
                if let Some(offset) = *offset {
                    local.push(offset, score);
                }
            }
            top.merge(local);
        }
        Ok(())
    }
}
