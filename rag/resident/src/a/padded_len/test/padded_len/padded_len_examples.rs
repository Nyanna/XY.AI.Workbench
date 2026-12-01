use crate::a::padded_len::padded_len::padded_len;

#[test]
fn padded_len_examples() {
    assert_eq!(padded_len(0, 100), 32);
    assert_eq!(padded_len(40, 50), 50);
    assert_eq!(padded_len(600, 1000), 600);
    assert_eq!(padded_len(5, 16), 16);
    assert_eq!(padded_len(33, 512), 64);
}
