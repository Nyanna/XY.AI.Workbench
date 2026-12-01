use crate::a::generation::Generation;

impl Generation {
    pub(crate) const INITIAL: Generation = Generation(0);
}

#[cfg(test)]
#[path = "test/impl_generation_initial.rs"]
mod tests;
