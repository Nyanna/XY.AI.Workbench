use crate::a::access_kind::AccessKind;
use crate::a::advice_error::AdviceError;
use crate::c::advice_slot::AdviceSlot;
use crate::a::backing::Backing;
use crate::d::lazy_index_file::LazyIndexFile;
use crate::a::mmap_advisor::MmapAdvisor;
use crate::a::open_error::OpenError;
use crate::a::open_options_open::OpenOptionsOpen;
use crate::a::page_range::PageRange;
use crate::c::advise::advise::advise;
use crate::a::access_kind::AccessKind::FileRead;
use crate::a::access_kind::AccessKind::Mmap as AccessKindMmap;
use crate::a::advice_advice::AdviceAdvice::Random;
use crate::a::backing::Backing::Heap;
use crate::a::backing::Backing::Mapped;
use memmap2::Mmap;
use std::clone::Clone;
use std::convert::AsRef;
use std::fs::File;
use std::fs::read;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;
use std::sync::Arc;
use tracing::warn;

impl LazyIndexFile {
    pub(crate) fn load_backing(&self) -> Result<(Backing, AccessKind), OpenError> {
        if self.options.use_mmap {
            match File::open(&self.path)
                .and_then(|f| { unsafe { Mmap::map(&f) } })
            {
                Ok(map) => {
                    let map = Arc::new(map);
                    let len = map.len() as u64;
                    let advisor = Arc::new(MmapAdvisor::new(Arc::clone(&map)));
                    if let Err(err) = advise(
                        advisor.as_ref(),
                        Random,
                        PageRange { start: 0, end: len },
                    ) {
                        warn!(
                            path = % self.path.display(), error = % err,
                            "page advice failed"
                        );
                    }
                    self.advice.set(advisor);
                    return Ok((Mapped(map), AccessKindMmap));
                }
                Err(err) => {
                    warn!(
                        path = % self.path.display(), error = % err,
                        "mmap failed, falling back to file read"
                    );
                }
            }
        }
        match read(&self.path) {
            Ok(data) => Ok((Heap(data), FileRead)),
            Err(err) => Err(self.fail(format!("read failed: {err}"))),
        }
    }
}
