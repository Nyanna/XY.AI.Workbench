use crate::a::batch::Batch;
use crate::a::d_type_d::DTypeD;

pub(crate) fn encoder_sub_batch(batch: &Batch, assignments: &[DTypeD], compute: DTypeD) -> Batch {
    let mut group = Batch {
        seq_len: batch.seq_len,
        rows: 0,
        input_ids: Vec::new(),
        attention_mask: Vec::new(),
        positions: Vec::new(),
    };
    for (row, &position) in batch.positions.iter().enumerate() {
        if assignments[position as usize] == compute {
            let start = row * group.seq_len;
            let end = start + group.seq_len;
            group.input_ids.extend_from_slice(&batch.input_ids[start..end]);
            group.attention_mask.extend_from_slice(&batch.attention_mask[start..end]);
            group.positions.push(position);
            group.rows += 1;
        }
    }
    group
}
