use crate::c::assessment::Assessment;
use crate::d::bench_error::BenchError;
use crate::a::deviation_config::DeviationConfig;
use crate::a::length_mismatch::LengthMismatch;
use crate::a::row_metrics::RowMetrics;
use crate::b::validity::Validity;
use crate::a::validity_kind::ValidityKind;
use crate::f::assess::b::cosine_deviation::cosine_deviation;
use crate::f::assess::a::is_noise::is_noise;
use crate::f::assess::a::norm::norm;
use crate::f::assess::b::relative_error::relative_error;
use crate::f::assess::b::top_k_overlap::top_k_overlap;
use crate::d::verdict_fn::verdict;
use std::convert::From;
use std::iter::Iterator;
use std::ops::Fn;
use std::ops::Index;
use std::option::Option::Some;
use std::option::Option;
use std::result::Result::Ok;
use std::string::String;
use std::string::ToString;
use std::vec::Vec;
use crate::a::validity_kind::ValidityKind::Degenerate;
use crate::a::validity_kind::ValidityKind::ExceedsMax;
use crate::a::validity_kind::ValidityKind::NonFinite;
use crate::a::validity_kind::ValidityKind::Valid;

pub(crate) fn assess(
    reference: &[f32],
    candidate: &[f32],
    row_len: usize,
    cfg: &DeviationConfig,
) -> Assessment {
    if cfg.validate().is_err() {
        return degenerate(INVALID_CONFIGURATION.to_string());
    }
    if reference.len() != candidate.len() {
        return degenerate(format!(
            "shape mismatch: reference has {} values, candidate has {}",
            reference.len(),
            candidate.len()
        ));
    }
    if row_len == 0 {
        return degenerate("row length is zero".to_string());
    }
    if reference.is_empty() {
        return degenerate("matrices are empty".to_string());
    }
    if reference.len() % row_len != 0 {
        return degenerate(format!(
            "matrix length {} is not a multiple of row length {}",
            reference.len(),
            row_len
        ));
    }

    for (name, m) in [("reference", reference), ("candidate", candidate)] {
        if let Some(pos) = first_non_finite(m) {
            return verdict(
                NonFinite,
                format!("{name} matrix holds a non-finite value at position {pos} (row {})", pos / row_len),
            );
        }
    }

    let ref_rows = reference.chunks_exact(row_len);
    let cand_rows = candidate.chunks_exact(row_len);
    for (i, (r, c)) in ref_rows.zip(cand_rows).enumerate() {
        if is_constant_row(r) {
            return degenerate(format!("row {i}: reference row is constant"));
        }
        if is_constant_row(c) {
            return degenerate(format!("row {i}: candidate row is constant"));
        }
        let nr = norm(r);
        let ratio = norm(c) / nr;
        if nr == 0.0 || !(ratio >= cfg.ratio_min && ratio <= cfg.ratio_max) {
            return degenerate(format!(
                "row {i}: length ratio {ratio} outside [{}, {}]",
                cfg.ratio_min, cfg.ratio_max
            ));
        }
    }

    let mut rows = Vec::with_capacity(reference.len() / row_len);
    for (i, (r, c)) in reference
        .chunks_exact(row_len)
        .zip(candidate.chunks_exact(row_len))
        .enumerate()
    {
        let metrics = (|| {
            Ok::<_, LengthMismatch>((
                cosine_deviation(r, c)?,
                relative_error(r, c)?,
                top_k_overlap(r, c, cfg.top_k)?,
            ))
        })();
        let Ok((cd, re, overlap)) = metrics else {
            return degenerate(format!("row {i}: row length mismatch"));
        };
        let cd_eff = if is_noise(cd) { 0.0 } else { cd };
        rows.push(RowMetrics {
            cosine_deviation: cd,
            relative_error: re,
            overlap,
            row_deviation: cd_eff.max(1.0 - overlap),
        });
    }

    let mut worst_row = 0usize;
    let mut worst = rows[0].row_deviation;
    for (i, m) in rows.iter().enumerate() {
        if m.row_deviation > worst {
            worst = m.row_deviation;
            worst_row = i;
        }
    }

    let (kind, text) = if worst > cfg.max_deviation {
        let m = &rows[worst_row];
        (
            ExceedsMax,
            format!(
                "row {worst_row}: deviation {worst} exceeds maximum {} (cosine {}, overlap {})",
                cfg.max_deviation, m.cosine_deviation, m.overlap
            ),
        )
    } else {
        (
            Valid,
            format!(
                "{} rows within maximum deviation {} (worst {worst})",
                rows.len(),
                cfg.max_deviation
            ),
        )
    };
    Assessment { validity: Validity { kind, text }, rows, worst_deviation: Some(worst) }
}

pub(crate) const CONSTANT_ROW_EPS: f64 = 1e-9;

pub(crate) const INVALID_CONFIGURATION: &str = "invalid configuration";

pub(crate) fn degenerate(text: String) -> Assessment {
    verdict(Degenerate, text)
}

pub(crate) fn first_non_finite(m: &[f32]) -> Option<usize> {
    m.iter().position(|x| !x.is_finite())
}

pub(crate) fn is_constant_row(row: &[f32]) -> bool {
    let n = row.len() as f64;
    let mean_square = row.iter().map(|x| f64::from(*x) * f64::from(*x)).sum::<f64>() / n;
    if mean_square == 0.0 {
        return true;
    }
    let mean = row.iter().map(|x| f64::from(*x)).sum::<f64>() / n;
    let variance = row
        .iter()
        .map(|x| {
            let d = f64::from(*x) - mean;
            d * d
        })
        .sum::<f64>()
        / n;
    variance < CONSTANT_ROW_EPS * mean_square
}
