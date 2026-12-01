use crate::b::doc_source::DocSource;
use crate::b::ram_source::RamSource;
use crate::a::shape_error::ShapeError;
use std::result::Result::Err;

#[test]
fn ram_source_new_rejects_zero_dim() {
    assert!(matches!(RamSource::new(0), Err(ShapeError::ZeroDim)));
    assert_eq!(RamSource::new(7).unwrap().dim(), 7);
}
