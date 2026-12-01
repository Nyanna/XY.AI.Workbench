#[cfg(test)]
use crate::m::execute_embedding_batch::a::impl_write_result_valid_len::tests::capture::CAPTURE;
#[cfg(test)]
use crate::m::execute_embedding_batch::a::impl_write_result_valid_len::tests::capture_struct::Capture;
use std::cmp::PartialOrd;
use std::sync::OnceLock;

/// False when another test already owns the global logger.
pub(crate) fn capture_installed() -> bool {
    static INSTALLED: OnceLock<bool> = OnceLock::new();
    *INSTALLED
        .get_or_init(|| {
            let ok = log::set_logger(&CAPTURE).is_ok();
            if ok && log::max_level() < log::LevelFilter::Warn {
                log::set_max_level(log::LevelFilter::Warn);
            }
            ok
        })
}
