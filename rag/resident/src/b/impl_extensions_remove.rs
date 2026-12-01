use crate::a::extensions::Extensions;
use std::any::Any;
use std::any::TypeId;
use std::marker::Send;
use std::marker::Sync;

impl Extensions {
    /// Removes the value of type T; true if one was present.
    pub(crate) fn remove<T: Any + Send + Sync + 'static>(&mut self) -> bool {
        self.map.remove(&TypeId::of::<T>()).is_some()
    }
}
