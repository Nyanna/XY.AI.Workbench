use crate::b::doorbell::Doorbell;
use crate::a::doorbell_cell::DoorbellCell;
use crate::c::doorbell_error::DoorbellError;
use crate::c::gap::Gap;
use std::option::Option::None;
use std::option::Option::Some;
use std::option::Option;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;
use std::sync::atomic::Ordering;
use crate::c::doorbell_error::DoorbellError::Inconsistent;
use std::sync::atomic::Ordering::Acquire;

impl Doorbell {
    /// Non-blocking. `Ok(None)` if `completed == acked`.
    pub(crate) fn poll(&mut self) -> Result<Option<Gap<'_>>, DoorbellError> {
        let completed = self.completed.load(Acquire);
        let acked = self.acked.load(Acquire);
        if completed == acked {
            return Ok(None);
        }
        if completed < acked {
            return Err(Inconsistent {
                completed,
                acked,
            });
        }
        Ok(
            Some(Gap {
                doorbell: self,
                first: acked + 1,
                last: completed,
                closed: false,
            }),
        )
    }
}
