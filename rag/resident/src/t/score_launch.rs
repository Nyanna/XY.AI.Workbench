use crate::c::scored_hit_result::ScoredHitResult;
use crate::t::pending_score::PendingScore;

/// What starting a Similarity step came to.
pub(crate) enum ScoreLaunch {
    /// The scores are being computed on the lane.
    InFlight(PendingScore),
    /// There was nothing to score; this is the result.
    Settled(ScoredHitResult),
}
