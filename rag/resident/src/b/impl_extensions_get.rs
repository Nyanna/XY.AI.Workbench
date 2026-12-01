use crate::a::extensions::Extensions;
use std::any::Any;
use std::any::TypeId;
use std::marker::Send;
use std::marker::Sync;
use std::ops::Deref;
use std::option::Option;

impl Extensions {
    /// Value of type T, or None.
    pub(crate) fn get<T: Any + Send + Sync + 'static>(&self) -> Option<&T> {
        self.map.get(&TypeId::of::<T>()).and_then(|entry| (**entry).downcast_ref::<T>())
    }
}
