use crate::b::decoded_batch::DecodedBatch;

pub(crate) enum RowLookup<'a> {
    Unknown,
    Unavailable,
    Failed,
    Found(&'a DecodedBatch, usize),
}
