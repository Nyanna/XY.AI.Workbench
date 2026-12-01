use crate::b::arena_bytes::ArenaBytes;

impl ArenaBytes<'_> {
    pub(crate) fn is_empty(&self) -> bool {
        self.len() == 0
    }
}

#[cfg(test)]
#[path = "test/impl_arena_bytes_is_empty.rs"]
mod tests;
