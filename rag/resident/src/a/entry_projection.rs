use std::vec::Vec;

pub(crate) struct EntryProjection<'a> {
    pub(crate) dtype: &'a str,
    pub(crate) shape: Vec<usize>,
    pub(crate) bytes: &'a [u8],
}
