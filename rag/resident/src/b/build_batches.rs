use crate::a::batch::Batch;
use crate::a::batch_config::BatchConfig;
use crate::a::batch_error_batching::BatchErrorBatching;
use crate::a::padded_len::padded_len;
use std::cmp::Ord;
use std::iter::Extend;
use std::iter::Iterator;
use std::ops::Index;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;
use std::vec::Vec;
use crate::a::batch_error_batching::BatchErrorBatching::InvalidConfig;
use std::iter::repeat;

pub(crate) fn build_batches(
    seqs: &[Vec<u32>],
    cfg: &BatchConfig,
) -> Result<Vec<Batch>, BatchErrorBatching> {
    if cfg.token_budget == 0 || cfg.max_seq_len == 0 {
        return Err(InvalidConfig);
    }
    let mut order: Vec<usize> = (0..seqs.len()).collect();
    order.sort_by_key(|&i| seqs[i].len());
    let mut batches = Vec::new();
    let mut current: Vec<usize> = Vec::new();
    for idx in order {
        let p = padded_len(seqs[idx].len(), cfg.max_seq_len);
        if !current.is_empty()
            && (current.len() + 1).saturating_mul(p) > cfg.token_budget
        {
            batches.push(finish_batch(seqs, &current, cfg));
            current.clear();
        }
        current.push(idx);
    }
    if !current.is_empty() {
        batches.push(finish_batch(seqs, &current, cfg));
    }
    Ok(batches)
}

pub(crate) fn finish_batch(seqs: &[Vec<u32>], members: &[usize], cfg: &BatchConfig) -> Batch {
    let last = members.last().copied().unwrap_or(0);
    let seq_len = padded_len(seqs[last].len(), cfg.max_seq_len);
    let rows = members.len();
    let mut input_ids = Vec::with_capacity(rows * seq_len);
    let mut attention_mask = Vec::with_capacity(rows * seq_len);
    let mut positions = Vec::with_capacity(rows);
    for &idx in members {
        let seq = &seqs[idx];
        let real = seq.len().min(cfg.max_seq_len).min(seq_len);
        input_ids.extend_from_slice(&seq[..real]);
        attention_mask.extend(repeat(1u32).take(real));
        let pad = seq_len - real;
        input_ids.extend(repeat(cfg.pad_token_id).take(pad));
        attention_mask.extend(repeat(0u32).take(pad));
        positions.push(idx as u32);
    }
    Batch {
        rows,
        seq_len,
        input_ids,
        attention_mask,
        positions,
    }
}
