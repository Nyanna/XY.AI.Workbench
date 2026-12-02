use crate::b::compute_checksum_parts::a::fnv1a64::Fnv1a64;
use crate::b::compute_checksum_parts::compute_checksum_parts::compute_checksum_parts;
use crate::b::extend_checksum::extend_checksum;

#[test]
fn equals_single_pass() {
    let vector = [1u8, 2, 3, 4];
    let extension = [9u8, 8, 7];
    let mut hash = Fnv1a64::new();
    hash.write_u64(vector.len() as u64);
    hash.write(&vector);
    hash.write_u64(3);
    hash.write(b"a/b");
    hash.write_u64(5);
    hash.write_u64(11);
    hash.write_u64(extension.len() as u64);
    hash.write(&extension);
    let core = compute_checksum_parts(&vector, "a/b", 5, 11);
    assert_eq!(extend_checksum(core, &extension), hash.0);
    assert_ne!(extend_checksum(core, &extension), core);
}
