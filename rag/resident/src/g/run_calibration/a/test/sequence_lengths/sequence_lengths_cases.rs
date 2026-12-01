use crate::g::run_calibration::a::sequence_lengths::sequence_lengths;

#[test]
fn sequence_lengths_cases() {
    assert_eq!(sequence_lengths(512, 16, 4), vec![16, 64, 256, 512]);
    assert_eq!(sequence_lengths(256, 16, 4), vec![16, 64, 256]);
    assert_eq!(sequence_lengths(8, 16, 4), vec![8]);
}
