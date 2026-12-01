use crate::a::cell_id::CellId;
use crate::e::cell_selector::CellSelector;
#[cfg(test)]
use crate::n::impl_gpu_manager_ensure::c::load_aggregated::a::load_candidates::tests::fake_selector::FakeSelector;
use crate::d::index::Index;
use crate::b::index_error::IndexError;
use std::clone::Clone;
use std::iter::Iterator;
use std::option::Option::None;
use std::option::Option::Some;
use std::option::Option;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;
use std::vec::Vec;

impl CellSelector for FakeSelector {
    fn select(
        &self,
        _index: &dyn Index,
        count: u32,
        radius: Option<f32>,
    ) -> Result<Vec<CellId>, IndexError> {
        self.calls.lock().unwrap().push((count, radius));
        match &self.error {
            Some(e) => Err(e.clone()),
            None => Ok(self.cells.iter().map(|&c| CellId(c)).collect()),
        }
    }
}
