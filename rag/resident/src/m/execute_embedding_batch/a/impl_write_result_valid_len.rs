use crate::c::write_result::WriteResult;

impl WriteResult {
    pub(crate) fn valid_len(&self) -> u64 {
        match self {
            WriteResult::Complete { len, .. } => *len,
            WriteResult::Partial { valid_len, .. } => *valid_len,
        }
    }
}

#[cfg(test)]
#[path = "test/impl_write_result_valid_len.rs"]
mod tests;
