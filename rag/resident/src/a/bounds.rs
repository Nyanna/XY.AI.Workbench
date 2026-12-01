pub(crate) enum Bounds<'a> {
    Fixed { tokens_per_entry: u64 },
    Variable { offsets: &'a [u64], row_bytes: u64 },
}
