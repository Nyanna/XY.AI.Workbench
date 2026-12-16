use crate::a::advice_advice::AdviceAdvice;
use crate::a::advice_error::AdviceError;
use crate::i::device_transfer::DeviceTransfer;
use crate::e::index_arena_source::IndexArenaSource;
use crate::a::page_range::PageRange;
use crate::c::advise::advise::advise;
use log::warn;
use std::convert::AsRef;
use std::option::Option::Some;
use std::result::Result::Err;

impl DeviceTransfer {
    pub(crate) fn advise(&self, advice: AdviceAdvice, offset: u64, len: u64) {
        let Some(target) = self.source.advice_target() else {
            return;
        };
        let range = PageRange {
            start: offset,
            end: offset.saturating_add(len),
        };
        if let Err(e) = crate::c::advise::advise::advise(target.as_ref(), advice, range) {
            warn!("page advice {advice:?} failed: {e}");
        }
    }
}
