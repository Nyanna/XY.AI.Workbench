use crate::a::min_sample_ns::MIN_SAMPLE_NS;
use crate::b::sample_ns::sample_ns;

#[test]
fn samples_are_normalized_and_floored() {
    assert_eq!(sample_ns(1000.0, 5, 2), 100.0);
    assert_eq!(sample_ns(0.0, 5, 2), MIN_SAMPLE_NS);
    assert_eq!(sample_ns(f64::NAN, 5, 2), MIN_SAMPLE_NS);
}
