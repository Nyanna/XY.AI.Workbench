use std::any::Any;
use std::any::TypeId;
use std::clone::Clone;
use std::collections::HashMap;
use std::default::Default;
use std::marker::Send;
use std::marker::Sync;
use std::sync::Arc;

/// Map holding at most one value per type; clones share the stored values.
#[derive(Clone, Default)]
pub(crate) struct Extensions {
    pub(crate) map: HashMap<TypeId, EntryExtensions>,
}

pub(crate) type EntryExtensions = Arc<dyn Any + Send + Sync>;

#[cfg(test)]
#[path = "test/extensions.rs"]
mod tests;
