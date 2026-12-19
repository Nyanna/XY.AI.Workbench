#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FileIndexStatus {
    Indexed { embedded: usize },
    NoText,
    RebuildRequired,
}
