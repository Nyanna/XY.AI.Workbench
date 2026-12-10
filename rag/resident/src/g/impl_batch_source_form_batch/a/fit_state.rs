use std::default::Default;

#[derive(Default)]
pub(crate) struct FitState {
    pub(crate) tasks: usize,
    pub(crate) rows: usize,
    pub(crate) padded: usize,
}
