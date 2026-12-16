use std::thread::available_parallelism;

pub(crate) fn logical_cores() -> usize {
    available_parallelism()
        .map(|n| n.get())
        .unwrap_or(1)
}
