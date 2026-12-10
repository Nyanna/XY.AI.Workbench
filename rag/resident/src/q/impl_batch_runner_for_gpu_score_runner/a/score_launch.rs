use crate::e::pending_score::PendingScore;
use crate::c::scored_hit_result::ScoredHitResult;

/// What starting a Similarity step came to.
pub(crate) enum ScoreLaunch {
    /// The scores are being computed on the lane.
    InFlight(PendingScore),
    /// There was nothing to score; this is the result.
    Settled(ScoredHitResult),
}
