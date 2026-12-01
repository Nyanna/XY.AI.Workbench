use crate::a::shape_class::ShapeClass;

impl ShapeClass {
    pub(crate) fn get(self) -> u32 {
        self.0
    }
}

#[cfg(test)]
#[path = "test/impl_shape_class_get.rs"]
mod tests;
