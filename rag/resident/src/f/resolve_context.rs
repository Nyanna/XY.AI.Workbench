use crate::e::cell_selector::CellSelector;
use crate::d::index::Index;
use std::clone::Clone;
use std::default::Default;
use std::marker::Copy;
use std::option::Option;

#[derive(Clone, Copy, Default)]
pub(crate) struct ResolveContext<'a> {
    pub(crate) index: Option<&'a dyn Index>,
    pub(crate) cell_selector: Option<&'a dyn CellSelector>,
}
