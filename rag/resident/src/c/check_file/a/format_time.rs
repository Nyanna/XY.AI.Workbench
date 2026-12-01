use std::result::Result::Err;
use std::result::Result::Ok;
use std::string::String;
use std::time::SystemTime;
use std::time::UNIX_EPOCH;

pub(crate) fn format_time(t: SystemTime) -> String {
    match t.duration_since(UNIX_EPOCH) {
        Ok(d) => format!("{}.{:09}s seit Epoche", d.as_secs(), d.subsec_nanos()),
        Err(e) => {
            let d = e.duration();
            format!("-{}.{:09}s seit Epoche", d.as_secs(), d.subsec_nanos())
        }
    }
}
