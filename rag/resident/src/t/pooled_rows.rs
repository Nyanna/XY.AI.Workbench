use crate::t::pending_encode::PendingEncode;
use std::iter::IntoIterator;
use std::iter::Iterator;
use std::option::Option::None;
use std::option::Option::Some;
use std::option::Option;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;
use std::string::String;
use std::string::ToString;
use std::vec::Vec;

/// Host copy of the pooled rows of a completed batch; `result[p]` is concatenated row `p`.
pub(crate) fn pooled_rows(pending: &PendingEncode, total: usize) -> Result<Vec<Option<Vec<f32>>>, String> {
    let mut rows = vec![None; total];
    for (positions, tensor) in &pending.groups {
        let values: Vec<Vec<f32>> = tensor.tensor.to_vec2().map_err(|e| e.to_string())?;
        if values.len() != positions.len() {
            return Err(format!("{} pooled rows for {} positions", values.len(), positions.len()));
        }
        for (position, row) in positions.iter().zip(values) {
            let Some(slot) = rows.get_mut(*position as usize) else {
                return Err(format!("row position {position} is outside of {total} rows"));
            };
            *slot = Some(row);
        }
    }
    Ok(rows)
}
