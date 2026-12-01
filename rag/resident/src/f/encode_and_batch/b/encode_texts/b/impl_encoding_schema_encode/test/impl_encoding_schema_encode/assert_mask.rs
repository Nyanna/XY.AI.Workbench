use crate::f::encode_and_batch::b::encode_texts::a::encoded_sequence::EncodedSequence;

pub(crate) fn assert_mask(seq: &EncodedSequence) {
    assert_eq!(seq.attention_mask, vec![1; seq.ids.len()]);
}
