use crate::a::entry_projection::EntryProjection;
use crate::c::build_projection::a::kind::Kind;
use crate::a::projection::Projection;
use crate::a::projection_error::ProjectionError;
use crate::a::projection_layer::ProjectionLayer;
use crate::c::build_projection::a::bf16_to_f32_projection::bf16_to_f32Projection;
use crate::c::build_projection::a::bias_tensor_name::bias_tensor_name;
use crate::c::build_projection::a::f16_to_f32_projection::f16_to_f32Projection;
use crate::b::load_error_projection::load_errorProjection;
use std::borrow::ToOwned;
use std::clone::Clone;
use std::cmp::PartialEq;
use std::iter::Iterator;
use std::ops::Fn;
use std::option::Option::None;
use std::option::Option::Some;
use std::option::Option;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;
use std::vec::Vec;
use crate::a::projection_error::ProjectionError::IncompatibleDType;
use crate::a::projection_error::ProjectionError::IncompatibleShape;
use crate::a::projection_error::ProjectionError::WeightNameMismatch;
use crate::c::build_projection::a::kind::Kind::Bf16;

pub(crate) fn buildProjection(
    fetch: Fetch<'_, '_>,
    layer: &ProjectionLayer,
    input_dim: usize,
    output_dim: usize,
) -> Result<Projection, ProjectionError> {
    let weight_name = layer.tensor_name.as_str();
    let weight = fetch(weight_name)?
        .ok_or_else(|| WeightNameMismatch {
            name: weight_name.to_owned(),
        })?;
    let weight_kind = check_entry(&weight, weight_name, &[output_dim, input_dim])?;
    check_len(&weight, weight_kind, weight_name)?;
    let bias_name = bias_tensor_name(weight_name);
    let bias = match fetch(&bias_name)? {
        Some(entry) => {
            let kind = check_entry(&entry, &bias_name, &[output_dim])?;
            check_len(&entry, kind, &bias_name)?;
            Some((entry, kind))
        }
        None => None,
    };
    Ok(Projection {
        weight: decode(weight.bytes, weight_kind),
        bias: bias.map(|(entry, kind)| decode(entry.bytes, kind)),
        input_dim,
        output_dim,
    })
}

pub(crate) type Fetch<'f, 'a> = &'f dyn Fn(&str) -> Result<Option<EntryProjection<'a>>, ProjectionError>;

pub(crate) fn check_entry(
    entry: &EntryProjection<'_>,
    name: &str,
    expected: &[usize],
) -> Result<Kind, ProjectionError> {
    if entry.shape != expected {
        return Err(IncompatibleShape {
            tensor: name.to_owned(),
            actual: entry.shape.clone(),
            expected: expected.to_vec(),
        });
    }
    Kind::parse(entry.dtype)
        .ok_or_else(|| IncompatibleDType {
            tensor: name.to_owned(),
            dtype: entry.dtype.to_owned(),
        })
}

pub(crate) fn check_len(entry: &EntryProjection<'_>, kind: Kind, name: &str) -> Result<(), ProjectionError> {
    let elems = entry.shape.iter().try_fold(1usize, |acc, d| acc.checked_mul(*d));
    let want = elems.and_then(|e| e.checked_mul(kind.size()));
    if want != Some(entry.bytes.len()) {
        return Err(
            load_errorProjection(
                format!(
                    "tensor {name}: byte length {} does not match shape and dtype", entry
                    .bytes.len()
                ),
            ),
        );
    }
    Ok(())
}

pub(crate) fn decode(bytes: &[u8], kind: Kind) -> Vec<f32> {
    match kind {
        Kind::F32 => {
            bytes
                .chunks_exact(4)
                .map(|c| f32::from_le_bytes([c[0], c[1], c[2], c[3]]))
                .collect()
        }
        Kind::F16 => {
            bytes
                .chunks_exact(2)
                .map(|c| f16_to_f32Projection(u16::from_le_bytes([c[0], c[1]])))
                .collect()
        }
        Bf16 => {
            bytes
                .chunks_exact(2)
                .map(|c| bf16_to_f32Projection(u16::from_le_bytes([c[0], c[1]])))
                .collect()
        }
    }
}
