use crate::b::ram_source::RamSource;
use crate::a::segment_id::SegmentId;
use crate::a::shape_error::ShapeError;
use std::collections::HashMap;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;
use crate::a::shape_error::ShapeError::ZeroDim;

impl RamSource {
    pub(crate) fn new(dim: u32) -> Result<RamSource, ShapeError> {
        if dim == 0 {
            return Err(ZeroDim);
        }
        Ok(RamSource {
            dim,
            segments: HashMap::new(),
            offsets: HashMap::new(),
        })
    }
}

#[cfg(test)]
#[path = "test/impl_ram_source_new.rs"]
mod tests;
