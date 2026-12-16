use crate::c::reservation::Reservation;
use crate::f::segment_writer::SegmentWriter;
use crate::d::write_error::WriteError;
use crate::d::write_error::WriteError::ForeignReservation;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;

impl SegmentWriter {
    pub(crate) fn check_owner(&self, res: &Reservation) -> Result<(), WriteError> {
        if res.writer_id == self.id {
            Ok(())
        } else {
            Err(ForeignReservation)
        }
    }
}
