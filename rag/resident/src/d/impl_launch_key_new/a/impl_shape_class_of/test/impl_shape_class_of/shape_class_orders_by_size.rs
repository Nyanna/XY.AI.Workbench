use crate::a::shape_class::ShapeClass;
use std::cmp::PartialOrd;

#[test]
fn shape_class_orders_by_size() {
    assert!(ShapeClass::of(3) < ShapeClass::of(5));
}
