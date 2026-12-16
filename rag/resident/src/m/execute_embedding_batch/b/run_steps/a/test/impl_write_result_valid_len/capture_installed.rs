use crate::m::execute_embedding_batch::b::run_steps::a::impl_write_result_valid_len::tests::capture::CAPTURE;
use crate::m::execute_embedding_batch::b::run_steps::a::impl_write_result_valid_len::tests::capture_struct::Capture;
use log::LevelFilter::Warn;
use log::max_level;
use log::set_logger;
use log::set_max_level;
use std::cmp::PartialOrd;
use std::sync::OnceLock;

/// False when another test already owns the global logger.
pub(crate) fn capture_installed() -> bool {
    static INSTALLED: OnceLock<bool> = OnceLock::new();
    *INSTALLED
        .get_or_init(|| {
            let ok = set_logger(&CAPTURE).is_ok();
            if ok && max_level() < Warn {
                set_max_level(Warn);
            }
            ok
        })
}
