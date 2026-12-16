use crate::e::gpu_write_ticket::GpuWriteTicket;
use crate::d::output_error::OutputError;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;

pub(crate) fn gpu_err(r: Result<GpuWriteTicket, OutputError>) -> OutputError {
    match r {
        Ok(_) => panic!("expected an error"),
        Err(e) => e,
    }
}
