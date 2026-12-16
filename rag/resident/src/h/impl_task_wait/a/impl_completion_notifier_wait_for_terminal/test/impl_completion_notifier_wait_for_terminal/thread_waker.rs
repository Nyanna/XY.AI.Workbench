use std::thread;

pub(crate) struct ThreadWaker(pub(crate) thread::Thread);
