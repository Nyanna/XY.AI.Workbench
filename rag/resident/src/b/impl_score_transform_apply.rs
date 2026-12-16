use crate::a::score_transform::ScoreTransform::Identity;
use crate::a::score_transform::ScoreTransform::NegRoot;
use crate::a::score_transform::ScoreTransform;

impl ScoreTransform {
    pub(crate) fn apply(self, score: f32) -> f32 {
        match self {
            Identity => score,
            NegRoot => {
                let d = -score;
                -(if d < 0.0 { 0.0 } else { d }).sqrt()
            }
        }
    }
}

#[cfg(test)]
#[path = "test/impl_score_transform_apply.rs"]
mod tests;
