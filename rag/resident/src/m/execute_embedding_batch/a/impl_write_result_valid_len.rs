use crate::c::write_result::WriteResult;
use crate::c::write_result::WriteResult::Complete;
use crate::c::write_result::WriteResult::Partial;

impl WriteResult {
    pub(crate) fn valid_len(&self) -> u64 {
        match self {
            Complete { len, .. } => *len,
            Partial { valid_len, .. } => *valid_len,
        }
    }
}

#[cfg(test)]
#[path = "test/impl_write_result_valid_len.rs"]
mod tests;
