use std::iter::Iterator;
use std::vec::Vec;

pub(crate) fn normalizePareto(values: &[f64]) -> Vec<f64> {
    let min = values.iter().copied().fold(f64::INFINITY, f64::min);
    let max = values.iter().copied().fold(f64::NEG_INFINITY, f64::max);
    let range = max - min;
    values
        .iter()
        .map(|&v| {
            if range > 0.0 && range.is_finite() {
                let n = (v - min) / range;
                if n.is_finite() {
                    n.clamp(0.0, 1.0)
                } else {
                    0.0
                }
            } else {
                0.0
            }
        })
        .collect()
}
