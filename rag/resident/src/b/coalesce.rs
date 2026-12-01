use crate::a::run::Run;
use std::option::Option::Some;
use std::vec::Vec;

pub(crate) fn coalesce(sorted: Vec<Run>) -> Vec<Run> {
    let mut out: Vec<Run> = Vec::with_capacity(sorted.len());
    for (s, e) in sorted {
        match out.last_mut() {
            Some(last) if last.1 == u64::MAX || s <= last.1 + 1 => {
                if e > last.1 {
                    last.1 = e;
                }
            }
            _ => out.push((s, e)),
        }
    }
    out
}
