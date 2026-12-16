use crate::b::arena_bytes::ArenaBytes;

#[test]
fn arena_bytes_len() {
    let bytes = [1u8, 2, 3];
    let ordinary = ArenaBytes::Ordinary(&bytes);
    assert_eq!(ordinary.len(), 3);
    assert!(! ordinary.is_empty());
    assert!(ArenaBytes::Ordinary(& []).is_empty());
}
