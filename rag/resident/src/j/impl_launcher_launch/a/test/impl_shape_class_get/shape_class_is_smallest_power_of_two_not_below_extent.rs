use crate::a::shape_class::ShapeClass;
use std::convert::From;

#[test]
fn shape_class_is_smallest_power_of_two_not_below_extent() {
    for n in 1u64..=4096 {
        let class = u64::from(ShapeClass::of(n).get());
        assert!(class.is_power_of_two());
        assert!(class >= n);
        assert!(class / 2 < n);
    }
}
