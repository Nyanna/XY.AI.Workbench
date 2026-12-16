use crate::c::subscriber::Subscriber;
use std::fmt;

impl fmt::Debug for Subscriber {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Subscriber").field("dropped", &self.dropped()).finish()
    }
}
