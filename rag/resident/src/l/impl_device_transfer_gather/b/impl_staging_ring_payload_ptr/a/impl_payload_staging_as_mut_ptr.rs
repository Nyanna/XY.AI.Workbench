use crate::b::payload_staging::PayloadStaging;

impl PayloadStaging {
    pub(crate) fn as_mut_ptr(&mut self) -> *mut u8 {
        self.bytes_mut().as_mut_ptr()
    }
}
