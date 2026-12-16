use std::fmt::Display;
use std::fmt::Formatter;
use std::fmt::Result;
use crate::a::checksum_mismatch::ChecksumMismatch;

impl Display for ChecksumMismatch {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        write!(
            f, "Checksum stimmt nicht überein: gespeichert {:016x}, berechnet {:016x}",
            self.stored, self.computed
        )
    }
}
