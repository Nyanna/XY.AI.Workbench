use crate::a::claim_error_write::ClaimErrorWrite;

impl std::fmt::Display for ClaimErrorWrite {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ClaimErrorWrite::LengthMismatch { lens, out } => {
                write!(f, "group claim length mismatch: {lens} lengths, {out} outputs")
            }
        }
    }
}
