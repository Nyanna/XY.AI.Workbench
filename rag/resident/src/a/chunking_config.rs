use std::clone::Clone;
use std::cmp::Eq;
use std::cmp::PartialEq;
use std::marker::Copy;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct ChunkingConfig {
    pub(crate) max_tokens: usize,
    pub(crate) overlap_tokens: usize,
}

#[cfg(test)]
#[path = "test/chunking_config.rs"]
mod tests;
