use crate::a::shape_class::ShapeClass;
use std::convert::From;

impl ShapeClass {
    /// Smallest power of two `>= extent`, at least 1; saturates at `MAX`.
    pub(crate) fn of(extent: u64) -> ShapeClass {
        if extent <= 1 {
            return ShapeClass(1);
        }
        if extent > u64::from(Self::MAX.0) {
            return Self::MAX;
        }
        ShapeClass(extent.next_power_of_two() as u32)
    }
}

#[cfg(test)]
#[path = "test/impl_shape_class_of.rs"]
mod tests;
