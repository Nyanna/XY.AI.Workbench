use crate::a::entry_projection::EntryProjection;
use crate::a::projection::Projection;
use crate::a::projection_error::ProjectionError;
use crate::a::projection_layer::ProjectionLayer;
use crate::c::build_projection::build_projection::buildProjection;
use crate::b::load_error_projection::load_errorProjection;
use serde_json::Map;
use serde_json::Value;
use std::cmp::PartialEq;
use std::convert::TryFrom;
use std::iter::Iterator;
use std::ops::Index;
use std::option::Option::None;
use std::option::Option::Some;
use std::option::Option;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;
use std::string::String;
use std::vec::Vec;
use serde_json::from_slice;

impl Projection {
    pub(crate) fn from_bytes(
        bytes: &[u8],
        layer: &ProjectionLayer,
        input_dim: usize,
        output_dim: usize,
    ) -> Result<Projection, ProjectionError> {
        let Some(prefix) = bytes.get(..8) else {
            return Err(load_errorProjection("input shorter than 8 bytes"));
        };
        let mut len_bytes = [0u8; 8];
        len_bytes.copy_from_slice(prefix);
        let header_len = u64::from_le_bytes(len_bytes);
        let data_start = header_len
            .checked_add(8)
            .filter(|end| *end <= bytes.len() as u64)
            .ok_or_else(|| load_errorProjection("header length exceeds input size"))? as usize;
        let value: Value = from_slice(&bytes[8..data_start])
            .map_err(|e| load_errorProjection(format!("header JSON: {e}")))?;
        let header = value
            .as_object()
            .ok_or_else(|| load_errorProjection("header is not a JSON object"))?;
        let data = &bytes[data_start..];
        let fetch = |name: &str| fetch_from_header(header, data, name);
        buildProjection(&fetch, layer, input_dim, output_dim)
    }
}

pub(crate) fn fetch_from_header<'a>(
    header: &'a Map<String, Value>,
    data: &'a [u8],
    name: &str,
) -> Result<Option<EntryProjection<'a>>, ProjectionError> {
    if name == "__metadata__" {
        return Ok(None);
    }
    match header.get(name) {
        Some(value) => parse_entry(name, value, data).map(Some),
        None => Ok(None),
    }
}

pub(crate) fn parse_entry<'a>(
    name: &str,
    value: &'a Value,
    data: &'a [u8],
) -> Result<EntryProjection<'a>, ProjectionError> {
    let obj = value
        .as_object()
        .ok_or_else(|| load_errorProjection(
            format!("tensor {name}: header entry is not an object"),
        ))?;
    let dtype = obj
        .get("dtype")
        .and_then(Value::as_str)
        .ok_or_else(|| load_errorProjection(format!("tensor {name}: missing dtype")))?;
    let shape = obj
        .get("shape")
        .and_then(Value::as_array)
        .ok_or_else(|| load_errorProjection(format!("tensor {name}: missing shape")))?
        .iter()
        .map(|d| {
            d.as_u64()
                .and_then(|d| usize::try_from(d).ok())
                .ok_or_else(|| load_errorProjection(format!("tensor {name}: invalid shape")))
        })
        .collect::<Result<Vec<usize>, _>>()?;
    let offsets = obj
        .get("data_offsets")
        .and_then(Value::as_array)
        .filter(|a| a.len() == 2)
        .ok_or_else(|| load_errorProjection(format!("tensor {name}: invalid data_offsets")))?;
    let (begin, end) = match (offsets[0].as_u64(), offsets[1].as_u64()) {
        (Some(b), Some(e)) => (b, e),
        _ => return Err(load_errorProjection(format!("tensor {name}: invalid data_offsets"))),
    };
    if begin > end {
        return Err(
            load_errorProjection(format!("tensor {name}: begin offset exceeds end offset")),
        );
    }
    if end > data.len() as u64 {
        return Err(load_errorProjection(format!("tensor {name}: end offset beyond data section")));
    }
    Ok(EntryProjection {
        dtype,
        shape,
        bytes: &data[begin as usize..end as usize],
    })
}
