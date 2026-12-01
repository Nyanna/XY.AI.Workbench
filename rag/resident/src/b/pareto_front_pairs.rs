use crate::a::pareto_front::pareto_front;
use std::vec::Vec;

pub(crate) fn pareto_front_pairs(points: &[(f64, f64)]) -> Vec<(f64, f64)> {
    pareto_front(points, |p| *p)
}

#[cfg(test)]
#[path = "test/pareto_front_pairs.rs"]
mod tests;
