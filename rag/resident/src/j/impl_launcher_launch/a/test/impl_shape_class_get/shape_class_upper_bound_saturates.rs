use crate::a::shape_class::ShapeClass;

#[test]
fn shape_class_upper_bound_saturates() {
    let max = 1u64 << 31;
    assert_eq!(ShapeClass::of(max - 1), ShapeClass::MAX);
    assert_eq!(ShapeClass::of(max), ShapeClass::MAX);
    assert_eq!(ShapeClass::of(max + 1), ShapeClass::MAX);
    assert_eq!(ShapeClass::of(u64::MAX), ShapeClass::MAX);
    assert_eq!(ShapeClass::MAX.get(), 1 << 31);
}
