use crate::a::fnv1a64::Fnv1a64;

pub(crate) fn compute_checksum_parts(
    vector: &[u8],
    target_file: &str,
    char_start: u64,
    char_end: u64,
) -> u64 {
    let mut hash = Fnv1a64::new();
    hash.write_u64(vector.len() as u64);
    hash.write(vector);
    hash.write_u64(target_file.len() as u64);
    hash.write(target_file.as_bytes());
    hash.write_u64(char_start);
    hash.write_u64(char_end);
    hash.0
}

#[cfg(test)]
#[path = "test/compute_checksum_parts.rs"]
mod tests;
