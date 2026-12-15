pub(crate) struct DenseSpec<'a> {
        pub(crate) ranges: &'a [(u32, u32)],
        pub(crate) reverse_table: bool,
        pub(crate) ring_cap: u32,
        pub(crate) head: u32,
        pub(crate) order: &'a [u32],
        pub(crate) query_len: u32,
    }
