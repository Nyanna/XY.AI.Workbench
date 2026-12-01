use crate::a::extensions::Extensions;
use std::any::Any;
use std::any::TypeId;
use std::marker::Send;
use std::marker::Sync;
use std::sync::Arc;

impl Extensions {
    /// Stores `value`; replaces an existing value of type T.
    pub(crate) fn insert<T: Any + Send + Sync + 'static>(&mut self, value: T) {
        self.map.insert(TypeId::of::<T>(), Arc::new(value));
    }
}
