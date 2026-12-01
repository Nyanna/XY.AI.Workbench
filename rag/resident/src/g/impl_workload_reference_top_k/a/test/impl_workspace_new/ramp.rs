use std::option::Option;

pub(crate) struct Ramp {
    pub(crate) fail_at: Option<u32>,
    pub(crate) queries: usize,
}
