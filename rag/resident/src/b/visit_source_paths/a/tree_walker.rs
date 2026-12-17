use crate::a::tree_filter::TreeFilter;
use std::collections::HashSet;
use std::path::PathBuf;

pub(crate) struct TreeWalker<'a, F> {
    pub(crate) filter: &'a TreeFilter,
    pub(crate) visited: HashSet<PathBuf>,
    pub(crate) skipped: usize,
    pub(crate) visit: &'a mut F,
}
