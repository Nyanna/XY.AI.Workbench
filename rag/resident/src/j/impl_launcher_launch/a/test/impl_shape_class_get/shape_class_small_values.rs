use crate::a::shape_class::ShapeClass;

#[test]
fn shape_class_small_values() {
    assert_eq!(ShapeClass::of(0).get(), 1);
    assert_eq!(ShapeClass::of(1).get(), 1);
    assert_eq!(ShapeClass::of(2).get(), 2);
    assert_eq!(ShapeClass::of(3).get(), 4);
    assert_eq!(ShapeClass::of(4).get(), 4);
    assert_eq!(ShapeClass::of(5).get(), 8);
}
