use crate::a::batch::Batch;
use crate::a::d_type::DType;
use crate::a::model_id::ModelId;
use crate::k::cpu_context::CpuContext;
use crate::t::host_tensor::host_tensor;
use half::f16;
use std::iter::Iterator;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;
use std::string::String;
use std::string::ToString;
use std::vec::Vec;

/// Encodes one padded batch; `result[i]` is the pooled, normalized row of batch row `i`.
pub(crate) fn encode_rows(
    ctx: &CpuContext<'_>,
    model: &ModelId,
    batch: &Batch,
    dim: usize,
) -> Result<Vec<Vec<f32>>, String> {
    if dim == 0 {
        return Err("encoder output dimension is 0".to_string());
    }
    let bytes: Vec<u8> = batch
        .input_ids
        .iter()
        .chain(&batch.attention_mask)
        .flat_map(|v| v.to_le_bytes())
        .collect();
    let input = host_tensor(bytes, &[2, batch.rows, batch.seq_len], DType::U32)?;
    let width = dim * 2;
    let output = host_tensor(vec![0; batch.rows * width], &[batch.rows, dim], DType::F16)?;
    ctx.encode(model, &input, &output, batch.rows, batch.seq_len).map_err(|e| e.to_string())?;
    let mut raw = vec![0u8; batch.rows * width];
    output
        .region()
        .read(output.offset_bytes(), &mut raw)
        .map_err(|e| format!("reading the encoder output: {e:?}"))?;
    Ok(raw
        .chunks_exact(width)
        .map(|row| {
            row.chunks_exact(2).map(|c| f16::from_le_bytes([c[0], c[1]]).to_f32()).collect()
        })
        .collect())
}
