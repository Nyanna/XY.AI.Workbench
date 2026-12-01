/// Every allocation length is rounded up to a multiple of this value, so every region offset is one too.
pub(crate) const ALLOC_GRANULE: u64 = 256;
