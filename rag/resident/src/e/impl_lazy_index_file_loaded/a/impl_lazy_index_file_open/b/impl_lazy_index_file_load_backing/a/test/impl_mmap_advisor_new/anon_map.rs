use std::sync::Arc;

pub(crate) fn anon_map(len: usize) -> Arc<memmap2::Mmap> {
    let mut m = memmap2::MmapMut::map_anon(len).unwrap();
    m[5] = 7;
    Arc::new(m.make_read_only().unwrap())
}
