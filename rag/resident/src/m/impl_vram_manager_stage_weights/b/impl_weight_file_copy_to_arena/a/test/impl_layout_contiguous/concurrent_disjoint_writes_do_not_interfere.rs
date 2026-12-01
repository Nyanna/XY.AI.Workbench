use crate::a::access_error::AccessError;
use crate::c::access_region::AccessRegion;
#[cfg(test)]
use crate::m::impl_vram_manager_stage_weights::b::impl_weight_file_copy_to_arena::a::impl_layout_contiguous::tests::mem_backend_memory::MemBackendMemory;
#[cfg(test)]
use crate::m::impl_vram_manager_stage_weights::b::impl_weight_file_copy_to_arena::a::impl_layout_contiguous::tests::region_memory::regionMemory;
use std::clone::Clone;
use std::iter::Iterator;
use std::vec::Vec;

#[test]
fn concurrent_disjoint_writes_do_not_interfere() {
    let (r, _) = regionMemory(8 * 1024);
    let handles: Vec<_> = (0..8u8)
        .map(|i| {
            let r = r.clone();
            std::thread::spawn(move || {
                let chunk = vec![i + 1; 1024];
                for _ in 0..50 {
                    r.write(i as usize * 1024, &chunk).unwrap();
                    let mut out = vec![0u8; 1024];
                    r.read(i as usize * 1024, &mut out).unwrap();
                    assert_eq!(out, chunk);
                }
            })
        })
        .collect();
    for h in handles {
        h.join().unwrap();
    }
    for i in 0..8usize {
        let mut out = vec![0u8; 1024];
        r.read(i * 1024, &mut out).unwrap();
        assert!(out.iter().all(|& v | v == i as u8 + 1));
    }
}
