pub(crate) struct SliceSource<'a>(pub(crate) &'a [u8]);

#[cfg(test)]
#[path = "test/slice_source.rs"]
mod tests;
