use std::clone::Clone;
use std::cmp::Eq;
use std::cmp::PartialEq;
use std::marker::Copy;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ChunkingConfig {
    pub max_tokens: usize,
    pub overlap_tokens: usize,
}

#[cfg(test)]
#[path = "test/chunking_config.rs"]
mod tests;
