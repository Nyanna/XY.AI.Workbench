#[cfg(test)]
use crate::k::fixture_or_skip::a::bytes::bytes::bytes;
#[cfg(test)]
use crate::k::fixture_or_skip::a::fixture_library_fn::fixture_library_fn::fixtureLibrary;

macro_rules! fixture_or_skip {
        ($bytes:expr) => {
            match fixtureLibrary($bytes) { Some(f) => f, None => {
            eprintln!("no CUDA device available, skipping"); return; } }
        };
    }
