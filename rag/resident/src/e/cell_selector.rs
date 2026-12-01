use crate::a::cell_id::CellId;
use crate::d::index::Index;
use crate::b::index_error::IndexError;
use std::marker::Send;
use std::marker::Sync;
use std::option::Option;
use std::result::Result;
use std::vec::Vec;

pub(crate) trait CellSelector: Send + Sync {
    fn select(
        &self,
        index: &dyn Index,
        count: u32,
        radius: Option<f32>,
    ) -> Result<Vec<CellId>, IndexError>;
}
