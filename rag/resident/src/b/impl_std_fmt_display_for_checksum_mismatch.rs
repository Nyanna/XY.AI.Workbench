use crate::a::checksum_mismatch::ChecksumMismatch;

impl std::fmt::Display for ChecksumMismatch {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f, "Checksum stimmt nicht überein: gespeichert {:016x}, berechnet {:016x}",
            self.stored, self.computed
        )
    }
}
