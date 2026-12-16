#[cfg(target_os = "linux")]
use libc::_SC_PAGESIZE;
#[cfg(target_os = "linux")]
use libc::c_int;
#[cfg(target_os = "linux")]
use libc::c_void;
#[cfg(target_os = "linux")]
use libc::madvise;
#[cfg(target_os = "linux")]
use libc::sysconf;
#[cfg(target_os = "linux")]
use std::io::Error;
use crate::a::advice_error::AdviceError;
use crate::a::mmap_advisor::MmapAdvisor;
use crate::a::page_range::PageRange;
use std::convert::Into;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;

impl MmapAdvisor {
    #[cfg(target_os = "linux")]
    pub(crate) fn advise_cold(&self, range: PageRange) -> Result<(), AdviceError> {
        const MADV_COLD: c_int = 20;
        let page = unsafe { sysconf(_SC_PAGESIZE) };
        if page <= 0 {
            return Err(Error::last_os_error().into());
        }
        let page = page as usize;
        let addr = (self.map.as_ptr() as usize).wrapping_add(range.start as usize);
        let aligned = addr - addr % page;
        let len = (range.end - range.start) as usize + (addr - aligned);
        let rc = unsafe { madvise(aligned as *mut c_void, len, MADV_COLD) };
        if rc != 0 {
            return Err(Error::last_os_error().into());
        }
        Ok(())
    }
}
