use crate::a::load_policy::LoadPolicy;
use crate::a::uniform_geometry::UniformGeometry;
use std::default::Default;

#[test]
fn uniform_geometry_for_policy() {
    let p = LoadPolicy::default().with_segment_bytes(1000);
    assert_eq!(UniformGeometry::for_policy(100, & p), UniformGeometry::new(100, 10));
    assert_eq!(UniformGeometry::for_policy(0, & p), UniformGeometry::new(0, 1));
    assert_eq!(UniformGeometry::for_policy(5000, & p), UniformGeometry::new(5000, 1));
}
