use crate::r::impl_batch_runner_for_encode_runner::b::encode_rows::a::impl_cpu_context_encode::c::oneshot::tests::vocab_encoder::VOCABEncoder;
use std::cmp::Ord;
use std::convert::From;
use std::vec::Vec;

pub(crate) fn sampleEncoder(rows: usize, seq: usize) -> (Vec<u32>, Vec<u32>) {
    let mut ids = Vec::new();
    let mut mask = Vec::new();
    for r in 0..rows {
        let valid = seq - r.min(seq - 1);
        for s in 0..seq {
            ids.push(((r * 7 + s * 3) % (VOCABEncoder - 1) + 1) as u32);
            mask.push(u32::from(s < valid));
        }
    }
    (ids, mask)
}
