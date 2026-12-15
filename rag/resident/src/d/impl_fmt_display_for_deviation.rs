use crate::c::deviation::Deviation;
use crate::b::deviation_kind::DeviationKind;
use crate::a::segment_id::SegmentId;
use crate::a::side::Side;
use std::fmt;
use crate::b::deviation_kind::DeviationKind::CountMismatch;
use crate::b::deviation_kind::DeviationKind::RankMismatch;
use crate::b::deviation_kind::DeviationKind::ValueMismatch;
use std::fmt::Display;
use std::fmt::Formatter;
use std::fmt::Result;

impl Display for Deviation {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        write!(
            f, "reference compare deviation: segment={} query={} ", self.segment.0, self
            .query
        )?;
        match &self.kind {
            CountMismatch {
                candidate_len,
                reference_len,
                from_rank,
                missing_on,
            } => {
                write!(
                    f,
                    "count mismatch: candidate_len={candidate_len} reference_len={reference_len} from_rank={from_rank} missing_on={missing_on:?}"
                )
            }
            ValueMismatch { rank, candidate, reference, diff } => {
                write!(
                    f,
                    "value mismatch: rank={rank} candidate={candidate} reference={reference} diff={diff}"
                )
            }
            RankMismatch {
                rank,
                candidate_offset,
                reference_offset,
                reference_rank_of_candidate,
            } => {
                write!(
                    f,
                    "rank mismatch: rank={rank} candidate_offset={candidate_offset} reference_offset={reference_offset} reference_rank_of_candidate={reference_rank_of_candidate:?}"
                )
            }
        }
    }
}
