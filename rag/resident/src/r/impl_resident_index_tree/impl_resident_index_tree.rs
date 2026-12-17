use crate::r::impl_resident_index_tree::a::index_progress::IndexProgress;
use crate::r::impl_resident_index_tree::a::index_report::IndexReport;
use crate::q::resident::Resident;
use crate::a::resident_error::ResidentError;
use crate::b::task_options::TaskOptions;
use std::path::Path;
use std::result::Result;

impl Resident {
    /// Writes passage embeddings using one precision wish for the ingest tasks.
    /// The wish does not change chunking, device placement, or the document storage format.
    pub fn index_tree(
        &self,
        index: &str,
        root: &Path,
        options: TaskOptions,
    ) -> Result<IndexReport, ResidentError> {
        self.index_tree_with_progress(index, root, options, |_| {})
    }
}
