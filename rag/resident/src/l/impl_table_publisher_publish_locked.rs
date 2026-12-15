use crate::a::epoch::Epoch;
use crate::c::segment_table::SegmentTable;
use crate::h::table_publisher::TablePublisher;
use crate::g::table_swap::TableSwap;
use crate::c::table_swap_error::TableSwapError;
use std::ops::FnMut;
use std::option::Option::None;
use std::option::Option::Some;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;
use crate::c::table_swap_error::TableSwapError::StaleMapping;

impl TablePublisher {
    pub(crate) fn publish_locked<F: FnMut(&mut SegmentTable)>(
        &self,
        mut f: F,
    ) -> Result<Epoch, TableSwapError> {
        let mut last = None;
        for _ in 0..MAX_PUBLISH_ATTEMPTS {
            let mut table = self.swap.next_table();
            f(&mut table);
            match self.swap.publish(table) {
                Ok(epoch) => return Ok(epoch),
                Err(e @ StaleMapping { .. }) => last = Some(e),
                Err(e) => return Err(e),
            }
        }
        Err(last.expect("at least one publish attempt"))
    }
}

pub(crate) const MAX_PUBLISH_ATTEMPTS: usize = 3;
