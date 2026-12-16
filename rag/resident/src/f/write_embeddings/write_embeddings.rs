use crate::a::access_error::AccessError;
use crate::c::access_region::AccessRegion;
use crate::a::d_type_d::DTypeD;
use crate::d::output_error::OutputError;
use crate::b::pool_norm::PoolNorm;
use crate::a::pool_norm_error::PoolNormError;
use crate::f::write_embeddings::a::write_report::WriteReport;
use crate::f::write_embeddings::a::encode_f32_slice::encode_f32_slice;
use crate::b::is_supported_output::is_supported_output;
use crate::d::output_error::OutputError::Incompatible;
use log::warn;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;

/// Host path: normalizes `vectors` in place, converts and writes them with one `AccessRegion::write`.
pub(crate) fn write_embeddings(
    region: &AccessRegion,
    offset_bytes: usize,
    vectors: &mut [f32],
    norm: &PoolNorm,
    out_dtype: DTypeD,
) -> Result<WriteReport, OutputError> {
    if !is_supported_output(out_dtype) {
        return Err(Incompatible(out_dtype));
    }
    let degenerate_count = norm.normalize(vectors)?;
    let buf = encode_f32_slice(vectors, out_dtype)?;
    if !buf.is_empty() {
        region.write(offset_bytes, &buf)?;
    }
    if degenerate_count > 0 {
        warn!("{degenerate_count} empty embeddings stored as zero vectors");
    }
    Ok(WriteReport {
        num_vectors: vectors.len() / norm.dim,
        bytes_written: buf.len(),
        degenerate_count,
    })
}
