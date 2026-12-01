use crate::a::entry_id::EntryId;
use crate::b::knee::Knee;
use crate::c::metrics::Metrics;
use crate::a::softmax::Softmax;
use std::convert::From;
use std::iter::Iterator;
use std::ops::Div;
use std::ops::Index;
use std::option::Option::None;
use std::option::Option::Some;
use std::option::Option;
use std::vec::Vec;

pub(crate) fn compute_metrics(
    scores: &[f32],
    ids: &[EntryId],
    temperature: f32,
) -> Option<Metrics> {
    let n = scores.len();
    if n == 0 {
        return None;
    }
    let s: Vec<f64> = scores.iter().map(|&x| f64::from(x)).collect();
    let s0 = s[0];
    let last = s[n - 1];
    let nf = n as f64;
    let mean = s.iter().sum::<f64>() / nf;
    let variance = s.iter().map(|&x| (x - mean) * (x - mean)).sum::<f64>() / nf;
    let std_dev = variance.sqrt();
    let (gap, spread) = if n >= 2 {
        (Some(s0 - s[1]), Some(s0 - last))
    } else {
        (None, None)
    };
    let z_score = if std_dev < MIN_STD_DEV { None } else { Some((s0 - mean) / std_dev) };
    Some(Metrics {
        count: n,
        best: scores[0],
        worst: scores[n - 1],
        mean,
        std_dev,
        gap,
        spread,
        z_score,
        softmax: softmax(&s, temperature),
        knee: knee(&s, ids),
    })
}

pub(crate) const MIN_STD_DEV: f64 = 1e-9;

pub(crate) fn knee(s: &[f64], ids: &[EntryId]) -> Option<Knee> {
    let n = s.len();
    if n < 3 {
        return None;
    }
    let s0 = s[0];
    let slope = (s[n - 1] - s0) / (n - 1) as f64;
    let mut best: Option<(usize, f64)> = None;
    for (i, &si) in s.iter().enumerate().take(n - 1).skip(1) {
        let depth = s0 + slope * i as f64 - si;
        if depth > 0.0 && best.map_or(true, |(_, d)| depth > d) {
            best = Some((i, depth));
        }
    }
    let (rank, depth) = best?;
    let entry_id = *ids.get(rank)?;
    Some(Knee { rank, entry_id, depth })
}

pub(crate) fn softmax(s: &[f64], temperature: f32) -> Option<Softmax> {
    if !temperature.is_finite() || temperature <= 0.0 {
        return None;
    }
    let t = f64::from(temperature);
    let s0 = *s.first()?;
    let weights: Vec<f64> = s.iter().map(|&x| ((x - s0) / t).exp()).collect();
    let total: f64 = weights.iter().sum();
    let probabilities: Vec<f64> = weights.iter().map(|w| w / total).collect();
    let raw_entropy: f64 = -probabilities
        .iter()
        .filter(|&&p| p > 0.0)
        .map(|&p| p * p.ln())
        .sum::<f64>();
    let entropy = if raw_entropy > 0.0 { raw_entropy } else { 0.0 };
    Some(Softmax {
        temperature,
        top_probability: probabilities[0],
        probabilities,
        entropy,
    })
}

#[cfg(test)]
#[path = "test/compute_metrics.rs"]
mod tests;
