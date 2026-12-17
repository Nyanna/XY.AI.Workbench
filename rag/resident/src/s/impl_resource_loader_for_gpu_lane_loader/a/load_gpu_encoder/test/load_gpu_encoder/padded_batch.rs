use std::convert::From;
use std::iter::Iterator;
use std::vec::Vec;

/// Token ids of e5 rows of different lengths, padded with 0 to the longest; returns
/// `(ids, mask, rows, seq_len)`.
pub(crate) fn padded_batch() -> (Vec<u32>, Vec<u32>, usize, usize) {
    let rows: [&[u32]; 3] = [
        &[0, 33600, 31, 5, 2],
        &[0, 1234, 2],
        &[0, 4865, 10, 56, 99, 1830, 4, 2],
    ];
    let seq_len = rows.iter().map(|r| r.len()).max().unwrap_or(0);
    let mut ids = Vec::with_capacity(rows.len() * seq_len);
    let mut mask = Vec::with_capacity(rows.len() * seq_len);
    for row in rows {
        for i in 0..seq_len {
            ids.push(row.get(i).copied().unwrap_or(0));
            mask.push(u32::from(i < row.len()));
        }
    }
    (ids, mask, rows.len(), seq_len)
}
