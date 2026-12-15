use crate::c::range_scorer::RangeScorer;
use crate::b::top_k::TopK;
use crate::c::top_k_error::TopKError;
use std::iter::Iterator;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;
use crate::c::top_k_error::TopKError::Mismatch;

impl RangeScorer {
    /// Both sides must have the same `k` and the same number of queries.
    pub(crate) fn merge(&mut self, other: RangeScorer) -> Result<(), TopKError> {
        if self.k != other.k {
            return Err(Mismatch { what: "k" });
        }
        if self.tops.len() != other.tops.len() {
            return Err(Mismatch {
                what: "query count",
            });
        }
        for (mine, theirs) in self.tops.iter_mut().zip(other.tops) {
            mine.merge(theirs);
        }
        Ok(())
    }
}
