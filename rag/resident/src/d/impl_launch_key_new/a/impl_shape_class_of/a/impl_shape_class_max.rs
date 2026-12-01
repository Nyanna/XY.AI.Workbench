use crate::a::shape_class::ShapeClass;

impl ShapeClass {
    pub(crate) const MAX: ShapeClass = ShapeClass(1 << 31);
}
