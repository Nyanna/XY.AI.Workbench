use crate::d::index::Index;
use std::marker::Send;
use std::marker::Sync;
use std::result::Result;
use std::string::String;
use std::sync::Arc;

/// Lazily activated index. `get` activates on its first successful call and then returns the same Arc.
/// A failure is not cached. Callers never call it on a lookup path.
pub(crate) trait LazyIndex: Send + Sync {
    fn get(&self) -> Result<Arc<dyn Index>, String>;
}

#[cfg(test)]
#[path = "test/lazy_index.rs"]
mod tests;
