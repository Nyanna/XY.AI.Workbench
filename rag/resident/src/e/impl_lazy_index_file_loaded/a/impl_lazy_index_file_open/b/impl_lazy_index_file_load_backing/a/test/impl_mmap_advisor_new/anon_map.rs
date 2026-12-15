use memmap2::Mmap;
use memmap2::MmapMut;
use std::sync::Arc;

pub(crate) fn anon_map(len: usize) -> Arc<Mmap> {
    let mut m = MmapMut::map_anon(len).unwrap();
    m[5] = 7;
    Arc::new(m.make_read_only().unwrap())
}
