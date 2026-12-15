use crate::a::scoring::Scoring;
use crate::a::dot_cpu::dotCpu;
use crate::a::sq_dist_cpu::sq_distCpu;
use crate::a::scoring::Scoring::DotProduct;
use crate::a::scoring::Scoring::NegEuclidean;

pub(crate) fn score(scoring: Scoring, a: &[f32], b: &[f32]) -> f32 {
    match scoring {
        DotProduct => dotCpu(a, b),
        NegEuclidean => -sq_distCpu(a, b).sqrt(),
        _ => {
            let na = dotCpu(a, a).sqrt();
            let nb = dotCpu(b, b).sqrt();
            if na == 0.0 || nb == 0.0 { 0.0 } else { dotCpu(a, b) / (na * nb) }
        }
    }
}

#[cfg(test)]
#[path = "test/score.rs"]
mod tests;
