use crate::a::geometry_load_strategy::GeometryLoadStrategy;
use crate::a::uniform_geometry::UniformGeometry;

#[test]
fn uniform_geometry_basics() {
    let g = UniformGeometry::new(100, 10);
    assert_eq!(g.segment_of(0), 0);
    assert_eq!(g.segment_of(9), 0);
    assert_eq!(g.segment_of(10), 1);
    assert_eq!(g.entry_size(5), 100);
    assert_eq!(g.segment_size(3), 1000);
    let z = UniformGeometry::new(100, 0);
    assert_eq!(z.segment_of(7), 7);
    assert_eq!(z.segment_size(0), 100);
    let big = UniformGeometry::new(u64::MAX, 4);
    assert_eq!(big.segment_size(0), u64::MAX);
}
