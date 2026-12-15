use crate::a::checksum_mismatch::ChecksumMismatch;
use std::fmt::Display;
use std::fmt::Formatter;
use std::fmt::Result;

impl Display for ChecksumMismatch {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        write!(
            f, "Checksum stimmt nicht überein: gespeichert {:016x}, berechnet {:016x}",
            self.stored, self.computed
        )
    }
}
